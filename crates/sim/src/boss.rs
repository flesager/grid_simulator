// SPDX-License-Identifier: GPL-3.0-or-later
//! Bosses: large monsters made of several structures that move as one. Their
//! shapes are the drawings of `art/monsters`, cut into parts: limbs and a
//! core that break to their color, and armor that reflects. Some of the
//! armor, the plate, shuts the core in until the limbs are broken; the core
//! broken, the boss is beaten. The arena moves them (`arena::bosses`); this
//! is what they are made of.

use std::collections::{BTreeMap, VecDeque};

use crate::footprint::{Footprint, Side};
use crate::structure::{Rect, Structure};
use crate::tuning::{
    AMMOUT_BELLY, AMMOUT_JAWS, AMMOUT_MANE, BALLS_REST, BOSS_REST, BOSS_STRENGTH, SHOT_LEVELS, VIOLET,
};

/// The bosses there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    /// The crab of Lerna: two blue claws, then its green back.
    Carcinos,
    /// The bull of the bestiaries: it flees, and fires behind it. Two blue
    /// haunches, then its green rump. Its front, here, is its rear.
    Bonnacon,
    /// The Devourer of the Egyptian scales: green jaws and a red mane, to be
    /// hurt evenly, then its blue belly, from behind.
    Ammout,
}

/// What a boss is drawn from.
struct Blueprint {
    /// Its shape as text, front downward (see art/monsters/README.md).
    shape: &'static str,
    /// What its cells are for: the first piece that fits. Other white cells
    /// (`#`) are armor.
    pieces: Vec<Piece>,
    /// A plate that is not drawn, this many cells thick: all around where the
    /// core is open or next to a limb, which may break first.
    plate_around: Option<usize>,
    /// How strong its parts are, next to breakable blocks of their size, by
    /// letter.
    strength: fn(char) -> f32,
}

/// Some of the cells of a drawing.
struct Piece {
    /// Those with this letter...
    letter: char,
    /// ...in this part of the drawing (left, top, right, bottom, exclusive).
    within: Rect,
    role: Role,
}

/// All of a drawing.
const ALL: Rect = (0, 0, usize::MAX, usize::MAX);

impl BossKind {
    fn blueprint(self) -> Blueprint {
        let piece = |letter, within, role| Piece { letter, within, role };
        let (shape, pieces, plate_around, strength): (_, Vec<Piece>, _, fn(char) -> f32) = match self {
            BossKind::Carcinos => (
                include_str!("../../../art/monsters/boss-carcinos/shape.txt"),
                vec![
                    piece('b', ALL, Role::Limb),
                    piece('g', ALL, Role::Core),
                    // The front edge of the shell between the arms, and the
                    // eyes.
                    piece('#', (42, 36, 84, 72), Role::Plate),
                ],
                None,
                |_| BOSS_STRENGTH,
            ),
            BossKind::Bonnacon => (
                include_str!("../../../art/monsters/boss-bonnacon/shape.txt"),
                vec![piece('b', ALL, Role::Limb), piece('g', ALL, Role::Core)],
                Some(3),
                |_| BOSS_STRENGTH,
            ),
            BossKind::Ammout => (
                include_str!("../../../art/monsters/boss-ammout/shape.txt"),
                vec![
                    piece('g', ALL, Role::Limb),
                    piece('r', ALL, Role::Limb),
                    piece('b', ALL, Role::Core),
                    // The ribs, drawn on the belly.
                    piece('#', (26, 7, 54, 27), Role::Core),
                    // The back of the rump.
                    piece('#', (22, 0, 58, 12), Role::Plate),
                    // The eyes and the teeth go with the jaws, the front legs
                    // with the mane.
                    piece('#', (26, 44, 54, 113), Role::Trim('g')),
                    piece('#', (0, 44, 80, 113), Role::Trim('r')),
                ],
                None,
                |letter| match letter {
                    'g' => AMMOUT_JAWS,
                    'r' => AMMOUT_MANE,
                    _ => AMMOUT_BELLY,
                },
            ),
        };
        Blueprint { shape, pieces, plate_around, strength }
    }

