// SPDX-License-Identifier: GPL-3.0-or-later
//! Bosses: large monsters made of several structures that move as one. Their
//! shapes are the drawings of `art/monsters`, cut into parts: limbs and a
//! core that break to their color, and armor that reflects. Some of the
//! armor, the plate, shuts the core in until the limbs are broken; the core
//! broken, the boss is beaten. The arena moves them (`arena::bosses`); this
//! is what they are made of.

use std::collections::{BTreeMap, VecDeque};

use crate::footprint::{Footprint, Side};
use crate::structure::Structure;
use crate::tuning::{BOSS_STRENGTH, SHOT_LEVELS};

/// The bosses there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    /// The crab of Lerna: two blue claws, then its green back.
    Carcinos,
}

/// What a boss is drawn from.
struct Blueprint {
    /// Its shape as text, front downward (see art/monsters/README.md).
    shape: &'static str,
    /// The color, by letter, of its limbs and of its core.
    limbs: char,
    core: char,
    /// The part of the drawing (left, top, right, bottom, exclusive) whose
    /// armor is the plate.
    plate: (usize, usize, usize, usize),
}

impl BossKind {
    fn blueprint(self) -> Blueprint {
        match self {
            BossKind::Carcinos => Blueprint {
                shape: include_str!("../../../art/monsters/boss-carcinos/shape.txt"),
                limbs: 'b',
                core: 'g',
                // The front edge of the shell between the arms, and the eyes.
                plate: (42, 36, 84, 72),
            },
        }
    }

    /// Its name, as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Carcinos => "CARCINOS",
        }
    }

    /// Its size facing this way (width, height), in cells.
    pub fn size(self, facing: Side) -> (usize, usize) {
        let rows = rows(self.blueprint().shape);
        let (w, h) = (rows[0].len(), rows.len());
        if matches!(facing, Side::Top | Side::Bottom) { (w, h) } else { (h, w) }
    }

    /// Its parts, its box starting at `at`, facing that way: in the same
    /// order whatever the way.
    pub fn parts(self, at: (usize, usize), facing: Side) -> Vec<(Role, Structure)> {
        let blueprint = self.blueprint();
        let rows = rows(blueprint.shape);
        let (w, h) = (rows[0].len(), rows.len());
        let turned = |(x, y): (usize, usize)| match facing {
            Side::Bottom => (x, y),
            // Turned, never mirrored: its left claw stays its left one.
            Side::Top => (w - 1 - x, h - 1 - y),
            Side::Right => (y, w - 1 - x),
            Side::Left => (h - 1 - y, x),
        };
        let role = |c: char, (x, y): (usize, usize)| {
            let (left, top, right, bottom) = blueprint.plate;
            match c {
                c if c == blueprint.limbs => Role::Limb,
                c if c == blueprint.core => Role::Core,
                _ if (left..right).contains(&x) && (top..bottom).contains(&y) => Role::Plate,
                _ => Role::Armor,
            }
        };
        // Each cell's role; a dark detail (`o`) belongs to the part around
        // it: it is only drawn.
        let mut roles: BTreeMap<(usize, usize), Role> = BTreeMap::new();
        let mut details = Vec::new();
        let mut near = VecDeque::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                match c {
                    '.' => {}
                    'o' => details.push((x, y)),
                    c => {
                        roles.insert((x, y), role(c, (x, y)));
                        near.push_back((x, y));
                    }
                }
            }
        }
        let around = |(x, y): (usize, usize)| {
            [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]
                .into_iter()
                .filter(move |&(x, y)| x < w && y < h)
        };
        let is_detail = |c: &(usize, usize)| rows[c.1].as_bytes()[c.0] == b'o';
        while let Some(cell) = near.pop_front() {
            for next in around(cell).filter(is_detail) {
                if !roles.contains_key(&next) {
                    roles.insert(next, roles[&cell]);
                    near.push_back(next);
                }
            }
        }
        // A part: touching cells of the same role.
        let mut parts = Vec::new();
        while let Some((&first, &role)) = roles.iter().next() {
            let mut cells = Vec::new();
            let mut todo = vec![first];
            while let Some(cell) = todo.pop() {
                if roles.get(&cell) == Some(&role) {
                    roles.remove(&cell);
                    cells.push(cell);
                    todo.extend(around(cell));
                }
            }
            let place = |&c: &(usize, usize)| {
                let (x, y) = turned(c);
                (x + at.0, y + at.1)
            };
            let (shape, corner) = Footprint::from_cells(cells.iter().map(place)).expect("a part has cells");
            let marks = Footprint::from_cells(details.iter().filter(|d| cells.contains(d)).map(place));
            let structure = match role {
                Role::Limb => breakable(corner, shape, blueprint.limbs),
                Role::Core => breakable(corner, shape, blueprint.core),
                Role::Armor | Role::Plate => Structure::scenery_shaped(corner, shape),
            };
            parts.push((role, structure.of_a_boss(marks)));
        }
        parts
    }
}

/// A breakable part of the color this letter stands for.
fn breakable(at: (usize, usize), shape: Footprint, color: char) -> Structure {
    let level = "bgr".find(color).expect("a color's letter");
    let part = Structure::breakable_shaped(at, shape, SHOT_LEVELS[level]);
    let strength = part.strength().expect("it is breakable") * BOSS_STRENGTH;
    part.with_strength(strength)
}

