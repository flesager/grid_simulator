// SPDX-License-Identifier: GPL-3.0-or-later
//! Carcinos, the crab of Lerna: its drawing cut into parts, and what it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::tuning::BOSS_STRENGTH;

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

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let pieces = vec![
        Piece::new("claw", 'b', ALL, Role::Limb).apart(),
        Piece::new("back", 'g', ALL, Role::Core),
        // The front edge of the shell between the arms, and the eyes.
        Piece::new("plate", '#', (42, 36, 84, 72), Role::Plate),
    ];
    Blueprint::new(include_str!("../../../../art/monsters/boss-carcinos/shape.txt"), pieces, |_| BOSS_STRENGTH)
}