    /// Its name, as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Carcinos => "CARCINOS",
            BossKind::Bonnacon => "THE BONNACON",
            BossKind::Ammout => "AMMOUT",
        }
    }

    /// What it does as the fight begins, at `tick`.
    pub(crate) fn first_act(self, tick: u64) -> Act {
        let next = tick + BOSS_REST;
        match self {
            BossKind::Carcinos => Act::Carcinos(carcinos::Act::Following { next }),
            BossKind::Bonnacon => Act::Bonnacon(bonnacon::Act::Fleeing { next: tick + BALLS_REST }),
            BossKind::Ammout => Act::Ammout(ammout::Act::Stalking { next }),
        }
    }

    /// Its size facing this way (width, height), in cells.
    pub fn size(self, facing: Side) -> (usize, usize) {
        let rows = self.rows();
        let (w, h) = (rows[0].len(), rows.len());
        if matches!(facing, Side::Top | Side::Bottom) { (w, h) } else { (h, w) }
    }

    /// The rows of its drawing, its plate added (`PLATE`) if it is not drawn;
    /// a margin around for it then.
    fn rows(self) -> Vec<String> {
        let blueprint = self.blueprint();
        let drawn = rows(blueprint.shape);
        let Some(thick) = blueprint.plate_around else { return drawn.into_iter().map(str::to_owned).collect() };
        let width = drawn[0].len();
        let is = |c: char, role: Role| blueprint.pieces.iter().any(|p| p.letter == c && p.role == role);
        let near_core = |x: usize, y: usize| {
            let near = |v: usize| v.saturating_sub(thick)..=v + thick;
            let cell = |x: usize, y: usize| drawn.get(y).and_then(|r| r.as_bytes().get(x)).map(|&c| c as char);
            near(y).any(|y| near(x).any(|x| cell(x, y).is_some_and(|c| is(c, Role::Core))))
        };
        // Below the drawing too: the plate may go past it.
        (0..drawn.len() + thick)
            .map(|y| {
                let cell = |x: usize| drawn.get(y).map_or('.', |r| r.as_bytes()[x] as char);
                let open = |c: char| c == '.' || is(c, Role::Limb);
                (0..width).map(|x| if open(cell(x)) && near_core(x, y) { PLATE } else { cell(x) }).collect()
            })
            .collect()
    }

    /// Its parts, its box starting at `at`, facing that way: in the same
    /// order whatever the way.
    pub fn parts(self, at: (usize, usize), facing: Side) -> Vec<(Role, Structure)> {
        let blueprint = self.blueprint();
        let rows = self.rows();
        let (w, h) = (rows[0].len(), rows.len());
        let turned = |(x, y): (usize, usize)| match facing {
            Side::Bottom => (x, y),
            // Turned, never mirrored: its left claw stays its left one.
            Side::Top => (w - 1 - x, h - 1 - y),
            Side::Right => (y, w - 1 - x),
            Side::Left => (h - 1 - y, x),
        };
        // What a cell is for, and its color's letter if that breaks it.
        let role = |c: char, (x, y): (usize, usize)| {
            let fits = |p: &&Piece| {
                let (left, top, right, bottom) = p.within;
                p.letter == c && (left..right).contains(&x) && (top..bottom).contains(&y)
            };
            let role = match c {
                PLATE => Role::Plate,
                _ => blueprint.pieces.iter().find(fits).map_or(Role::Armor, |p| p.role),
            };
            // All of the core is of one color, armor drawn on it included.
            let core = || blueprint.pieces.iter().find(|p| p.role == Role::Core).expect("a boss has a core").letter;
            (role, if role == Role::Core { core() } else { c })
        };
        // Each cell's role; a dark detail (`o`) belongs to the part around
        // it: it is only drawn.
        let mut roles: BTreeMap<(usize, usize), (Role, char)> = BTreeMap::new();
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
        // A part: touching cells of the same role and color; or apart, when
        // what lies between them is drawn on it (the core), or when there is
        // one limb of each color.
        let limbs = blueprint.pieces.iter().filter(|p| p.role == Role::Limb).count();
        let whole =
            |role: Role| role == Role::Core || (role == Role::Limb && limbs > 1) || matches!(role, Role::Trim(_));
        let mut parts = Vec::new();
        while let Some((&first, &(role, letter))) = roles.iter().next() {
            let mut cells = Vec::new();
            let same = |c: &(Role, char)| *c == (role, letter);
            let mut todo = if whole(role) {
                roles.iter().filter(|(_, c)| same(c)).map(|(&cell, _)| cell).collect()
            } else {
                vec![first]
            };
            while let Some(cell) = todo.pop() {
                if roles.get(&cell).is_some_and(same) {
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
                Role::Limb | Role::Core => breakable(corner, shape, letter, (blueprint.strength)(letter)),
                Role::Armor | Role::Plate | Role::Trim(_) => Structure::scenery_shaped(corner, shape),
            };
            parts.push((role, structure.of_a_boss(marks)));
        }
        parts
    }
}

