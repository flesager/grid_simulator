// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bonnacon, the bull that runs away: its drawing cut into parts, and what
//! it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece};
use crate::tuning::BOSS_STRENGTH;

/// What the bull that runs away is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Keeps away from the player, its rump to them, until tick `next`:
    /// then it fires.
    Fleeing { next: u64 },
    /// About to fire, at tick `at`: it shows.
    Warning { at: u64 },
}

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let pieces = vec![Piece::new("haunch", 'b', ALL, Role::Limb).apart(), Piece::new("rump", 'g', ALL, Role::Core)];
    let shape = include_str!("../../../../art/monsters/boss-bonnacon/shape.txt");
    Blueprint { plate_around: Some(3), ..Blueprint::new(shape, pieces, |_| BOSS_STRENGTH) }
}
