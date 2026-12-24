// SPDX-License-Identifier: GPL-3.0-or-later
//! Random maps of the adventure mode: a path through solid rock, from the
//! start to the boss's room, drawn from a seed and a level. The higher the
//! level, the longer and the more winding the path, with more narrow
//! passages and more dead ends.
//!
//! The path is first a walk on a coarse grid of tiles that never crosses
//! itself. Each tile then becomes a room, or a stretch of corridor that
//! zigzags. Passages join them, always at least `NARROWEST` blocks wide and
//! dug last, so that there is always a way through. Doors then close some of
//! them (see `locks`).

use crate::footprint::Footprint;
use crate::map::{Map, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::map_gen::mirror;
use crate::rng::Rng;
use crate::structure::{Rect, Structure};

mod drawn;
mod locks;

pub use drawn::{Buffer, Gift, GiftKind, generate_drawn};
pub use locks::{Lock, TriggerPlace};

/// Cells per block: the path is dug block by block.
const BLOCK: usize = 6;
/// A tile, in blocks: a bit more than half a screen each way.
const TILE: (usize, usize) = (50, 40);
/// Rock left between a room and its tile's edge, in blocks.
const INSET: usize = 2;
/// Rock around the whole map, in blocks.
const BORDER: usize = 5;
/// Width of the narrowest passages, in blocks: twice the ship's.
const NARROWEST: usize = 2;
/// Width of the ordinary passages, in blocks, and of those that zigzag.
const WIDE: (usize, usize) = (7, 11);
const ZIGZAG_WIDEST: usize = 6;
/// How far a room's center goes from its tile's middle, in blocks.
const CENTER_SHIFT: (usize, usize) = (6, 5);
/// Half sizes of the rectangles that make a room, in blocks: from, to.
const HALF_ROOM: ((usize, usize), (usize, usize)) = ((8, 24), (7, 19));
/// Where a corridor that zigzags crosses its tile, in blocks from the
/// middle: along the way, before and after; and across it.
const ZIGZAG_ALONG: i64 = 13;
const ZIGZAG_ACROSS: i64 = 12;

// All that is dug stays off the tile's outermost blocks, so that tiles only
// meet at the gates: a passage turns once clear of the farthest center.
const HALF_TILE: usize = if TILE.0 < TILE.1 { TILE.0 / 2 } else { TILE.1 / 2 };
const _: () = assert!(CENTER_SHIFT.0 + WIDE.1 + 2 < TILE.0 / 2 && CENTER_SHIFT.1 + WIDE.1 + 2 < TILE.1 / 2);
const _: () = assert!(ZIGZAG_ALONG as usize + WIDE.1.div_ceil(2) < HALF_TILE);
const _: () = assert!(ZIGZAG_ACROSS as usize + WIDE.1 / 2 + 1 < HALF_TILE);
const _: () = assert!(ZIGZAG_ALONG as usize > ZIGZAG_WIDEST);

/// How much longer than its tile a large last room is, straight on, in blocks: no
/// more than what still fits in the view.
const LONGER: (i64, i64) = (24, 14);

/// Pieces of rock of fewer blocks than this are cleared.
const CRUMB: usize = 5;

/// Highest level: later ones are as hard.
pub const MAX_LEVEL: u32 = 10;

/// What a room of the path is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    /// Where the player appears.
    Start,
    /// On the way.
    Way,
    /// A dead end, off the way.
    Side,
    /// The last one: the boss's.
    End,
}

/// An open room of the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub kind: RoomKind,
    /// A clear point near its middle (map cells): passages lead there.
    pub center: (f32, f32),
    /// The box it was dug in (map cells: left, top, right, bottom).
    pub bounds: Rect,
}

/// The way from a room to another, through corridors or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// The rooms it joins (their numbers in `PathMap::rooms`), in the order
    /// of the way; a dead end is always a `to`.
    pub from: usize,
    pub to: usize,
    /// Where it leaves `from`: filling this rectangle (map cells) closes
    /// it. A door goes there.
    pub gate: Rect,
    /// Its narrowest width, in cells. Through a narrow one, short waves
    /// barely pass and long ones do not.
    pub narrowest: usize,
}

/// A map of the adventure mode.
#[derive(Clone, Debug, PartialEq)]
pub struct PathMap {
    pub map: Map,
    /// The rooms in the order of the way, from `Start` to `End`; then the
    /// dead ends.
    pub rooms: Vec<Room>,
    /// The passages between them, in the same order: those of the way, then
    /// those to the dead ends.
    pub passages: Vec<Passage>,
    /// The doors and what opens them, in the order of the way.
    pub locks: Vec<Lock>,
    /// What waits to be taken.
    pub gifts: Vec<Gift>,
    /// The room before the boss's where one is whole again, if there is one.
    pub buffer: Option<Buffer>,
}

/// A position or a move on the grid of tiles, or of blocks.
type Point = (i64, i64);