/// The wavelength a color's letter stands for, in the drawings.
pub(crate) fn color_of(letter: char) -> Option<f32> {
    match letter {
        'b' => Some(SHOT_LEVELS[0]),
        'g' => Some(SHOT_LEVELS[1]),
        'r' => Some(SHOT_LEVELS[2]),
        'v' => Some(VIOLET),
        _ => None,
    }
}

/// A breakable part of the color this letter stands for, so many times as
/// strong as a block of its size.
fn breakable(at: (usize, usize), shape: Footprint, letter: char, strength: f32) -> Structure {
    let color = color_of(letter).expect("a color's letter");
    let part = Structure::breakable_shaped(at, shape, color);
    let strength = part.strength().expect("it is breakable") * strength;
    part.with_strength(strength)
}

/// A cell of a plate that is not drawn.
const PLATE: char = '=';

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
    /// Armor that goes with the limb of this color, by letter.
    Trim(char),
}

/// Whether a boss fights, and what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    /// Nobody in its room: it waits.
    Asleep,
    Fighting(Act),
    /// Its core is broken.
    Beaten,
}

/// What a boss that fights is doing: each has its own ways.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Carcinos(carcinos::Act),
    Bonnacon(bonnacon::Act),
    Ammout(ammout::Act),
}

pub mod carcinos {
    use crate::footprint::Side;

    /// What the crab is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Goes sideways, facing the player, until `next`, the tick it can
        /// strike again from.
        Following { next: u64 },
        /// The walls keep it from lining up with the player, in a corner in
        /// front of it: turns to this side to get at them, until tick
        /// `until`.
        Turning { side: Side, until: u64 },
        /// About to strike with this part (its number among the
        /// structures), at tick `at`: it shows.
        Warning { at: u64, part: usize },
        /// Strikes: rushes forward, `left` cells to go, `gone` behind it.
        Striking { left: u32, gone: u32 },
        /// Goes back where it struck from, `left` cells to go.
        Retreating { left: u32 },
    }
}

pub mod bonnacon {
    /// What the bull that runs away is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Keeps away from the player, its rump to them, until tick `next`:
        /// then it fires.
        Fleeing { next: u64 },
        /// About to fire, at tick `at`: it shows.
        Warning { at: u64 },
    }
}

pub mod ammout {
    use crate::footprint::Side;

    /// What the Devourer is doing.
    #[derive(Clone, Copy, Debug, PartialEq)]
    pub enum Act {
        /// Walks to the player until `next`, the tick she can charge again
        /// from.
        Stalking { next: u64 },
        /// Comes from another side, as the crab does.
        Turning { side: Side, until: u64 },
        /// About to charge, at tick `at`: it shows.
        Warning { at: u64 },
        /// Charges straight on, `left` cells at most.
        Charging { left: u32 },
        /// Stunned by a wall, until this tick.
        Stunned { until: u64 },
        /// Steps back from it, `left` cells to go.
        Backing { left: u32 },
    }
}

/// What of a boss shows that it is about to act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// This part (its number among the structures).
    Part(usize),
    /// Its plate, or its core once the plate has fallen.
    Outermost,
    /// Its limbs, or its armor once they are broken.
    Limbs,
}

