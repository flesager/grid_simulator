// SPDX-License-Identifier: GPL-3.0-or-later
//! Paths made of rooms drawn by hand (`rooms/*.txt`), each in one of eight positions,
//! joined at random by short passages. What a level holds, and in which order, is chosen
//! (see `plan`): puzzles and fights in turn, what the boss will ask for, and the buffer
//! room before it.
//!
//! In a drawing one comes in from the left and leaves by the right. A character is a
//! block of 6 cells:
//!
//! - `%` the rock, `.` open ground, `#` plain wall, `m` a mirror, `~` a ditch (waves go
//!   over it, ships do not), `n` the mouth of a burrow, in the rock, `u` one
//!   that every second pack comes out of;
//! - `w` a well of violet; `t` a trigger, `a` a gauge, `V` the mast of a small vane, `d` a
//!   door, `G` a door that any wave opens, `P` where the player starts or comes back, `h` a
//!   hull point to take, `b` a bomb, `s` a small moth that sits in the way, `r` the iris
//!   of an eye;
//! - in the room before the boss, `N` the nest where one is whole again and, in the
//!   rock, `M` the medal of who waits behind.
//!
//! Then a line for what needs one, places being those of top left blocks:
//!
//! - `trigger COL ROW COLOR LOCK`, `door COL ROW LOCK`: as in `map_text`. Lock 1 is that
//!   of the way out, 9 that of a detour, 2 to 7 those of doors that hide a trigger, 8 that of
//!   what opens nothing (a moth's lamps);
//! - `gauge COL ROW COLOR LOCK`: a trigger that leaks;
//! - `vane COL ROW WAY COLOR LOCK`: the way its arrow points at first (`left`, `right`,
//!   `up`, `down`), and the trigger on its tail;
//! - `eye COL ROW WAY LOCK`: the way it looks, and the lock it keeps shut;
//! - `den LOCK`: enemies live there, and keep that lock shut;
//! - `fire COL ROW at COL ROW COLOR`: how to set each trigger off, in the same order, vanes last,
//!   for the tests to try; `v` is let go after it was taken from the well.

use super::{BLOCK, BORDER, Lock, Passage, PathMap, Point, Rock, Room, RoomKind, TriggerPlace, add};
use crate::arena::{Burrow, Den, Eye, Moth, Pack, Vane, Well};
use crate::footprint::{Footprint, Side};
use crate::map::Map;
use crate::rng::Rng;
use crate::structure::{Rect, Structure, outward};
use crate::tuning::{SHOT_LEVELS, VIOLET};

/// Side of the passages, half of it, in blocks.
const HALF_WAY: i64 = 2;
/// Rock left between a room and what is not next to it on the way, in blocks.
const APART: i64 = 2;
/// The boss's room: across the map, and down; and how much longer than that a large one
/// is, along the way in.
const LAIR: Point = (46, 36);
/// That of the Weathercock: in a larger one, its squalls hit nearly twice as often.
const NARROWER: Point = (40, 32);
const LARGER: Point = (24, 14);

/// What waits to be taken on a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GiftKind {
    /// A hull point more, for the level.
    Hull,
    Bomb,
}

/// The room before the boss's (its number), and what is drawn there (map cells): the nest
/// that mends the hull, and the medal of the boss.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Buffer {
    pub room: usize,
    pub nest: (f32, f32),
    pub medal: (f32, f32),
}

/// A gift, and where it is (map cells).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gift {
    pub at: (f32, f32),
    pub kind: GiftKind,
}

/// A room of a level: its drawing, and the packs that live there.
struct Stop {
    drawn: &'static str,
    packs: &'static [Pack],
}

const fn stop(drawn: &'static str) -> Stop {
    Stop { drawn, packs: &[] }
}

const START: Stop = stop(include_str!("rooms/start.txt"));
const TWO_BUTTONS: Stop = stop(include_str!("rooms/two_buttons.txt"));
const CORNER: Stop = stop(include_str!("rooms/corner.txt"));
const BUFFER: Stop = stop(include_str!("rooms/buffer.txt"));

