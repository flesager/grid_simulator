// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ghost Net: its drawing cut into parts, how its wings shut, and what it
//! does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece, filled};
use crate::footprint::Side;
use crate::tuning::{NET_BAG, NET_FLOATS, NET_WINGS};

/// What the net is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// Drifts to the player, mouth first. It can spit from tick `fires`,
    /// and shut its mouth from tick `shuts`.
    Drifting { fires: u64, shuts: u64 },
    /// About to spit, at tick `at`: its bag shows it.
    Warning { at: u64, shuts: u64 },
    /// Comes from another side, as the crab does.
    Turning { side: Side, until: u64 },
    /// The player is in its mouth, which shuts from tick `at`: its wings
    /// show it.
    Luring { at: u64 },
    /// Its wings shut on the player.
    Shutting,
    /// The player got out in time: it stays shut, and still, until this tick,
    /// then spits.
    Missed { until: u64 },
    /// It lost a wing: it whirls, turning to `to`, then spits all around at
    /// tick `at`; it `shows` when about to.
    Whirling { at: u64, to: Side, shows: bool },
}

/// One half of the net: the names of its parts. Its floats and its ropes
/// fall with its wing.
pub(crate) struct Half {
    pub(crate) wing: &'static str,
    pub(crate) floats: &'static str,
    pub(crate) ropes: &'static str,
}

pub(crate) const SIDES: [Half; 2] = [
    Half { wing: "left wing", floats: "left floats", ropes: "left ropes" },
    Half { wing: "right wing", floats: "right floats", ropes: "right ropes" },
];

/// The size of its drawing.
pub(crate) const SIZE: (usize, usize) = (126, 108);

/// The steps from a mouth open to one shut: cells the tips of the wings go;
/// and to one half shut, which lets little through.
pub(crate) const SHUT: u32 = 33;
pub(crate) const HALF_SHUT: u32 = 24;
/// The rows of the drawing where the wings are hinged, and where their tips
/// are.
const HINGE: usize = 42;
const TIPS: usize = 100;
/// The middle column of the drawing, and half the width of the mouth at
/// its back; it widens from there on by so much a row.
const MIDDLE: f32 = 63.0;
const HALF_MOUTH: f32 = 17.0;
const WIDENS: f32 = 0.31;

/// How far toward the middle a cell of a wing at this row of the drawing
/// is, the wings shut by so many steps.
pub(crate) fn shift(row: usize, shut: u32) -> usize {
    (row.saturating_sub(HINGE) * shut as usize + (TIPS - HINGE) / 2) / (TIPS - HINGE)
}

/// Whether a point of the drawing is in the mouth, between the wings.
pub(crate) fn is_in_the_mouth((x, y): (f32, f32)) -> bool {
    let far = y - HINGE as f32;
    (0.0..(TIPS - HINGE) as f32).contains(&far) && (x - MIDDLE).abs() < HALF_MOUTH + WIDENS * far
}

/// Whether a point of the drawing is in the mouth or before it, no farther
/// from its tips than `reach`.
pub(crate) fn is_before_the_mouth((x, y): (f32, f32), reach: f32) -> bool {
    (HINGE as f32..TIPS as f32 + reach).contains(&y) && (x - MIDDLE).abs() < MIDDLE
}

/// Whether a point of the drawing is against the tip of a wing, no farther
/// than `near`: before the net, but not before its mouth.
pub(crate) fn is_against_a_tip((x, y): (f32, f32), near: f32) -> bool {
    let aside = (x - MIDDLE).abs();
    (TIPS as f32..SIZE.1 as f32 + near).contains(&y) && (HALF_MOUTH * 1.5..MIDDLE + near).contains(&aside)
}

/// Whether a point of the drawing is past the tips of the wings, however
/// near: in front of the net, not in its mouth.
pub(crate) fn is_past_the_tips((x, y): (f32, f32)) -> bool {
    y >= TIPS as f32 && (x - MIDDLE).abs() < MIDDLE
}

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let mut pieces = vec![Piece::new("bag", 'r', ALL, Role::Core)];
    for (k, side) in SIDES.iter().enumerate() {
        let half = [(0, 0, 63, 108), (63, 0, 126, 108)][k];
        // The steel doors, and the ropes along the mouth: not the net around
        // the bag.
        let outer = [(0, 0, 30, 108), (96, 0, 126, 108)][k];
        let inner = [(30, 38, 47, 108), (79, 38, 96, 108)][k];
        pieces.extend([
            Piece::new(side.wing, 'g', half, Role::Limb),
            Piece::new(side.floats, 'b', half, Role::Limb).apart().hanging_on(side.wing),
            Piece::new(side.ropes, '#', outer, Role::Armor).hanging_on(side.wing),
            Piece::new(side.ropes, '#', inner, Role::Armor).hanging_on(side.wing),
        ]);
    }
    let shape = include_str!("../../../../art/monsters/boss-filet-fantome/shape.txt");
    let strength = |letter| match letter {
        'b' => NET_FLOATS,
        'g' => NET_WINGS,
        _ => NET_BAG,
    };
    Blueprint { reads: filled, ..Blueprint::new(shape, pieces, strength) }
}
