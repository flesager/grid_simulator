// SPDX-License-Identifier: GPL-3.0-or-later
//! The Birdcage.

use crate::shapes::{Part, stroke};
use sim::arena::Arena;
use std::f32::consts::TAU;

/// Its hinges, in the order of the quarters of its drawing.
const HINGES: [&str; 4] = ["first hinge", "second hinge", "third hinge", "last hinge"];

/// The wires of its cage, over the ground: a frame, a ring where they meet, and a line from
/// each bar and hinge to it. Waves do not feel them; those of a corner go with its hinge.
pub(super) fn wires(arena: &Arena) -> Vec<Part> {
    const RING: f32 = 26.0;
    const PIECES: usize = 32;
    const WIRE: [u8; 4] = [112, 114, 132, 255];
    let Some(((x, y), turned)) = arena.boss_body(0) else { return Vec::new() };
    let (sin, cos) = turned.sin_cos();
    let on = |(dx, dy): (f32, f32)| (x + dx * cos - dy * sin, y + dx * sin + dy * cos);
    let mut parts = Vec::new();
    for (k, _) in HINGES.iter().enumerate().filter(|(_, hinge)| arena.boss_has(hinge)) {
        let (sx, sy) = (if k % 2 == 0 { -1.0 } else { 1.0 }, if k < 2 { -1.0 } else { 1.0 });
        let place = |(dx, dy): (f32, f32)| (sx * dx, sy * dy);
        // From the hinge, along both sides, to the middle of each.
        for (from, to) in [((44.0, 44.0), (0.0, 44.0)), ((48.0, 40.0), (48.0, 0.0))] {
            parts.push(stroke(on(place(from)), on(place(to)), 0.4, WIRE));
        }
        for (px, py) in [(44.0f32, 40.0f32), (24.0, 44.0), (8.0, 44.0), (48.0, 12.0)] {
            let far = px.hypot(py);
            parts.push(stroke(on(place((px, py))), on(place((px * RING / far, py * RING / far))), 0.4, WIRE));
        }
        for piece in 0..PIECES / 4 {
            let at = |n: usize| {
                let (sin, cos) = (n as f32 * TAU / PIECES as f32).sin_cos();
                on(place((RING * cos, RING * sin)))
            };
            parts.push(stroke(at(piece), at(piece + 1), 0.6, [186, 188, 204, 255]));
        }
    }
    parts
}