/// The rows of a drawing: its lines but for the comments (`;`).
fn rows(shape: &str) -> Vec<&str> {
    shape.lines().filter(|l| !l.is_empty() && !l.starts_with(';')).collect()
}

/// What a part of a boss is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Reflects, never breaks.
    Armor,
    /// Armor that shuts the core in, and falls once the limbs are broken.
    Plate,
    /// Breaks to its color.
    Limb,
    /// Breaks to its color; then the boss is beaten.
    Core,
}

impl Role {
    pub const ALL: [Role; 4] = [Role::Armor, Role::Plate, Role::Limb, Role::Core];
}

/// What a boss is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Nobody in its room: it waits.
    Asleep,
    /// Goes sideways, facing the player, until `next`, the tick it can
    /// strike again from.
    Following { next: u64 },
    /// The walls keep it from lining up with the player, in a corner in front
    /// of it: turns to this side to get at them, until tick `until`.
    Turning { side: Side, until: u64 },
    /// About to strike with this part (its number among the structures), at
    /// tick `at`: it shows.
    Warning { at: u64, part: usize },
    /// Strikes: rushes forward, `left` cells to go, `gone` behind it.
    Striking { left: u32, gone: u32 },
    /// Goes back where it struck from, `left` cells to go.
    Retreating { left: u32 },
    /// Its core is broken.
    Beaten,
}

/// A boss on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub(crate) kind: BossKind,
    pub(crate) facing: Side,
    /// Its parts: their roles, and their numbers among the structures.
    pub(crate) parts: Vec<(Role, usize)>,
    pub(crate) mood: Mood,
    /// Fraction of a cell it moved since its last step.
    pub(crate) travel: f32,
    /// Ticks the player has not been in front of it, in a row.
    pub(crate) flanked: u32,
}

impl Boss {
    pub fn kind(&self) -> BossKind {
        self.kind
    }

    /// The side its front is on.
    pub fn facing(&self) -> Side {
        self.facing
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    pub fn is_beaten(&self) -> bool {
        self.mood == Mood::Beaten
    }

    /// Whether the fight is on.
    pub fn is_awake(&self) -> bool {
        !matches!(self.mood, Mood::Asleep | Mood::Beaten)
    }

    /// Its parts of this role, by number among the structures.
    pub fn parts(&self, role: Role) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.0 == role).map(|p| p.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carcinos_is_cut_into_two_claws_a_back_a_plate_and_its_shell() {
        for facing in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
            let parts = BossKind::Carcinos.parts((10, 20), facing);
            let count = |role| parts.iter().filter(|p| p.0 == role).count();
            assert_eq!((count(Role::Limb), count(Role::Core), count(Role::Plate)), (2, 1, 1), "{facing:?}");
            // As many cells as the drawing, all in its box, none twice.
            let mut cells: Vec<_> = parts.iter().flat_map(|p| p.1.cells()).collect();
            let drawn = rows(BossKind::Carcinos.blueprint().shape).join("").chars().filter(|&c| c != '.').count();
            assert_eq!(cells.len(), drawn);
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), drawn, "cells in two parts");
            let (w, h) = BossKind::Carcinos.size(facing);
            assert!(cells.iter().all(|&(x, y)| (10..10 + w).contains(&x) && (20..20 + h).contains(&y)));
        }
    }

    #[test]
    fn the_back_is_shut_in_until_the_plate_falls() {
        // From the outside, no way to a cell next to the core, armor and
        // plate standing; there is one without the plate.
        for (plate, open) in [(true, false), (false, true)] {
            let parts = BossKind::Carcinos.parts((1, 1), Side::Bottom);
            let (w, h) = BossKind::Carcinos.size(Side::Bottom);
            let (w, h) = (w + 2, h + 2);
            let mut wall = vec![false; w * h];
            let standing = parts.iter().filter(|p| plate || p.0 != Role::Plate);
            standing.flat_map(|p| p.1.cells()).for_each(|(x, y)| wall[y * w + x] = true);
            let core: Vec<_> = parts.iter().find(|p| p.0 == Role::Core).unwrap().1.cells().collect();
            let mut seen = vec![false; w * h];
            let mut todo = vec![(0usize, 0usize)];
            let mut reached = false;
            while let Some((x, y)) = todo.pop() {
                if seen[y * w + x] {
                    continue;
                }
                seen[y * w + x] = true;
                for (nx, ny) in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
                    if nx < w && ny < h {
                        reached |= core.contains(&(nx, ny));
                        if !wall[ny * w + nx] {
                            todo.push((nx, ny));
                        }
                    }
                }
            }
            assert_eq!(reached, open, "with the plate: {plate}");
        }
    }

    #[test]
    fn a_boss_turns_without_changing_hands() {
        // Seen from behind it, the claw listed first is always on the same
        // side.
        let hand = |facing| {
            let parts = BossKind::Carcinos.parts((200, 200), facing);
            let claws: Vec<_> = parts.iter().filter(|p| p.0 == Role::Limb).map(|p| p.1.center()).collect();
            let (dx, dy) = (claws[0].0 - claws[1].0, claws[0].1 - claws[1].1);
            let (out_x, out_y) = crate::structure::outward(facing);
            (dx * out_y - dy * out_x).signum()
        };
        let hands = [Side::Bottom, Side::Top, Side::Left, Side::Right].map(hand);
        assert!(hands.iter().all(|&h| h == hands[0]), "{hands:?}");
    }
}
