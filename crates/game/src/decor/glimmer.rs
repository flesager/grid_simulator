// SPDX-License-Identifier: GPL-3.0-or-later
//! What to use next glimmers, for who has been stuck a while: small stars that come and go.

use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, is_near};
use sim::adventure::Adventure;
use std::f32::consts::TAU;

/// How far round they come, in cells, how many at once, and how long each lasts, in ticks.
const AROUND: f32 = 13.0;
const STARS: u64 = 5;
const LASTS: u64 = 150;

pub(super) fn glimmers(a: &Adventure, view: View, parts: &mut Vec<Part>) {
    for at in a.glimmers().iter().copied().filter(|&at| is_near(view, at)) {
        for k in 0..STARS {
            // Each one in its turn, elsewhere every time.
            let time = a.arena().tick() + k * LASTS / STARS;
            let (round, age) = (time / LASTS, (time % LASTS) as f32 / LASTS as f32);
            let toss = |salt: u64| (((round * 7 + k) * salt) as f32 * 0.618_034).fract();
            let (sin, cos) = (TAU * toss(13)).sin_cos();
            let far = AROUND * (0.35 + 0.65 * toss(29));
            star((at.0 + far * cos, at.1 + far * sin), (age * TAU / 2.0).sin(), parts);
        }
    }
}

/// A star of four points, as large as it is bright.
fn star((x, y): Point, bright: f32, parts: &mut Vec<Part>) {
    let [r, g, b, _] = PLAYER;
    let (long, thin) = (6.0 * bright, 0.9 * bright);
    let halo = Part { shape: Shape::Disc((x, y), 0.6 * long), color: [r, g, b, (50.0 * bright) as u8] };
    let color = [r, g, b, (255.0 * bright) as u8];
    let upright = Shape::Fan(vec![(x, y - long), (x + thin, y), (x, y + long), (x - thin, y)]);
    let across = Shape::Fan(vec![(x - 0.7 * long, y), (x, y - thin), (x + 0.7 * long, y), (x, y + thin)]);
    parts.extend([halo, Part { shape: upright, color }, Part { shape: across, color }]);
}