const fn bars(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/bars.txt"), packs }
}

const LATCHES: Stop = stop(include_str!("rooms/latches.txt"));
const WELL: Stop = stop(include_str!("rooms/well.txt"));

const fn latches_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/latches_den.txt"), packs }
}

const VANE: Stop = stop(include_str!("rooms/vane.txt"));
const MOTH: Stop = stop(include_str!("rooms/moth.txt"));
const EYE: Stop = stop(include_str!("rooms/eye.txt"));
const RELAY: Stop = stop(include_str!("rooms/relay.txt"));
const TWO_MIRRORS: Stop = stop(include_str!("rooms/two_mirrors.txt"));

const fn pillars(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/pillars.txt"), packs }
}

const fn pump(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/pump.txt"), packs }
}

const fn vane_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/vane_den.txt"), packs }
}

const fn moth_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/moth_den.txt"), packs }
}

const fn moat(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("rooms/moat.txt"), packs }
}

const BLUE: Pack = Pack::Same(SHOT_LEVELS[0]);
const RED: Pack = Pack::Same(SHOT_LEVELS[2]);

/// Level 1, the Bell: one button for each.
const BELL: &[Stop] =
    &[START, TWO_BUTTONS, bars(&[BLUE, BLUE, BLUE]), CORNER, pillars(&[RED, BLUE, RED]), RELAY, BUFFER];

/// Level 2, Carcinos: break two things, and a third one opens.
const CARCINOS: &[Stop] = &[
    START,
    LATCHES,
    bars(&[BLUE, RED, BLUE]),
    WELL,
    moat(&[RED, BLUE, RED]),
    TWO_MIRRORS,
    latches_with(&[BLUE, RED, BLUE]),
    BUFFER,
];

/// Level 3, the Weathercock: off its arrow, round to its tail.
const WEATHERCOCK: &[Stop] = &[
    START,
    VANE,
    pillars(&[BLUE, RED, BLUE]),
    CORNER,
    pump(&[BLUE, BLUE, BLUE]),
    RELAY,
    vane_with(&[BLUE, RED, BLUE]),
    BUFFER,
];

/// Level 7, the Moth: it comes to your shots.
const THE_MOTH: &[Stop] = &[
    START,
    MOTH,
    bars(&[Pack::Trio, BLUE, Pack::Trio]),
    WELL,
    EYE,
    TWO_MIRRORS,
    moth_with(&[RED, Pack::Trio, BLUE]),
    BUFFER,
];

/// The rooms of a level, up to its boss's: none if it is not drawn by hand yet.
fn plan(level: u32) -> Option<&'static [Stop]> {
    match level {
        1 => Some(BELL),
        2 => Some(CARCINOS),
        3 => Some(WEATHERCOCK),
        7 => Some(THE_MOTH),
        _ => None,
    }
}

/// The path of a level drawn by hand, from a seed: none if it is not one. Its last room
/// is `large` if the boss wants it.
pub fn generate_drawn(seed: u64, level: u32, large: bool) -> Option<PathMap> {
    let stops = plan(level)?;
    let drawings: Vec<Drawing> = stops.iter().map(|s| Drawing::read(s.drawn)).collect();
    let mut rng = Rng::new(seed);
    let lair = if level == 3 { NARROWER } else { LAIR };
    let layout = std::iter::repeat_with(|| Layout::lay(&mut rng, &drawings, lair, large)).flatten().next();
    let packs: Vec<&[Pack]> = stops.iter().map(|s| s.packs).collect();
    layout.map(|l| l.dig(&drawings, &packs))
}

/// A box of blocks: left, top, right, bottom, exclusive.
type Box = (i64, i64, i64, i64);

fn touch(a: Box, b: Box, apart: i64) -> bool {
    a.0 - apart < b.2 && b.0 < a.2 + apart && a.1 - apart < b.3 && b.1 < a.3 + apart
}

