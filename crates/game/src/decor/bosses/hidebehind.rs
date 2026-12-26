// SPDX-License-Identifier: GPL-3.0-or-later
//! The room of the Hidebehind: masts of a wreck, seen from above, the water round each.

use crate::shapes::{Part, Shape, arc};
use sim::arena::Arena;
use std::f32::consts::TAU;

const WOOD: [u8; 4] = [150, 138, 122, 255];
const RING: [u8; 4] = [84, 74, 64, 255];
const IRON: [u8; 4] = [58, 60, 72, 255];
const WATER: [u8; 3] = [92, 146, 168];

/// The top of each: the rings of the wood, an iron hoop round it.
pub(super) fn masts(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    for (k, &at) in arena.masts().iter().enumerate() {
        parts.push(Part { shape: Shape::Disc(at, 7.4), color: IRON });
        parts.push(Part { shape: Shape::Disc(at, 6.4), color: WOOD });
        for (n, radius) in [5.0f32, 3.4, 1.8].into_iter().enumerate() {
            // Each open somewhere, no two alike.
            let from = (k * 3 + n * 2) as f32 * 0.9;
            arc(at, radius, (from, from + TAU * 0.86), 0.35, RING, &mut parts);
        }
        parts.push(Part { shape: Shape::Disc(at, 0.8), color: RING });
    }
    parts
}

/// Rings that spread on the water round them.
pub(super) fn ripples(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    for (k, &at) in arena.masts().iter().enumerate() {
        for n in 0..2 {
            let age = ((arena.tick() + 90 * n + 47 * k as u64) % 180) as f32 / 180.0;
            let color = [WATER[0], WATER[1], WATER[2], (110.0 * (1.0 - age)) as u8];
            arc(at, 10.0 + 14.0 * age, (0.0, TAU), 0.5, color, &mut parts);
        }
    }
    parts
}
