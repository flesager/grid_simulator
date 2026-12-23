// SPDX-License-Identifier: GPL-3.0-or-later
//! The Eagle at the End of the Sky: its drawing cut into parts, and what it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece, filled};
use crate::footprint::Side;
use crate::tuning::{EAGLE_ARMS, EAGLE_BODY, EAGLE_TIPS};

/// What the eagle is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Glides round the room, its back to who follows it: so many walls to
    /// go to, until this tick at most.
    Gliding { legs: u32, until: u64 },
    /// Stops and turns to the player, or gives up at tick `until`.
    Facing { until: u64 },
    /// About to beat its wings, at tick `at`: its bones show it.
    Warning { at: u64 },
    /// Beats its wings until this tick: a gust, and feathers in it.
    Beating { until: u64 },
    /// Its feathers gone, on the ground: it can peck from tick `next`.
    Fallen { next: u64 },
    /// A wall holds it on the ground: comes from another side, as the crab
    /// does.
    Rounding { side: Side, until: u64 },
    /// About to peck, at tick `at`: it shows.
    Aiming { at: u64 },
    /// Pecks: rushes forward, `left` cells to go, `gone` behind it.
    Pecking { left: u32, gone: u32 },
    /// Draws back, `left` cells to go.
    Drawing { left: u32 },
}

/// Its parts, by name, those on the left of the drawing first.
pub(crate) const BONE: &str = "bone";
pub(crate) const TIPS: [&str; 2] = ["left tip", "right tip"];
pub(crate) const ARMS: [&str; 2] = ["left arm", "right arm"];

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let halves = [(0, 0, 65, 98), (65, 0, 130, 98)];
    let mut pieces = vec![Piece::new("body", 'r', ALL, Role::Core), Piece::new(BONE, '#', ALL, Role::Armor)];
    pieces.extend([0, 1].map(|k| Piece::new(TIPS[k], 'b', halves[k], Role::Limb)));
    pieces.extend([0, 1].map(|k| Piece::new(ARMS[k], 'g', halves[k], Role::Limb)));
    let shape = include_str!("../../../../art/monsters/boss-aigle-du-ciel/shape.txt");
    let strength = |letter| match letter {
        'b' => EAGLE_TIPS,
        'g' => EAGLE_ARMS,
        _ => EAGLE_BODY,
    };
    Blueprint { reads: filled, ..Blueprint::new(shape, pieces, strength) }
}
