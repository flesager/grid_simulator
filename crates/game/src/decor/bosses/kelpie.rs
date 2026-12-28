// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kelpie.

use super::{WAY, Way};
use crate::shapes::{Part, Point, Shape, stroke};
use sim::arena::Arena;
use std::f32::consts::TAU;

const DEEP: [u8; 4] = [26, 62, 76, 210];
const SHORE: [u8; 4] = [104, 150, 160, 230];
const RIPPLE: [u8; 4] = [150, 205, 215, 90];

/// The pools it carries people off to: dark water, ripples that run in to the middle.
pub(super) fn pools(arena: &Arena) -> Vec<Part> {
    let Some((pools, (wide, tall))) = arena.pools() else { return Vec::new() };
    let mut parts = Vec::new();
    for (x, y) in pools {
        let round = |share: f32| -> Vec<Point> {
            let at = |k: usize| {
                let (sin, cos) = (k as f32 * TAU / 36.0).sin_cos();
                (x + wide * share * cos, y + tall * share * sin)
            };
            (0..36).map(at).collect()
        };
        parts.push(Part { shape: Shape::Fan(round(1.0)), color: DEEP });
        let mut ring = |share: f32, half: f32, color| {
            let all = round(share);
            parts.extend((0..36).map(|k| stroke(all[k], all[(k + 1) % 36], half, color)));
        };
        ring(1.0, 0.7, SHORE);
        for k in 0..3 {
            let share = 1.0 - (arena.tick() as f32 / 360.0 + k as f32 / 3.0).fract();
            ring(share.max(0.08), 0.35, RIPPLE);
        }
    }
    parts
}

/// Along its way, as it rears: hoofprints, one after the other.
pub(super) fn prints(arena: &Arena) -> Vec<Part> {
    let Some(way) = arena.runs().and_then(|run| Way::of(arena, run)) else { return Vec::new() };
    let mut parts = Vec::new();
    for (k, along) in way.marks(24.0).enumerate() {
        for side in [-1.0, 1.0] {
            // A horseshoe: open behind.
            let foot = side * 9.0 + if k % 2 == 0 { 3.0 } else { -3.0 };
            for (a, b) in [((0.0, -3.0), (4.0, -2.2)), ((4.0, -2.2), (4.0, 2.2)), ((4.0, 2.2), (0.0, 3.0))] {
                let on = |(x, y): Point| way.on(along + x, foot + y);
                parts.push(stroke(on(a), on(b), 0.8, WAY));
            }
        }
    }
    parts
}