/// How to set a trigger off: from where, toward where (blocks), with which color.
#[derive(Clone, Copy, Debug)]
struct Fire {
    from: Point,
    at: Point,
    color: f32,
}

/// A room, as its text says.
#[derive(Clone, Debug, Default)]
struct Drawing {
    grid: Vec<Vec<char>>,
    /// Where, their color, their lock, and whether they leak.
    triggers: Vec<(Point, f32, usize, bool)>,
    /// Where, the way they point, their color, their lock.
    vanes: Vec<(Point, Side, f32, usize)>,
    doors: Vec<(Point, usize)>,
    den: Option<usize>,
    /// Where the irises are, the side they look to, their lock.
    eyes: Vec<(Point, Side, usize)>,
    fires: Vec<Fire>,
}

impl Drawing {
    /// Reads a drawing. They are part of the game: what is wrong with one is a bug.
    fn read(text: &str) -> Self {
        let mut d = Self::default();
        for line in text.lines().filter(|l| !l.starts_with(';') && !l.is_empty()) {
            let words: Vec<&str> = line.split_whitespace().collect();
            let number = |k: usize| words[k].parse::<i64>().unwrap_or_else(|_| panic!("a number in: {line}"));
            let color = |k: usize| match words[k] {
                "b" => SHOT_LEVELS[0],
                "g" => SHOT_LEVELS[1],
                "r" => SHOT_LEVELS[2],
                "v" => VIOLET,
                _ => panic!("a color in: {line}"),
            };
            let side = |k: usize| match words[k] {
                "left" => Side::Left,
                "right" => Side::Right,
                "up" => Side::Top,
                "down" => Side::Bottom,
                _ => panic!("a side in: {line}"),
            };
            match words[0] {
                kind @ ("trigger" | "gauge") => {
                    d.triggers.push(((number(1), number(2)), color(3), number(4) as usize, kind == "gauge"))
                }
                "vane" => {
                    d.vanes.push(((number(1), number(2)), side(3), color(4), number(5) as usize));
                }
                "eye" => d.eyes.push(((number(1), number(2)), side(3), number(4) as usize)),
                "door" => d.doors.push(((number(1), number(2)), number(3) as usize)),
                "den" => d.den = Some(number(1) as usize),
                "fire" => {
                    d.fires.push(Fire { from: (number(1), number(2)), at: (number(4), number(5)), color: color(6) })
                }
                _ => d.grid.push(line.chars().collect()),
            }
        }
        assert!(d.grid.iter().all(|row| row.len() == d.grid[0].len()), "uneven rows: {}", d.grid[0].len());
        d.check(text);
        d
    }

    /// What a slip in a drawing would leave unseen: a line about nothing, a door that
    /// fills half of the way out...
    fn check(&self, text: &str) {
        let places = |letter| match letter {
            't' | 'a' => self.triggers.iter().filter(|t| t.3 == (letter == 'a')).map(|t| t.0).collect(),
            'r' => self.eyes.iter().map(|t| t.0).collect(),
            'V' => self.vanes.iter().map(|t| t.0).collect(),
            'd' => self.doors.iter().map(|t| t.0).collect(),
            _ => self.find('G').into_iter().collect::<Vec<_>>(),
        };
        for letter in ['t', 'a', 'V', 'r', 'd', 'G'] {
            let (groups, places) = (self.groups(letter), places(letter));
            assert_eq!(groups.len(), places.len(), "a line for each `{letter}` in:\n{text}");
            for at in places {
                assert_eq!(self.at(at), letter, "no `{letter}` at {at:?} in:\n{text}");
                let (x0, y0, x1, y1) = self.box_from(at);
                let whole = groups.iter().find(|g| g.contains(&at)).is_some_and(|g| {
                    let inside = |p: &Point| (x0..x1).contains(&p.0) && (y0..y1).contains(&p.1);
                    g.len() as i64 == (x1 - x0) * (y1 - y0) && g.iter().all(inside)
                });
                assert!(whole, "`{letter}` at {at:?} is not a rectangle from its top left block in:\n{text}");
            }
        }
        let opens = self.den.is_none() || self.find('n').is_some();
        assert!(opens, "those who live there have no burrow in:\n{text}");
        let (x, _) = self.size();
        let (top, _) = self.way(x - 1).expect("a way out");
        let shut = self.at((x - 1, top)) == 'd';
        assert!(!shut || self.doors.contains(&((x - 1, top), 1)), "the way out has lock 1 in:\n{text}");
        assert_eq!(self.fires.len(), self.triggers.len() + self.vanes.len(), "a shot for each trigger in:\n{text}");
        let vanes = self.vanes.iter().map(|v| v.3).chain(self.eyes.iter().map(|e| e.2));
        let locks =
            self.triggers.iter().map(|t| t.2).chain(vanes).chain(self.doors.iter().map(|d| d.1)).chain(self.den);
        assert!(locks.into_iter().all(|l| (1..LOCKS).contains(&l)), "locks from 1 to 9 in:\n{text}");
    }