/// A boss on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub(crate) kind: BossKind,
    pub(crate) facing: Side,
    /// Its parts: their roles, and their numbers among the structures.
    pub(crate) parts: Vec<(Role, usize)>,
    pub(crate) mood: Mood,
    /// Where the box of its whole drawing starts, broken parts included.
    pub(crate) corner: (usize, usize),
    /// Fraction of a cell it moved since its last step.
    pub(crate) travel: f32,
    /// Ticks the player has not been in front of it, in a row.
    pub(crate) flanked: u32,
    /// The tick it can turn again from.
    pub(crate) turns_from: u64,
    /// Since when one limb of Ammout is broken and not the other.
    pub(crate) alone_since: Option<u64>,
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

    /// The part that shows it is about to strike or fire, if it is.
    pub fn warning_part(&self) -> Option<Warning> {
        match self.mood {
            Mood::Fighting(Act::Carcinos(carcinos::Act::Warning { part, .. })) => Some(Warning::Part(part)),
            Mood::Fighting(Act::Bonnacon(bonnacon::Act::Warning { .. })) => Some(Warning::Outermost),
            Mood::Fighting(Act::Ammout(ammout::Act::Warning { .. })) => Some(Warning::Limbs),
            _ => None,
        }
    }

    /// Whether it is rushing at the player.
    pub(crate) fn is_striking(&self) -> bool {
        use {ammout::Act::Charging, carcinos::Act::Striking};
        matches!(self.mood, Mood::Fighting(Act::Carcinos(Striking { .. }) | Act::Ammout(Charging { .. })))
    }

    /// Whether it cannot do anything for a while.
    pub fn is_stunned(&self) -> bool {
        matches!(self.mood, Mood::Fighting(Act::Ammout(ammout::Act::Stunned { .. })))
    }

    pub fn is_beaten(&self) -> bool {
        self.mood == Mood::Beaten
    }

    /// Whether the fight is on.
    pub fn is_awake(&self) -> bool {
        !matches!(self.mood, Mood::Asleep | Mood::Beaten)
    }

    /// All its parts, by number among the structures.
    pub fn every_part(&self) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().map(|p| p.1)
    }

    /// Its parts of this role, by number among the structures.
    pub fn parts(&self, role: Role) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.0 == role).map(|p| p.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [BossKind; 3] = [BossKind::Carcinos, BossKind::Bonnacon, BossKind::Ammout];

    #[test]
    fn a_boss_is_cut_into_two_limbs_a_core_a_plate_and_its_armor() {
        let sides = [Side::Bottom, Side::Top, Side::Left, Side::Right];
        for (kind, facing) in KINDS.into_iter().flat_map(|k| sides.map(|s| (k, s))) {
            let parts = kind.parts((10, 20), facing);
            let count = |role| parts.iter().filter(|p| p.0 == role).count();
            assert_eq!((count(Role::Limb), count(Role::Core), count(Role::Plate)), (2, 1, 1), "{kind:?}, {facing:?}");
            // As many cells as the drawing, all in its box, none twice.
            let mut cells: Vec<_> = parts.iter().flat_map(|p| p.1.cells()).collect();
            let drawn = kind.rows().concat().chars().filter(|&c| c != '.').count();
            assert_eq!(cells.len(), drawn);
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), drawn, "cells in two parts");
            let (w, h) = kind.size(facing);
            assert!(cells.iter().all(|&(x, y)| (10..10 + w).contains(&x) && (20..20 + h).contains(&y)));
        }
    }

    #[test]
    fn the_core_is_shut_in_until_the_plate_falls() {
        // From the outside, no way to a cell next to the core, armor and
        // plate standing, even with its limbs broken; there is one without
        // the plate.
        for (kind, (plate, open)) in KINDS.into_iter().flat_map(|k| [(true, false), (false, true)].map(|p| (k, p))) {
            let parts = kind.parts((1, 1), Side::Bottom);
            let (w, h) = kind.size(Side::Bottom);
            let (w, h) = (w + 2, h + 2);
            let mut wall = vec![false; w * h];
            let gone = |role| matches!(role, Role::Limb | Role::Trim(_)) || (role == Role::Plate && !plate);
            let standing = parts.iter().filter(|p| !gone(p.0));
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
            assert_eq!(reached, open, "{kind:?}, with the plate: {plate}");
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
