// SPDX-License-Identifier: GPL-3.0-or-later
//! Ammout, the Devourer of the scales: her drawing cut into parts, and what she
//! does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::tuning::{AMMOUT_BELLY, AMMOUT_JAWS, AMMOUT_MANE};

/// Her limbs, by name.
pub(crate) const JAWS: &str = "jaws";
pub(crate) const MANE: &str = "mane";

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

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let pieces = vec![
        Piece::new(JAWS, 'g', ALL, Role::Limb),
        Piece::new(MANE, 'r', ALL, Role::Limb),
        Piece::new("belly", 'b', ALL, Role::Core),
        // The ribs, drawn on the belly.
        Piece::new("belly", '#', (26, 7, 54, 27), Role::Core),
        // The back of the rump.
        Piece::new("plate", '#', (22, 0, 58, 12), Role::Plate),
        // The eyes and the teeth go with the jaws, the front legs with the mane.
        Piece::new("teeth", '#', (26, 44, 54, 113), Role::Armor).hanging_on(JAWS),
        Piece::new("front legs", '#', (0, 44, 80, 113), Role::Armor).hanging_on(MANE),
    ];
    let shape = include_str!("../../../../art/monsters/boss-ammout/shape.txt");
    Blueprint::new(shape, pieces, |letter| match letter {
        'g' => AMMOUT_JAWS,
        'r' => AMMOUT_MANE,
        _ => AMMOUT_BELLY,
    })
}