    fn size(&self) -> Point {
        (self.grid[0].len() as i64, self.grid.len() as i64)
    }

    fn at(&self, (x, y): Point) -> char {
        let inside = x >= 0 && y >= 0 && x < self.size().0 && y < self.size().1;
        if inside { self.grid[y as usize][x as usize] } else { '%' }
    }

    fn blocks(&self) -> impl Iterator<Item = (Point, char)> + '_ {
        let (w, h) = self.size();
        (0..h).flat_map(move |y| (0..w).map(move |x| ((x, y), self.at((x, y)))))
    }

    /// The first block with this letter.
    fn find(&self, letter: char) -> Option<Point> {
        self.blocks().find(|&(_, c)| c == letter).map(|(at, _)| at)
    }

    /// The box of blocks of one letter that starts there.
    fn box_from(&self, (x, y): Point) -> Box {
        let same = |p: Point| self.at(p) == self.at((x, y));
        let right = (x..).find(|&i| !same((i, y))).expect("it ends");
        (x, y, right, (y..).find(|&j| !same((x, j))).expect("it ends"))
    }

    /// The groups of touching blocks with this letter.
    fn groups(&self, letter: char) -> Vec<Vec<Point>> {
        let mut left: Vec<Point> = self.blocks().filter(|b| b.1 == letter).map(|b| b.0).collect();
        let mut groups = Vec::new();
        while let Some(first) = left.pop() {
            let mut group = vec![first];
            let mut next = 0;
            while next < group.len() {
                let near = |p: &Point| (p.0 - group[next].0).abs() + (p.1 - group[next].1).abs() == 1;
                let (more, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(near);
                group.extend(more);
                left = rest;
                next += 1;
            }
            groups.push(group);
        }
        groups
    }

    /// The rows of the way through this column: the first one, and past the last one.
    fn way(&self, column: i64) -> Option<(i64, i64)> {
        let open = |y: &i64| matches!(self.at((column, *y)), '.' | 'd' | 'G');
        let first = (0..self.size().1).find(open)?;
        Some((first, (first..).find(|y| !open(y))?))
    }

    /// The middle of the way in, and of the way out, on their sides.
    fn way_in(&self) -> Option<Point> {
        self.way(0).map(|(a, b)| (0, (a + b) / 2))
    }

    fn way_out(&self) -> Point {
        let (a, b) = self.way(self.size().0 - 1).expect("a room has a way out");
        (self.size().0, (a + b) / 2)
    }
}

/// A drawing put on the map: which way one goes through it, whether it is seen in a
/// mirror, and its corner, in blocks.
#[derive(Clone, Copy, Debug)]
struct Pose {
    size: Point,
    heading: Point,
    flipped: bool,
    corner: Point,
}

impl Pose {
    fn new(size: Point, heading: Point, flipped: bool) -> Self {
        Self { size, heading, flipped, corner: (0, 0) }
    }

