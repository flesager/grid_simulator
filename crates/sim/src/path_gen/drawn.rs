// SPDX-License-Identifier: GPL-3.0-or-later
//! Paths made of rooms drawn by hand (`rooms/*.txt`), each in one of eight positions,
//! joined at random by short passages. What a level holds, and in which order, is chosen
//! (`levels`): puzzles and fights in turn, what the boss will ask for, and the buffer
//! room before it. How a room is drawn is told in `drawing`.

mod drawing;
mod fields;
mod levels;
mod made;
mod pose;

#[cfg(test)]
pub(crate) use fields::{DRAWINGS, first_field, ground};
pub(crate) use fields::{field, pit};

use super::{BLOCK, BORDER, FOR_A_DETOUR, LOCKS, NOTHING, PathMap, Point, Rock, Room, RoomKind, WAY_OUT, add};
use crate::arena::Pack;
use crate::map::Map;
use crate::rng::Rng;
use crate::structure::{Rect, middle};
use drawing::Drawing;
use levels::{LAIR, Level, Stop, plan};
use made::Made;
use pose::Pose;

/// Side of the passages, half of it, in blocks.
const HALF_WAY: i64 = 2;
/// Rock left between a room and what is not next to it on the way, in blocks.
const APART: i64 = 2;
/// How much longer than another a large boss's room is, along the way in.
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

/// The path of a level, from a seed: the same for the same seed. Its last room
/// is `large` if the boss wants it.
pub fn generate(seed: u64, level: u32, large: bool) -> PathMap {
    let (stops, drawings, layout) = laid(seed, level, large);
    let packs: Vec<&[Pack]> = stops.iter().map(|s| s.packs).collect();
    let plan = plan(level);
    let mut path = layout.dig(&drawings, &packs, plan.pace);
    assert!(plan.coats || path.map.leaves.is_empty(), "level {level} has leaves, and waves borrow no coats there");
    path.map.is_a_garden = plan.coats;
    path
}

/// The rooms of a level, their drawings, and where they go.
fn laid(seed: u64, level: u32, large: bool) -> (&'static [Stop], Vec<Drawing>, Layout) {
    let Level { stops, lair, shuns, .. } = plan(level);
    let drawings: Vec<Drawing> = stops.iter().map(|s| Drawing::read(s.drawn)).collect();
    let large = large && lair == LAIR;
    let mut rng = Rng::new(seed);
    let layout = std::iter::repeat_with(|| Layout::lay(&mut rng, &drawings, lair, large))
        .flatten()
        .find(|l| !shuns.contains(&l.heading));
    (stops, drawings, layout.expect("it tries until one holds"))
}

/// A box of blocks: left, top, right, bottom, exclusive.
type Box = (i64, i64, i64, i64);

fn touch(a: Box, b: Box, apart: i64) -> bool {
    a.0 - apart < b.2 && b.0 < a.2 + apart && a.1 - apart < b.3 && b.1 < a.3 + apart
}

/// Where the rooms and the passages go.
struct Layout {
    rooms: Vec<Pose>,
    passages: Vec<Box>,
    lair: Box,
    /// The way one goes as one comes in there.
    heading: Point,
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
        free.then_some(Self { rooms, passages, lair, heading })
    }

    /// Digs it all, with the enemies of each room, by packs, and how fast they are.
    fn dig(mut self, drawings: &[Drawing], packs: &[&[Pack]], pace: f32) -> PathMap {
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
            rock.dig(moved(p));
        }
        let lair = moved(self.lair);
        rock.dig(lair);

        for (drawing, pose) in drawings.iter().zip(&self.rooms) {
            for (at, letter) in drawing.blocks() {
                if !matches!(letter, '%' | 'n' | 'u' | 'M') {
                    let (x, y) = pose.block(at);
                    rock.dig((x, y, x + 1, y + 1));
                }
            }
        }
        // The rock first; what is numbered comes after it.
        let mut made = Made::default();
        made.map.structures = rock.structures();
        for (k, (drawing, pose)) in drawings.iter().zip(&self.rooms).enumerate() {
            made.furnish(k, drawing, pose, (packs[k], pace));
        }
        made.rooms.push(Room { kind: RoomKind::End, center: middle(cells(lair)), bounds: cells(lair) });

        let (width, height) = (rock.width * BLOCK, rock.height * BLOCK);
        let map = Map { width, height, start: made.rooms[0].center, ..made.map };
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

#[cfg(test)]
mod doubles;
#[cfg(test)]
mod lures;
#[cfg(test)]
pub(crate) mod plays;
#[cfg(test)]
mod tests;
