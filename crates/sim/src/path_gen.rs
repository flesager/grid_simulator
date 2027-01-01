// SPDX-License-Identifier: GPL-3.0-or-later
//! The maps of the adventure: a path of rooms dug in solid rock, from the start to the
//! boss's room, that doors close. What each level holds, and how it is put together, is in
//! `drawn`.

use crate::footprint::Footprint;
use crate::map::{Map, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::structure::{Rect, Structure};

mod drawn;

pub use drawn::{Buffer, Gift, GiftKind, generate};
#[cfg(test)]
pub(crate) use drawn::{DRAWINGS, first_field, ground, plays};
pub(crate) use drawn::{field, pit};

/// Cells per block: the path is dug block by block.
pub(crate) const BLOCK: usize = 6;
/// Rock around the whole map, in blocks.
const BORDER: usize = 5;

/// So many locks a room at most: they are numbered in the whole map.
pub(crate) const LOCKS: usize = 10;
/// The lock of the way out; that of what only serves a detour: a lamp, a door before it.
pub(crate) const WAY_OUT: usize = 1;
pub(crate) const FOR_A_DETOUR: usize = 7;
/// The lock that shuts nothing: a moth's lamps, enemies one may leave behind. That of a
/// detour is the next one: one may leave without either.
pub(crate) const NOTHING: usize = 8;

/// What a room of the path is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoomKind {
    /// Where the player appears.
    Start,
    /// On the way.
    Way,
    /// The last one: the boss's.
    End,
}

/// An open room of the path.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub kind: RoomKind,
    /// Where one comes back, near its way in (map cells); for the boss's, its middle.
    pub center: (f32, f32),
    /// The box it was dug in (map cells: left, top, right, bottom).
    pub bounds: Rect,
}

/// The way from a room to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Passage {
    /// The rooms it joins (their numbers in `PathMap::rooms`), in the order
    /// of the way.
    pub from: usize,
    pub to: usize,
    /// Where it leaves `from`: filling this rectangle (map cells) closes
    /// it. A door goes there.
    pub gate: Rect,
}

/// A map of the adventure mode.
#[derive(Clone, Debug, PartialEq)]
pub struct PathMap {
    pub map: Map,
    /// The rooms in the order of the way, from `Start` to `End`.
    pub rooms: Vec<Room>,
    /// The passages between them, in the same order.
    pub passages: Vec<Passage>,
    /// The doors and what opens them, in the order of the way.
    pub locks: Vec<Lock>,
    /// What waits to be taken.
    pub gifts: Vec<Gift>,
    /// The room before the boss's where one is whole again, if there is one.
    pub buffer: Option<Buffer>,
}

/// A position or a move on the grid of blocks.
type Point = (i64, i64);

const DIRECTIONS: [Point; 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn add(a: Point, b: Point) -> Point {
    (a.0 + b.0, a.1 + b.1)
}

/// A door of the path and what opens it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lock {
    /// The passage it closes (its number in `PathMap::passages`).
    pub passage: usize,
    /// The door (its number in `Map::structures`).
    pub door: usize,
    /// Its triggers, after those of a door that hides them.
    pub triggers: Vec<TriggerPlace>,
}

/// A trigger, and one way to set it off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TriggerPlace {
    /// The trigger (its number in `Map::structures`).
    pub trigger: usize,
    /// A place to fire from (map cells) that the player can reach...
    pub from: (f32, f32),
    /// ...where to fire (map cells): at the trigger, or at the exchanger
    /// that answers toward it...
    pub at: (f32, f32),
    /// ...and the color to fire.
    pub color: f32,
}

/// The rock the path is dug in, in blocks.
struct Rock {
    width: usize,
    height: usize,
    solid: Vec<bool>,
}

impl Rock {
    fn new(width: usize, height: usize) -> Self {
        Self { width, height, solid: vec![true; width * height] }
    }

    /// Whether a block is rock; everything off the map is.
    fn is_solid(&self, (x, y): Point) -> bool {
        x < 0
            || y < 0
            || x >= self.width as i64
            || y >= self.height as i64
            || self.solid[y as usize * self.width + x as usize]
    }

    /// Digs a rectangle of blocks (left, top, right, bottom, exclusive).
    fn dig(&mut self, (x0, y0, x1, y1): (i64, i64, i64, i64)) {
        for y in y0..y1 {
            let row = y as usize * self.width;
            self.solid[row + x0 as usize..row + x1 as usize].fill(false);
        }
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
        // What nobody remembers is open ground: a trunk that goes, a log one calls.
        let is_forgotten = |i: usize| map.forgotten.iter().any(|f| f.body == i);
        for (_, s) in map.structures.iter().enumerate().filter(|(i, s)| !s.is_broken() && !is_forgotten(*i)) {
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
    #[test]
    fn the_same_seed_and_level_give_the_same_path() {
        assert_eq!(generate(3, 2, false), generate(3, 2, false));
        assert_ne!(generate(3, 2, false), generate(4, 2, false));
        assert_ne!(generate(3, 2, false), generate(3, 3, false));
    }

    #[test]
    fn the_rock_shows_no_seam_between_its_pieces() {
        let path = generate(1, 3, false);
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
}