    /// Where a corner of blocks of the drawing goes.
    fn point(&self, (x, y): Point) -> Point {
        let (w, h) = self.size;
        let y = if self.flipped { h - y } else { y };
        let turned = match self.heading {
            (1, 0) => (x, y),
            (0, 1) => (h - y, x),
            (-1, 0) => (w - x, h - y),
            _ => (y, w - x),
        };
        add(self.corner, turned)
    }

    fn rect(&self, (x0, y0, x1, y1): Box) -> Box {
        let (a, b) = (self.point((x0, y0)), self.point((x1, y1)));
        (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1))
    }

    fn block(&self, (x, y): Point) -> Point {
        let r = self.rect((x, y, x + 1, y + 1));
        (r.0, r.1)
    }

    fn all(&self) -> Box {
        self.rect((0, 0, self.size.0, self.size.1))
    }

    /// The same, moved so that this point of the drawing goes there.
    fn with(self, point: Point, there: Point) -> Self {
        let at = self.point(point);
        Self { corner: add(self.corner, (there.0 - at.0, there.1 - at.1)), ..self }
    }

    /// The middle of a block, in map cells.
    fn middle(&self, at: Point) -> (f32, f32) {
        let (x, y) = self.block(at);
        (((x as f32) + 0.5) * BLOCK as f32, ((y as f32) + 0.5) * BLOCK as f32)
    }

    /// The side of the map that a side of the drawing goes to.
    fn side(&self, side: Side) -> Side {
        let way = match side {
            Side::Left => (-1, 0),
            Side::Right => (1, 0),
            Side::Top => (0, -1),
            Side::Bottom => (0, 1),
        };
        let (from, to) = (self.point((0, 0)), self.point(way));
        match (to.0 - from.0, to.1 - from.1) {
            (-1, _) => Side::Left,
            (1, _) => Side::Right,
            (_, -1) => Side::Top,
            _ => Side::Bottom,
        }
    }
}

/// Where the rooms and the passages go.
struct Layout {
    rooms: Vec<Pose>,
    passages: Vec<Box>,
    lair: Box,
}

impl Layout {
    /// Puts the rooms one after the other, or nothing if two of them meet.
    fn lay(rng: &mut Rng, drawings: &[Drawing], lair: Point, large: bool) -> Option<Self> {
        let mut heading = super::DIRECTIONS[rng.below(4)];
        let pose = |rng: &mut Rng, d: &Drawing, heading| Pose::new(d.size(), heading, rng.chance(0.5));
        let mut rooms = vec![pose(rng, &drawings[0], heading)];
        let mut passages: Vec<Box> = Vec::new();
        for (k, drawing) in drawings.iter().enumerate().skip(1) {
            let from = rooms[k - 1].point(drawings[k - 1].way_out());
            let entry = drawing.way_in().expect("a room has a way in");
            let go = |p: Point, way: Point, far: i64| (p.0 + far * way.0, p.1 + far * way.1);
            let before = heading;
            if rng.chance(0.65) {
                // A quarter turn, one way or the other.
                heading = if rng.chance(0.5) { (-heading.1, heading.0) } else { (heading.1, -heading.0) };
            }
            let room = pose(rng, drawing, heading).with(entry, from);
            let (to, mut dug) = if heading == before {
                let to = go(from, heading, 6 + rng.below(5) as i64);
                (to, vec![way(from, to)])
            } else {
                // Far enough for the room not to run into the last one.
                let all = room.all();
                let beside = match before {
                    (1, 0) => from.0 - all.0,
                    (-1, 0) => all.2 - from.0,
                    (0, 1) => from.1 - all.1,
                    _ => all.3 - from.1,
                };
                let turn = go(from, before, beside + APART + rng.below(4) as i64);
                let to = go(turn, heading, HALF_WAY + 2 + rng.below(4) as i64);
                (to, vec![way(from, go(turn, before, HALF_WAY)), way(turn, to)])
            };
            let room = room.with(entry, to);
            let last = rooms[k - 1].all();
            let meets = |b: Box, others: &[Pose]| others.iter().any(|r| touch(r.all(), b, APART));
            let crosses = |b: Box| passages.iter().any(|&p| touch(p, b, APART));
            if meets(room.all(), &rooms)
                || crosses(room.all())
                || dug.iter().any(|&b| meets(b, &rooms[..k - 1]) || crosses(b))
                || dug.iter().skip(1).any(|&b| touch(b, last, 0))
            {
                return None;
            }
            passages.append(&mut dug);
            rooms.push(room);
        }
        // The boss's room, right behind the last door.
        let k = rooms.len() - 1;
        let (x, y) = rooms[k].point(drawings[k].way_out());
        let more = if large { LARGER } else { (0, 0) };
        let (w, h) = (lair.0 + more.0 * heading.0.abs(), lair.1 + more.1 * heading.1.abs());
        let lair = match heading {
            (1, 0) => (x, y - h / 2, x + w, y + h / 2),
            (-1, 0) => (x - w, y - h / 2, x, y + h / 2),
            (0, 1) => (x - w / 2, y, x + w / 2, y + h),
            _ => (x - w / 2, y - h, x + w / 2, y),
        };
        let free =
            !rooms[..k].iter().any(|r| touch(r.all(), lair, APART)) && !passages.iter().any(|&p| touch(p, lair, APART));
        free.then_some(Self { rooms, passages, lair })
    }

