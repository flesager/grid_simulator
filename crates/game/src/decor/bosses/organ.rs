// SPDX-License-Identifier: GPL-3.0-or-later
//! The Organ.

use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, stroke};
use sim::arena::Arena;

const TIN: [f32; 3] = [112.0, 116.0, 134.0];
const DEAD: [f32; 3] = [58.0, 62.0, 74.0];
const DARK: [u8; 4] = [16, 17, 26, 255];

/// For each pipe of the case: how wide its group of fronts is, and how high each of them.
const PIPES: [(f32, &[f32]); 7] = [
    (13.0, &[34.0]),
    (19.0, &[46.0, 46.0]),
    (39.0, &[58.0, 66.0, 58.0]),
    (13.0, &[38.0]),
    (39.0, &[58.0, 66.0, 58.0]),
    (19.0, &[46.0, 46.0]),
    (13.0, &[34.0]),
];
/// From the middle of the case back to where the fronts stand.
const BACK: f32 = 29.0;

/// The fronts of its pipes, in the rock behind it: tin, dull once the reed is broken; the one
/// about to blow takes its color, from its foot up.
pub(super) fn fronts(arena: &Arena) -> Vec<Part> {
    let (Some(((x, y), _)), Some(boss)) = (arena.boss_body(0), arena.boss()) else { return Vec::new() };
    let (fx, fy) = sim::structure::outward(boss.facing());
    // So far back from its front, so far along it as it is drawn.
    let on = |(along, back): Point| (x + along * fy - back * fx, y - along * fx - back * fy);
    let mut parts = Vec::new();
    for (&(wide, heights), pipe) in PIPES.iter().zip(arena.in_turn()) {
        // Over its reed.
        let middle = (pipe.at.0 - x) * fy - (pipe.at.1 - y) * fx;
        let each = wide / heights.len() as f32;
        for (n, &high) in heights.iter().enumerate() {
            let from = middle - wide / 2.0 + n as f32 * each;
            let (left, right) = (from + 0.6, from + each - 0.6);
            let front = |low: f32, high: f32, inset: f32| {
                let (l, r) = (left + inset, right - inset);
                let all = [
                    (l, BACK + low),
                    (l, BACK + high - 4.0),
                    ((l + r) / 2.0, BACK + high),
                    (r, BACK + high - 4.0),
                    (r, BACK + low),
                ];
                Shape::Fan(all.map(on).to_vec())
            };
            let shade = |by: f32| {
                let c = if pipe.stands { TIN } else { DEAD }.map(|c| (c * by) as u8);
                [c[0], c[1], c[2], 255]
            };
            parts.push(Part { shape: front(0.0, high + 1.0, -0.8), color: DARK });
            parts.push(Part { shape: front(0.0, high, 0.0), color: shade(1.0) });
            parts.push(stroke(on((left + 1.8, BACK + 14.0)), on((left + 1.8, BACK + high - 6.0)), 0.7, shade(1.35)));
            if let Some((share, color)) = pipe.near.zip(pipe.color) {
                let [r, g, b, _] = shot_color(color);
                let light = (120.0 + 120.0 * share) as u8;
                parts.push(Part { shape: front(0.0, 6.0 + (high - 6.0) * share, 0.0), color: [r, g, b, light] });
            }
            // Its mouth.
            let lip = [(left + 1.0, BACK + 7.0), (right - 1.0, BACK + 7.0), ((left + right) / 2.0, BACK + 13.0)];
            parts.push(Part { shape: Shape::Fan(lip.map(on).to_vec()), color: DARK });
        }
    }
    parts
}
