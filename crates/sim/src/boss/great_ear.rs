// SPDX-License-Identifier: GPL-3.0-or-later
//! The Great Ear, the listening station nobody switched off: its drawing cut
//! into parts, and what it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::{EAR_BLUE, EAR_COCHLEA, EAR_GREEN, EAR_RED};

/// What the station is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Listens. It heard something from this side last, and turns there from
    /// tick `turns`; it answers again from tick `answers`; it has heard nothing
    /// since tick `quiet`, and has answered so many times.
    Listening { side: Option<Side>, turns: u64, answers: u64, quiet: u64, answered: u32 },
}

/// Its sensors, by name: each hears its own color, blue, green, red. A third
/// of the station falls with each.
pub(crate) const SENSORS: [&str; 3] = ["blue sensor", "green sensor", "red sensor"];
/// Its heart, which only feels violet.
pub(crate) const COCHLEA: &str = "cochlea";

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    // Behind on the left, behind on the right, in front.
    const THIRDS: [Rect; 3] = [(0, 0, 57, 58), (57, 0, 114, 58), (0, 58, 114, 102)];
    let mut pieces = vec![Piece::new(COCHLEA, 'v', ALL, Role::Core)];
    for (k, letter) in ['b', 'g', 'r'].into_iter().enumerate() {
        pieces.extend([
            Piece::new(SENSORS[k], letter, ALL, Role::Limb),
            Piece::new(DISHES[k], 'm', THIRDS[k], Role::Armor).hanging_on(SENSORS[k]),
            Piece::new(FRAMES[k], '#', THIRDS[k], Role::Armor).hanging_on(SENSORS[k]),
        ]);
    }
    let shape = include_str!("../../../../art/monsters/boss-grande-oreille/shape.txt");
    Blueprint::new(shape, pieces, |letter| match letter {
        'b' => EAR_BLUE,
        'g' => EAR_GREEN,
        'r' => EAR_RED,
        _ => EAR_COCHLEA,
    })
}

const DISHES: [&str; 3] = ["blue dish", "green dish", "red dish"];
const FRAMES: [&str; 3] = ["blue frame", "green frame", "red frame"];