    /// Digs it all, with the enemies of each room, by packs.
    fn dig(mut self, drawings: &[Drawing], packs: &[&[Pack]]) -> PathMap {
        // Moved to start at the border.
        let boxes = || self.rooms.iter().map(Pose::all).chain(self.passages.iter().copied()).chain([self.lair]);
        let low = (boxes().map(|b| b.0).min().unwrap_or(0), boxes().map(|b| b.1).min().unwrap_or(0));
        let high = (boxes().map(|b| b.2).max().unwrap_or(0), boxes().map(|b| b.3).max().unwrap_or(0));
        let border = BORDER as i64;
        let by = (border - low.0, border - low.1);
        self.rooms.iter_mut().for_each(|r| r.corner = add(r.corner, by));
        let moved = |b: Box| (b.0 + by.0, b.1 + by.1, b.2 + by.0, b.3 + by.1);
        let size =
            |low: i64, high: i64, screen: usize| ((high - low + 2 * border) as usize).max(screen.div_ceil(BLOCK));
        let mut rock =
            Rock::new(size(low.0, high.0, crate::map::SCREEN_WIDTH), size(low.1, high.1, crate::map::SCREEN_HEIGHT));
        for &p in &self.passages {
            rock.fill(moved(p), false);
        }
        let lair = moved(self.lair);
        rock.fill(lair, false);

        for (drawing, pose) in drawings.iter().zip(&self.rooms) {
            for (at, letter) in drawing.blocks() {
                if !matches!(letter, '%' | 'n' | 'u' | 'M') {
                    let (x, y) = pose.block(at);
                    rock.fill((x, y, x + 1, y + 1), false);
                }
            }
        }
        // The rock first; what is numbered comes after it.
        let mut made = Made { structures: rock.structures(), ..Made::default() };
        for (k, (drawing, pose)) in drawings.iter().zip(&self.rooms).enumerate() {
            made.furnish(k, drawing, pose, packs[k]);
        }
        made.rooms.push(Room { kind: RoomKind::End, center: middle(cells(lair)), bounds: cells(lair) });

        let map = Map {
            width: rock.width * BLOCK,
            height: rock.height * BLOCK,
            start: made.rooms[0].center,
            structures: made.structures,
            dens: made.dens,
            wells: made.wells,
            vanes: made.vanes,
            moths: made.moths,
            eyes: made.eyes,
        };
        PathMap {
            map,
            buffer: made.buffer,
            rooms: made.rooms,
            passages: made.passages,
            locks: made.locks,
            gifts: made.gifts,
        }
    }
}

/// A passage from one point to another, straight.
fn way(from: Point, to: Point) -> Box {
    let (across_x, across_y) = if from.1 == to.1 { (0, HALF_WAY) } else { (HALF_WAY, 0) };
    (from.0.min(to.0) - across_x, from.1.min(to.1) - across_y, from.0.max(to.0) + across_x, from.1.max(to.1) + across_y)
}