const DIRECTIONS: [Point; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

/// The map of `level` (from 1) drawn from `seed`: the same for the same
/// two.
pub fn generate(seed: u64, level: u32) -> PathMap {
    generate_with(seed, level, false)
}

/// The same, its last room longer than a tile if it is to be `large`.
pub fn generate_with(seed: u64, level: u32, large: bool) -> PathMap {
    let level = level.clamp(1, MAX_LEVEL) as usize;
    let mut rng = Rng::new(seed);
    // Straight on after the last tile: a passage enters a room in line with its
    // center.
    let beyond = |way: &[Point]| {
        let (last, before) = (way[way.len() - 1], way[way.len() - 2]);
        add(last, (last.0 - before.0, last.1 - before.1))
    };
    let (way, more) = loop {
        let way = walk(&mut rng, 4 + 2 * level, 0.7 - 0.05 * level as f32);
        let more = large.then(|| beyond(&way));
        if more.is_none_or(|tile| !way.contains(&tile)) {
            break (way, more);
        }
    };
    let sides = dead_ends(&mut rng, &way, more, level / 2);
    let tiles = || way.iter().chain(sides.iter().map(|(_, tile)| tile)).chain(&more);
    // The grid's box, moved to start at (0, 0).
    let low = (tiles().map(|t| t.0).min().unwrap(), tiles().map(|t| t.1).min().unwrap());
    let high = (tiles().map(|t| t.0).max().unwrap(), tiles().map(|t| t.1).max().unwrap());
    let size =
        |span: i64, tile: usize, screen: usize| ((span as usize + 1) * tile + 2 * BORDER).max(screen.div_ceil(BLOCK));
    let mut rock = Rock::new(size(high.0 - low.0, TILE.0, SCREEN_WIDTH), size(high.1 - low.1, TILE.1, SCREEN_HEIGHT));
    let corner = |tile: Point| {
        (BORDER as i64 + (tile.0 - low.0) * TILE.0 as i64, BORDER as i64 + (tile.1 - low.1) * TILE.1 as i64)
    };

    // Rooms, each around its center; or nothing yet where the path will
    // zigzag, on straight stretches only.
    let last = way.len() - 1;
    let zigzags: Vec<bool> = (0..way.len())
        .map(|i| {
            let straight = i > 0 && i < last && way[i + 1].0 - way[i].0 == way[i].0 - way[i - 1].0;
            // A dead end opens from a room.
            let parent = sides.iter().any(|s| s.0 == i);
            straight && !parent && rng.chance(0.25 + 0.07 * level as f32)
        })
        .collect();
    let mut rooms = Vec::new();
    let mut centers = Vec::new();
    for (i, &tile) in way.iter().enumerate() {
        let mut center = center(&mut rng, corner(tile));
        let longer = match more {
            Some(more) if i == last => ((more.0 - tile.0) * LONGER.0, (more.1 - tile.1) * LONGER.1),
            _ => (0, 0),
        };
        center = add(center, (longer.0 / 2, longer.1 / 2));
        centers.push(center);
        if !zigzags[i] {
            let kind = match i {
                0 => RoomKind::Start,
                i if i == last => RoomKind::End,
                _ => RoomKind::Way,
            };
            rooms.push(rock.dig_room(&mut rng, kind, corner(tile), center, longer));
        }
    }
    let mut side_centers = Vec::new();
    for &(_, tile) in &sides {
        let center = center(&mut rng, corner(tile));
        side_centers.push(center);
        rooms.push(rock.dig_room(&mut rng, RoomKind::Side, corner(tile), center, (0, 0)));
    }

    // Passages, one of them at least a narrow one.
    let narrow = rng.range(1, way.len());
    let step_between = |a: Point, b: Point| (b.0 - a.0, b.1 - a.1);
    let mut passages = Vec::new();
    let mut widest = WIDE.1;
    let (mut from, mut room, mut gate, mut narrowest) = (centers[0], 0, None, usize::MAX);
    for i in 1..way.len() {
        let step = step_between(way[i - 1], way[i]);
        let mut width = if i == narrow { narrow_width(&mut rng, level) } else { passage_width(&mut rng, level) };
        if zigzags[i] {
            width = width.min(ZIGZAG_WIDEST);
        }
        width = width.min(widest);
        let points = zigzags[i].then(|| zigzag(&mut rng, corner(way[i]), step, width));
        let to = points.as_ref().map_or(centers[i], |p| p[0]);
        let opening = rock.lay_between_tiles(from, to, corner(way[i - 1]), step, width);
        let gate_here = *gate.get_or_insert(opening);
        narrowest = narrowest.min(width * BLOCK);
        if let Some(points) = points {
            for pair in points.windows(2) {
                rock.lay_passage(pair[0], pair[1], step, along(pair[1], step), width);
            }
            from = points[points.len() - 1];
            widest = widest_way_out(&points, width);
        } else {
            passages.push(Passage { from: room, to: room + 1, gate: gate_here, narrowest });
            (from, room, gate, narrowest) = (centers[i], room + 1, None, usize::MAX);
            widest = WIDE.1;
        }
    }
    for (k, (&(parent, tile), &to)) in sides.iter().zip(&side_centers).enumerate() {
        let width = passage_width(&mut rng, level);
        let step = step_between(way[parent], tile);
        let gate = rock.lay_between_tiles(centers[parent], to, corner(way[parent]), step, width);
        // The rooms of the way before the parent: its number.
        let from = zigzags[..parent].iter().filter(|&&z| !z).count();
        passages.push(Passage { from, to: room + 1 + k, gate, narrowest: width * BLOCK });
    }

    // The narrow ones last, kept as they are: a precise width.
    rock.dig_passages(NARROWEST + 2);
    rock.wear(&mut rng);
    rock.dig_passages(0);
    rock.clear_crumbs();

    // From a seed of their own: the path of a seed does not depend on them.
    let locks = locks::place(&mut Rng::new(seed ^ 0x10C5), &mut rock, level, &rooms, &passages);
    // Bits left next to what was dug for an exchanger.
    rock.clear_crumbs();
    let mirrors = rock.place_mirrors(&mut rng, &rooms, &locks);
    let mut structures = rock.structures();
    structures.extend(mirrors);
    // Numbered in the whole map.
    let first = structures.len();
    let locks::Locks { structures: added, mut locks, .. } = locks;
    structures.extend(added);
    for lock in &mut locks {
        lock.door += first;
        lock.triggers.iter_mut().for_each(|t| t.trigger += first);
    }
    let map = Map {
        width: rock.width * BLOCK,
        height: rock.height * BLOCK,
        start: rooms[0].center,
        structures,
        ..Map::default()
    };
    PathMap { map, rooms, passages, locks, gifts: Vec::new(), buffer: None }
}

/// A walk of `length` tiles that never comes back on itself, going straight
/// on with chance `straight` at each step.
fn walk(rng: &mut Rng, length: usize, straight: f32) -> Vec<Point> {
    // It can trap itself in its own loops: then another one is drawn.
    loop {
        let mut way: Vec<Point> = vec![(0, 0)];
        let mut heading = DIRECTIONS[rng.below(4)];
        while way.len() < length {
            let here = *way.last().unwrap();
            if !rng.chance(straight) || way.contains(&add(here, heading)) {
                let free: Vec<Point> =
                    DIRECTIONS.into_iter().filter(|&d| !way.contains(&add(here, d)) && d != heading).collect();
                match free.len() {
                    0 if way.contains(&add(here, heading)) => break,
                    0 => {}
                    n => heading = free[rng.below(n)],
                }
            }
            way.push(add(here, heading));
        }
        if way.len() == length {
            return way;
        }
    }
}

/// Up to `count` tiles next to the way, each with the number of the tile of
/// the way it opens from (never the first nor the last); not on the tile the last
/// room goes over.
fn dead_ends(rng: &mut Rng, way: &[Point], more: Option<Point>, count: usize) -> Vec<(usize, Point)> {
    let mut sides: Vec<(usize, Point)> = Vec::new();
    for _ in 0..count * 6 {
        if sides.len() == count {
            break;
        }
        let parent = rng.range(1, way.len() - 1);
        let tile = add(way[parent], DIRECTIONS[rng.below(4)]);
        let taken = way.contains(&tile) || more == Some(tile) || sides.iter().any(|s| s.1 == tile || s.0 == parent);
        if !taken {
            sides.push((parent, tile));
        }
    }
    sides
}

/// Where a room's center goes, around the middle of its tile (blocks).
fn center(rng: &mut Rng, corner: Point) -> Point {
    let around = |rng: &mut Rng, half: usize, by: usize| (half - by + rng.below(2 * by + 1)) as i64;
    add(corner, (around(rng, TILE.0 / 2, CENTER_SHIFT.0), around(rng, TILE.1 / 2, CENTER_SHIFT.1)))
}

/// The points a corridor `width` blocks wide, heading along `step`, goes
/// through in the tile at `corner`: on either side of it in turn. Two of
/// them, or three where there is room to keep rock between the legs.
fn zigzag(rng: &mut Rng, corner: Point, step: Point, width: usize) -> Vec<Point> {
    let side = if rng.chance(0.5) { ZIGZAG_ACROSS } else { -ZIGZAG_ACROSS };
    let middle = add(corner, (TILE.0 as i64 / 2, TILE.1 as i64 / 2));
    let points = [(-ZIGZAG_ALONG, side), (0, -side), (ZIGZAG_ALONG, side)];
    let count = if step.0 != 0 && width <= NARROWEST + 1 { 3 } else { 2 };
    let place = |(a, c): Point| add(middle, (step.0 * a + step.1 * c, step.1 * a + step.0 * c));
    points[..count].iter().copied().map(place).collect()
}

/// The widest passage that may leave a zigzag of this `width` (blocks):
/// wider, it would break through to the last leg once worn. A third leg is
/// close to the way out.
fn widest_way_out(points: &[Point], width: usize) -> usize {
    if points.len() > 2 { width } else { ZIGZAG_WIDEST }
}

/// Width of a passage, in blocks: the higher the level, the more often a
/// narrow one.
fn passage_width(rng: &mut Rng, level: usize) -> usize {
    if rng.chance((0.1 + 0.06 * level as f32).min(0.6)) {
        narrow_width(rng, level)
    } else {
        rng.range(WIDE.0, WIDE.1 + 1)
    }
}

/// Width of a narrow passage, in blocks.
fn narrow_width(rng: &mut Rng, level: usize) -> usize {
    if level >= 4 && rng.chance(0.4) { NARROWEST } else { NARROWEST + 1 }
}

/// The coordinate of `at` along `step`'s axis.
fn along(at: Point, step: Point) -> i64 {
    if step.0 != 0 { at.0 } else { at.1 }
}

/// Where the tile at `corner` ends toward `step`, along that axis.
fn boundary(corner: Point, step: Point) -> i64 {
    match step {
        (1, _) => corner.0 + TILE.0 as i64,
        (-1, _) => corner.0,
        (_, 1) => corner.1 + TILE.1 as i64,
        _ => corner.1,
    }
}

/// The rock the path is dug in, in blocks.
struct Rock {
    width: usize,
    height: usize,
    solid: Vec<bool>,
    /// The passages, as rectangles of blocks (left, top, right, bottom,
    /// exclusive) and their widths. They must stay clear.
    passages: Vec<((i64, i64, i64, i64), usize)>,
}

impl Rock {
    fn new(width: usize, height: usize) -> Self {
        Self { width, height, solid: vec![true; width * height], passages: Vec::new() }
    }

    /// Whether a block is rock; everything off the map is.
    fn is_solid(&self, (x, y): Point) -> bool {
        x < 0
            || y < 0
            || x >= self.width as i64
            || y >= self.height as i64
            || self.solid[y as usize * self.width + x as usize]
    }

    /// Sets the blocks of a rectangle (left, top, right, bottom, exclusive)
    /// to rock or not.
    fn fill(&mut self, (x0, y0, x1, y1): (i64, i64, i64, i64), solid: bool) {
        for y in y0..y1 {
            let row = y as usize * self.width;
            self.solid[row + x0 as usize..row + x1 as usize].fill(solid);
        }
    }

    /// Digs a room around `center`, in the tile at `corner`: a few
    /// rectangles over one another, with some rocks left standing. It goes so many
    /// blocks `longer` than the tile, that way: then it is all of it.
    fn dig_room(&mut self, rng: &mut Rng, kind: RoomKind, corner: Point, center: Point, longer: Point) -> Room {
        let inset = INSET as i64;
        let (left, top) = (corner.0 + inset, corner.1 + inset);
        let (right, bottom) = (corner.0 + TILE.0 as i64 - inset, corner.1 + TILE.1 as i64 - inset);
        let (left, right) = (left + longer.0.min(0), right + longer.0.max(0));
        let (top, bottom) = (top + longer.1.min(0), bottom + longer.1.max(0));
        let mut dug = (center.0, center.1, center.0 + 1, center.1 + 1);
        for _ in 0..3 {
            // The boss's room is as large as they get.
            let mut half = |low, high| if kind == RoomKind::End { high } else { rng.range(low, high) } as i64;
            let (mut x, mut y) = HALF_ROOM;
            if longer != (0, 0) {
                // As far as it can go.
                (x.1, y.1) = (2 * TILE.0, 2 * TILE.1);
            }
            let r = (
                center.0 - half(x.0, x.1),
                center.1 - half(y.0, y.1),
                center.0 + half(x.0, x.1),
                center.1 + half(y.0, y.1),
            );
            let r = (r.0.max(left), r.1.max(top), r.2.min(right), r.3.min(bottom));
            self.fill(r, false);
            dug = (dug.0.min(r.0), dug.1.min(r.1), dug.2.max(r.2), dug.3.max(r.3));
        }
        if matches!(kind, RoomKind::Way | RoomKind::Side) {
            for _ in 0..rng.range(1, 4) {
                let (w, h) = (rng.range(3, 8) as i64, rng.range(3, 8) as i64);
                let x = dug.0 + rng.below((dug.2 - dug.0 - w) as usize) as i64;
                let y = dug.1 + rng.below((dug.3 - dug.1 - h) as usize) as i64;
                self.fill((x, y, x + w, y + h), true);
            }
        }
        let b = BLOCK as i64;
        let bounds = [dug.0, dug.1, dug.2, dug.3].map(|v| (v * b) as usize);
        let center = ((center.0 * b) as f32, (center.1 * b) as f32);
        Room { kind, center, bounds: (bounds[0], bounds[1], bounds[2], bounds[3]) }
    }

    /// The blocks of the tiles, but for each one's outermost blocks.
    fn inner_blocks(&self) -> Vec<Point> {
        let border = BORDER as i64;
        let inside = |v: i64, tile: usize| (1..tile as i64 - 1).contains(&((v - border).rem_euclid(tile as i64)));
        (border..self.height as i64 - border)
            .flat_map(|y| (border..self.width as i64 - border).map(move |x| (x, y)))
            .filter(|&(x, y)| inside(x, TILE.0) && inside(y, TILE.1))
            .collect()
    }

    /// Wears the walls and the rocks of what is dug, so that they look like
    /// a cave's rather than drawn with a ruler: blocks near the open ground
    /// are scattered, then each follows most of its neighbors. The outermost
    /// blocks of a tile stay: only passages lead from one to the next.
    fn wear(&mut self, rng: &mut Rng) {
        let blocks = self.inner_blocks();
        let around = |r: i64| (-r..=r).flat_map(move |y| (-r..=r).map(move |x| (x, y)));
        let mut next = self.solid.clone();
        for &at in &blocks {
            if self.is_solid(at) && around(2).any(|d| !self.is_solid(add(at, d))) && rng.chance(0.5) {
                next[at.1 as usize * self.width + at.0 as usize] = false;
            }
        }
        self.solid = next;
        for _ in 0..3 {
            let mut next = self.solid.clone();
            for &at in &blocks {
                let solid = around(1).filter(|&d| self.is_solid(add(at, d))).count();
                next[at.1 as usize * self.width + at.0 as usize] = solid >= 5;
            }
            self.solid = next;
        }
    }

    /// Digs the passages at least `narrowest` blocks wide.
    fn dig_passages(&mut self, narrowest: usize) {
        for k in 0..self.passages.len() {
            let (rect, width) = self.passages[k];
            if width >= narrowest {
                self.fill(rect, false);
            }
        }
    }

    /// Whether a passage goes through this block.
    fn on_a_passage(&self, (x, y): Point) -> bool {
        self.passages.iter().any(|&((x0, y0, x1, y1), _)| (x0..x1).contains(&x) && (y0..y1).contains(&y))
    }

    /// Clears the bits of rock too small to mean anything: strips one block
    /// thick, then pieces of fewer than `CRUMB` blocks. A tile's outermost
    /// blocks stay, as in `wear`.
    fn clear_crumbs(&mut self) {
        for at in self.inner_blocks() {
            let open = |d: Point| !self.is_solid(add(at, d));
            if self.is_solid(at) && ((open((1, 0)) && open((-1, 0))) || (open((0, 1)) && open((0, -1)))) {
                self.solid[at.1 as usize * self.width + at.0 as usize] = false;
            }
        }
        for at in self.inner_blocks() {
            if !self.is_solid(at) {
                continue;
            }
            let mut piece = vec![at];
            let mut next = 0;
            while next < piece.len() && piece.len() < CRUMB {
                for d in DIRECTIONS {
                    let n = add(piece[next], d);
                    if self.is_solid(n) && !piece.contains(&n) {
                        piece.push(n);
                    }
                }
                next += 1;
            }
            if piece.len() < CRUMB {
                piece.iter().for_each(|b| self.solid[b.1 as usize * self.width + b.0 as usize] = false);
            }
        }
    }

    /// Lays out a passage `width` blocks wide from `from`, in the tile at
    /// `corner`, to `to` in the next one along `step`. It turns before it
    /// leaves its tile, so that it crosses the border straight. Returns that
    /// crossing, its gate (map cells).
    fn lay_between_tiles(&mut self, from: Point, to: Point, corner: Point, step: Point, width: usize) -> Rect {
        let (before, after) = (width as i64 / 2, width as i64 - width as i64 / 2);
        let border = boundary(corner, step);
        let turn = if step.0 + step.1 > 0 { border - 1 - after } else { border + 1 + before };
        self.lay_passage(from, to, step, turn, width);
        let across = if step.0 != 0 { to.1 } else { to.0 };
        let (a, c) = ((border - 1, border + 1), (across - before, across + after));
        let (x, y) = if step.0 != 0 { (a, c) } else { (c, a) };
        let cells = |v: i64| v as usize * BLOCK;
        (cells(x.0), cells(y.0), cells(x.1), cells(y.1))
    }

    /// Lays out a passage `width` blocks wide from `from` to `to`: along
    /// `step`'s axis up to `turn`, across, then along again. It is dug by
    /// `dig_passages`.
    fn lay_passage(&mut self, from: Point, to: Point, step: Point, turn: i64, width: usize) {
        let corners = if step.0 != 0 {
            [from, (turn, from.1), (turn, to.1), to]
        } else {
            [from, (from.0, turn), (to.0, turn), to]
        };
        let before = width as i64 / 2;
        let after = width as i64 - before;
        for pair in corners.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let r = (a.0.min(b.0) - before, a.1.min(b.1) - before, a.0.max(b.0) + after, a.1.max(b.1) + after);
            self.passages.push((r, width));
        }
    }

    /// A mirror in some of the rooms, off the passages' and the locks' way.
    fn place_mirrors(&self, rng: &mut Rng, rooms: &[Room], locks: &locks::Locks) -> Vec<Structure> {
        let mut mirrors = Vec::new();
        for room in rooms.iter().filter(|r| matches!(r.kind, RoomKind::Way | RoomKind::Side)) {
            if !rng.chance(0.6) {
                continue;
            }
            for _ in 0..12 {
                let shape = mirror(rng);
                let (w, h) = shape.size();
                let (x0, y0, x1, y1) = room.bounds;
                if x1 - x0 <= w || y1 - y0 <= h {
                    continue;
                }
                let at = (x0 + rng.below(x1 - x0 - w), y0 + rng.below(y1 - y0 - h));
                let free = shape.cells().all(|(x, y)| {
                    let block = (((x + at.0) / BLOCK) as i64, ((y + at.1) / BLOCK) as i64);
                    !self.is_solid(block) && !self.on_a_passage(block)
                });
                if free && !locks.in_the_way((at.0, at.1, at.0 + w, at.1 + h)) {
                    mirrors.push(Structure::mirror_shaped(at, shape));
                    break;
                }
            }
        }
        mirrors
    }

    /// The rock as scenery, cut in pieces of one screen: nothing in the
    /// game then has to walk more than what is near.
    fn structures(&self) -> Vec<Structure> {
        let piece = (SCREEN_WIDTH / BLOCK, SCREEN_HEIGHT / BLOCK);
        let mut structures = Vec::new();
        for top in (0..self.height).step_by(piece.1) {
            for left in (0..self.width).step_by(piece.0) {
                let (right, bottom) = ((left + piece.0).min(self.width), (top + piece.1).min(self.height));
                let blocks = (top..bottom).flat_map(|y| (left..right).map(move |x| (x, y)));
                let cells = blocks.filter(|&(x, y)| self.solid[y * self.width + x]).flat_map(|(x, y)| {
                    (0..BLOCK).flat_map(move |dy| (0..BLOCK).map(move |dx| (x * BLOCK + dx, y * BLOCK + dy)))
                });
                let Some((shape, at)) = Footprint::from_cells(cells) else { continue };
                // The rock goes on in the next piece: no outline there.
                let b = BLOCK as i64;
                let shape = shape.joined_to(|x, y| {
                    self.is_solid(((x + at.0 as i64).div_euclid(b), (y + at.1 as i64).div_euclid(b)))
                });
                structures.push(Structure::bedrock_shaped(at, shape));
            }
        }
        structures
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::UNIT_RADIUS;
    use std::collections::VecDeque;

    /// The places the ship's center can reach from the start, on a grid of
    /// half blocks, given the walls.
    pub(super) fn reached(map: &Map) -> impl Fn((f32, f32)) -> bool + use<> {
        const STEP: usize = BLOCK / 2;
        let (cols, rows) = (map.width / STEP, map.height / STEP);
        let mut wall = vec![false; map.width * map.height];
        for s in map.structures.iter().filter(|s| !s.is_broken()) {
            s.cells().for_each(|(x, y)| wall[y * map.width + x] = true);
        }
        let r = UNIT_RADIUS as usize + 1;
        let fits = |c: usize, l: usize| {
            let (x, y) = (c * STEP, l * STEP);
            x >= r
                && y >= r
                && x + r <= map.width
                && y + r <= map.height
                && (y - r..y + r).all(|y| (x - r..x + r).all(|x| !wall[y * map.width + x]))
        };
        let at = |p: (f32, f32)| (p.0 as usize / STEP, p.1 as usize / STEP);
        let mut seen = vec![false; cols * rows];
        let mut queue = VecDeque::from([at(map.start)]);
        while let Some((c, l)) = queue.pop_front() {
            if seen[l * cols + c] || !fits(c, l) {
                continue;
            }
            seen[l * cols + c] = true;
            queue.extend([(c + 1, l), (c - 1, l), (c, l + 1), (c, l - 1)].iter().filter(|p| p.0 < cols && p.1 < rows));
        }
        move |p| seen[at(p).1 * cols + at(p).0]
    }

    /// The map of `level` drawn from `seed`, its doors open.
    fn open_path(seed: u64, level: u32) -> PathMap {
        let mut path = generate(seed, level);
        path.map.structures.retain(|s| s.door_lock().is_none());
        path
    }

    #[test]
    fn every_room_can_be_reached_at_every_level() {
        for level in 1..=MAX_LEVEL {
            for seed in 0..6 {
                let path = open_path(seed, level);
                assert_eq!(path.map.check(), Ok(()), "seed {seed}, level {level}");
                let reached = reached(&path.map);
                for room in &path.rooms {
                    assert!(reached(room.center), "seed {seed}, level {level}: no way to {room:?}");
                }
            }
        }
    }

    #[test]
    fn closing_a_gate_closes_the_way_and_nothing_goes_round() {
        for level in [1, 5, 10] {
            for seed in 0..6 {
                let path = open_path(seed, level);
                let ways = path.rooms.iter().filter(|r| r.kind != RoomKind::Side).count();
                assert_eq!(path.passages.len(), path.rooms.len() - 1);
                for (i, passage) in path.passages.iter().enumerate() {
                    // A door in the gate fits exactly between the rock, and
                    // cuts off all the rooms after it, and only them.
                    let mut map = path.map.clone();
                    map.structures.push(Structure::scenery(passage.gate));
                    assert_eq!(map.check(), Ok(()), "seed {seed}, level {level}: gate {i}");
                    let reached = reached(&map);
                    for (k, room) in path.rooms.iter().enumerate() {
                        let cut = if i < ways - 1 {
                            // A dead end goes with the room it opens from.
                            let door = path.passages.iter().find(|p| p.to == k);
                            let on_way = if k < ways { k } else { door.unwrap().from };
                            on_way > passage.from
                        } else {
                            k == passage.to
                        };
                        assert_eq!(reached(room.center), !cut, "seed {seed}, level {level}: gate {i}, room {k}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_path_goes_from_the_start_to_the_end_and_grows_with_the_level() {
        let rooms = |level| {
            (0..20)
                .map(|seed| {
                    let path = generate(seed, level);
                    let count = |kind| path.rooms.iter().filter(|r| r.kind == kind).count();
                    assert_eq!((count(RoomKind::Start), count(RoomKind::End)), (1, 1));
                    assert_eq!((path.rooms[0].kind, path.rooms[0].center), (RoomKind::Start, path.map.start));
                    path.rooms.len()
                })
                .sum::<usize>()
        };
        assert!(rooms(1) < rooms(4) && rooms(4) < rooms(8));
    }

    #[test]
    fn a_large_last_room_is_longer_and_all_of_it_can_be_reached() {
        for seed in 0..60 {
            let level = seed as u32 % MAX_LEVEL + 1;
            let path = generate_with(seed, level, true);
            let (number, end) = path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).unwrap();
            let (x0, y0, x1, y1) = end.bounds;
            let (w, h) = (x1 - x0, y1 - y0);
            assert!((w > 400 && h > 200) || (w > 260 && h > 280), "seed {seed}: {w} x {h}");
            assert_eq!(path.passages.iter().filter(|p| p.to == number || p.from == number).count(), 1);
            // From its center to each of its corners, a little inside.
            let mut wall = vec![false; path.map.width * path.map.height];
            for s in path.map.structures.iter().filter(|s| s.is_bedrock()) {
                s.cells().for_each(|(x, y)| wall[y * path.map.width + x] = true);
            }
            let blocks = |v: usize| v / BLOCK;
            let open = |(x, y): (usize, usize)| !wall[y * BLOCK * path.map.width + x * BLOCK];
            let (mut seen, mut todo) =
                (std::collections::BTreeSet::new(), vec![(blocks(x0 + w / 2), blocks(y0 + h / 2))]);
            while let Some((x, y)) = todo.pop() {
                let inside = (blocks(x0)..blocks(x1)).contains(&x) && (blocks(y0)..blocks(y1)).contains(&y);
                if inside && open((x, y)) && seen.insert((x, y)) {
                    todo.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
                }
            }
            let all = blocks(w) * blocks(h);
            assert!(seen.len() * 100 > all * 90, "seed {seed}: {} blocks of {all}", seen.len());
        }
    }

    #[test]
    fn the_same_seed_and_level_give_the_same_path() {
        assert_eq!(generate(3, 2), generate(3, 2));
        assert_ne!(generate(3, 2), generate(4, 2));
        assert_ne!(generate(3, 2), generate(3, 3));
    }

    #[test]
    fn the_rock_shows_no_seam_between_its_pieces() {
        let path = generate(1, 3);
        let mut wall = vec![false; path.map.width * path.map.height];
        let rock = || path.map.structures.iter().filter(|s| s.is_bedrock());
        for s in rock() {
            s.cells().for_each(|(x, y)| wall[y * path.map.width + x] = true);
        }
        for s in rock() {
            let (left, top) = s.position();
            for edge in s.shape().outline() {
                let (x, y) = (left + edge.from.0, top + edge.from.1);
                assert!(x > 0 && y > 0, "an outline along the map's edge");
                let sides = if edge.from.0 == edge.to.0 { ((x - 1, y), (x, y)) } else { ((x, y - 1), (x, y)) };
                let is_wall = |(x, y): (usize, usize)| wall[y * path.map.width + x];
                assert!(is_wall(sides.0) != is_wall(sides.1), "an edge inside the rock at ({x}, {y})");
            }
        }
    }

    #[test]
    fn every_path_has_a_precise_passage_and_no_crumbs() {
        for level in [1, 2, 6] {
            for seed in 0..20 {
                let path = generate(seed, level);
                let on_the_way = path.passages.iter().filter(|p| path.rooms[p.to].kind != RoomKind::Side);
                let narrowest = on_the_way.map(|p| p.narrowest).min().unwrap();
                assert!(narrowest <= (NARROWEST + 1) * BLOCK, "seed {seed}, level {level}: {narrowest} at the least");
                let mut wall = vec![false; path.map.width * path.map.height];
                for s in path.map.structures.iter().filter(|s| s.is_bedrock()) {
                    s.cells().for_each(|(x, y)| wall[y * path.map.width + x] = true);
                }
                let (cols, rows) = (path.map.width / BLOCK, path.map.height / BLOCK);
                let mut left: Vec<bool> =
                    (0..cols * rows).map(|k| wall[k / cols * BLOCK * path.map.width + k % cols * BLOCK]).collect();
                for k in 0..left.len() {
                    let mut piece = Vec::new();
                    let mut stack = vec![k];
                    while let Some(k) = stack.pop() {
                        if std::mem::take(&mut left[k]) {
                            piece.push(k);
                            let (x, y) = (k % cols, k / cols);
                            stack.extend((x > 0).then(|| k - 1));
                            stack.extend((x + 1 < cols).then(|| k + 1));
                            stack.extend((y > 0).then(|| k - cols));
                            stack.extend((y + 1 < rows).then(|| k + cols));
                        }
                    }
                    assert!(piece.is_empty() || piece.len() >= CRUMB, "seed {seed}, level {level}: {piece:?}");
                }
            }
        }
    }

    #[test]
    fn a_zigzag_cannot_be_cut_short() {
        // Every leg must be flown: with a wall across any of them, no way
        // through is left; for every width, and every width of the way out.
        const WIDTHS: [usize; 3] = [NARROWEST, NARROWEST + 1, ZIGZAG_WIDEST];
        let cases = DIRECTIONS.into_iter().flat_map(|step| (0..60).map(move |seed| (step, seed)));
        let cases = cases.flat_map(|(step, seed)| WIDTHS.map(|width| (step, seed, width)));
        for (step, seed, width, out) in cases.flat_map(|(step, seed, width)| WIDTHS.map(|out| (step, seed, width, out)))
        {
            let corner = |x: i64, y: i64| (BORDER as i64 + x * TILE.0 as i64, BORDER as i64 + y * TILE.1 as i64);
            let at = corner(1, 1);
            let dig = || {
                let mut rng = Rng::new(seed);
                let mut rock = Rock::new(3 * TILE.0 + 2 * BORDER, 3 * TILE.1 + 2 * BORDER);
                let (before, after) = (corner(1 - step.0, 1 - step.1), corner(1 + step.0, 1 + step.1));
                let (from, to) = (center(&mut rng, before), center(&mut rng, after));
                let points = zigzag(&mut rng, at, step, width);
                rock.lay_between_tiles(from, points[0], before, step, width);
                for pair in points.windows(2) {
                    rock.lay_passage(pair[0], pair[1], step, along(pair[1], step), width);
                }
                let out = out.min(widest_way_out(&points, width));
                rock.lay_between_tiles(points[points.len() - 1], to, at, step, out);
                rock.dig_passages(NARROWEST + 2);
                rock.wear(&mut rng);
                rock.dig_passages(0);
                rock.clear_crumbs();
                (rock, points, from, to)
            };
            let (_, points, ..) = dig();
            // The legs across the way, blocked halfway along; and the last
            // one along it, blocked past the last turn.
            let half = width as i64 / 2;
            let across: Vec<(Point, bool)> = points
                .windows(2)
                .map(|p| if step.0 != 0 { ((p[1].0, at.1 + 20), true) } else { ((at.0 + 25, p[1].1), true) })
                .chain([(add(points[points.len() - 1], (step.0 * (half + 2), step.1 * (half + 2))), false)])
                .collect();
            for (wall, crosses) in across {
                let (mut rock, _, from, to) = dig();
                // Wide enough for the worn sides of that leg, or of the way
                // out.
                let half = if crosses { half } else { half.max(out as i64 / 2) };
                let thick_x = (step.0 != 0) != crosses;
                let (x, y) = if thick_x { (1, half + 3) } else { (half + 3, 1) };
                rock.fill((wall.0 - x, wall.1 - y, wall.0 + x, wall.1 + y), true);
                let mut seen = vec![false; rock.solid.len()];
                let mut stack = vec![from];
                while let Some(b) = stack.pop() {
                    if !rock.is_solid(b)
                        && !std::mem::replace(&mut seen[b.1 as usize * rock.width + b.0 as usize], true)
                    {
                        stack.extend(DIRECTIONS.map(|d| add(b, d)));
                    }
                }
                let reached = seen[to.1 as usize * rock.width + to.0 as usize];
                assert!(!reached, "step {step:?}, seed {seed}, widths {width} and {out}: a way round {wall:?}");
            }
        }
    }
}