/// The map cells of a box of blocks.
fn cells((x0, y0, x1, y1): Box) -> Rect {
    let c = |v: i64| v as usize * BLOCK;
    (c(x0), c(y0), c(x1), c(y1))
}

fn middle((x0, y0, x1, y1): Rect) -> (f32, f32) {
    ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
}

/// What is in the rooms, as they are dug one after the other.
#[derive(Default)]
struct Made {
    structures: Vec<Structure>,
    rooms: Vec<Room>,
    passages: Vec<Passage>,
    locks: Vec<Lock>,
    dens: Vec<Den>,
    wells: Vec<Well>,
    vanes: Vec<Vane>,
    moths: Vec<Moth>,
    eyes: Vec<Eye>,
    gifts: Vec<Gift>,
    buffer: Option<Buffer>,
}

/// So many locks a room at most: they are numbered in the whole map.
const LOCKS: usize = 10;
/// The lock that shuts nothing: a moth's lamps, enemies one may leave behind. That of a
/// detour is the next one: one may leave without either.
const NOTHING: usize = 8;

impl Made {
    /// Puts all that a room holds, and its way out.
    fn furnish(&mut self, k: usize, drawing: &Drawing, pose: &Pose, packs: &[Pack]) {
        let (w, h) = drawing.size();
        let inside = cells(pose.rect((1, 1, w - 1, h - 1)));
        let lock_of = |lock: usize| LOCKS * k + lock;
        for (letter, make) in [
            ('#', Structure::scenery_shaped as fn((usize, usize), Footprint) -> Structure),
            ('m', Structure::mirror_shaped),
            ('~', Structure::ditch_shaped),
        ] {
            for group in drawing.groups(letter) {
                let all = group.into_iter().map(|at| pose.block(at)).flat_map(|(x, y)| {
                    let (x0, y0, x1, y1) = cells((x, y, x + 1, y + 1));
                    (y0..y1).flat_map(move |y| (x0..x1).map(move |x| (x, y)))
                });
                let (shape, at) = Footprint::from_cells(all).expect("a group has blocks");
                self.structures.push(make(at, shape));
            }
        }
        let first_trigger = self.structures.len();
        let mut set_by: Vec<(usize, usize)> = Vec::new();
        for (n, &(at, color, lock, leaks)) in drawing.triggers.iter().enumerate() {
            let rect = cells(pose.rect(drawing.box_from(at)));
            let make = if leaks { Structure::gauge } else { Structure::trigger };
            self.structures.push(make(rect, color, lock_of(lock)));
            set_by.push((lock, first_trigger + n));
        }
        let middle_of = |at| pose.middle(at);
        for &(at, side, color, lock) in &drawing.vanes {
            let (at, (dx, dy)) = (middle_of(at), outward(pose.side(side)));
            let angle = dy.atan2(dx);
            let fin = self.structures.len();
            self.structures.extend(Vane::parts(at, angle, color, lock_of(lock)));
            self.vanes.push(Vane { at, angle, room: inside, fin, tail: fin + 1 });
            set_by.push((lock, fin + 1));
        }
        for &(at, side, lock) in &drawing.eyes {
            let iris = self.structures.len();
            self.eyes.push(Eye { room: inside, iris, looks: pose.side(side), lock: lock_of(lock) });
            self.structures.push(Eye::iris(cells(pose.rect(drawing.box_from(at)))));
        }
        for group in drawing.groups('s') {
            let lamps = set_by.iter().filter(|s| s.0 == NOTHING).map(|s| s.1).collect();
            self.moths.push(Moth { room: inside, body: self.structures.len(), lamps });
            self.structures.push(Structure::moth(cells(pose.rect(box_around(&group)))));
        }
        let place = |(&(lock, trigger), fire): (&(usize, usize), &Fire)| {
            let (from, at) = (middle_of(fire.from), middle_of(fire.at));
            (lock, TriggerPlace { trigger, room: k, from, at, color: fire.color })
        };
        let places: Vec<(usize, TriggerPlace)> = set_by.iter().zip(&drawing.fires).map(place).collect();

        // Its way out, as thick as two walls: the door fills it.
        let (top, bottom) = drawing.way(w - 1).expect("a room has a way out");
        let gong = drawing.find('G').map(|at| cells(pose.rect(drawing.box_from(at))));
        let gate = gong.unwrap_or_else(|| cells(pose.rect((w - 1, top, w + 1, bottom))));
        for &(at, lock) in &drawing.doors {
            let is_out = at == (w - 1, top);
            let rect = if is_out { gate } else { cells(pose.rect(drawing.box_from(at))) };
            self.structures.push(Structure::door(rect, lock_of(lock)));
            if is_out {
                // Those that uncover the others first.
                let mut asked: Vec<_> = places.iter().filter(|p| p.0 < NOTHING).collect();
                asked.sort_by_key(|p| std::cmp::Reverse(p.0));
                let triggers = asked.into_iter().map(|p| p.1).collect();
                self.locks.push(Lock { passage: k, door: self.structures.len() - 1, triggers });
            }
        }
        if gong.is_some() {
            self.structures.push(Structure::gong(gate));
            self.locks.push(Lock { passage: k, door: self.structures.len() - 1, triggers: Vec::new() });
        }
        self.passages.push(Passage {
            from: k,
            to: k + 1,
            gate,
            narrowest: ((bottom - top) as usize * BLOCK).min(2 * HALF_WAY as usize * BLOCK),
        });

        if let Some(lock) = drawing.den {
            let mouths =
                |letter| drawing.groups(letter).into_iter().map(move |g| mouth(&g, letter == 'u', drawing, pose));
            let burrows = mouths('n').chain(mouths('u')).collect();
            self.dens.push(Den { room: inside, burrows, packs: packs.to_vec(), lock: lock_of(lock) });
        }
        for (letter, kind) in [('h', GiftKind::Hull), ('b', GiftKind::Bomb)] {
            self.gifts.extend(drawing.find(letter).map(|at| Gift { at: middle_of(at), kind }));
        }
        for group in drawing.groups('w') {
            let at = middle(cells(pose.rect(box_around(&group))));
            self.wells.push(Well { at, color: VIOLET });
        }
        if let (Some(nest), Some(medal)) = (drawing.find('N'), drawing.find('M')) {
            self.buffer = Some(Buffer { room: k, nest: middle_of(nest), medal: middle_of(medal) });
        }
        let entry = drawing.way_in().map(|(_, y)| (4, y));
        let center = drawing.find('P').or(entry).expect("a place to stand");
        let kind = if k == 0 { RoomKind::Start } else { RoomKind::Way };
        self.rooms.push(Room { kind, center: middle_of(center), bounds: inside });
    }
}

/// The box around some blocks.
fn box_around(group: &[Point]) -> Box {
    group
        .iter()
        .fold((i64::MAX, i64::MAX, 0, 0), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0 + 1), b.3.max(p.1 + 1)))
}

/// A burrow, its mouth on the wall.
fn mouth(group: &[Point], behind: bool, drawing: &Drawing, pose: &Pose) -> Burrow {
    let (left, top, right, bottom) = box_around(group);
    let ways = [(Side::Left, (-1, 0)), (Side::Right, (1, 0)), (Side::Top, (0, -1)), (Side::Bottom, (0, 1))];
    let out = ways.into_iter().find(|&(_, d)| drawing.at(add(group[0], d)) == '.').expect("a burrow opens").0;
    let edge = match out {
        Side::Left => (left, top, left, bottom),
        Side::Right => (right, top, right, bottom),
        Side::Top => (left, top, right, top),
        Side::Bottom => (left, bottom, right, bottom),
    };
    Burrow { at: middle(cells(pose.rect(edge))), out: pose.side(out), behind }
}

#[cfg(test)]
mod tests;
