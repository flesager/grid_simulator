// SPDX-License-Identifier: GPL-3.0-or-later
//! Charybdis: the water that turns round her, in as she swallows, out as she gives back.

use crate::shapes::{Part, stroke};
use sim::arena::{Arena, Whirl};

const WATER: [u8; 3] = [112, 176, 200];
/// How many threads of water, how many pieces each is drawn in, how long one goes on, in ticks.
const THREADS: usize = 90;
const PIECES: usize = 7;
const LASTS: f32 = 300.0;

pub(super) fn water(arena: &Arena) -> Vec<Part> {
    let Some(((x, y), _)) = arena.boss_body(0) else { return Vec::new() };
    // Asleep, it turns slowly.
    let still = Whirl { at: (x, y), inward: 0.0, round: 0.15, reaches: 190.0 };
    let whirl = arena.whirlpool().unwrap_or(still);
    let mut parts = Vec::new();
    for k in 0..THREADS {
        // Each in its place, that changes once it has faded.
        let clock = arena.tick() as f32 / LASTS + k as f32 * 0.618_034;
        let (turn, age) = (clock.floor(), clock.fract());
        let place = |salt: f32| ((k as f32 * 12.9898 + turn * 78.233 + salt).sin() * 43758.547).fract().abs();
        let (far, angle) = (56.0 + 104.0 * place(1.0), std::f32::consts::TAU * place(2.0));
        let mut at = (x + far * angle.cos(), y + far * angle.sin());
        // Where the water took it since.
        let drift = 14;
        for _ in 0..drift {
            let (px, py) = whirl.push(at);
            let by = age * LASTS / drift as f32;
            at = (at.0 + by * px, at.1 + by * py);
        }
        let faint = (235.0 * (std::f32::consts::PI * age).sin()) as u8;
        for piece in 0..PIECES {
            let (px, py) = whirl.push(at);
            let next = (at.0 + 7.0 * px, at.1 + 7.0 * py);
            let share = (piece + 1) as f32 / PIECES as f32;
            parts.push(stroke(at, next, 0.8, [WATER[0], WATER[1], WATER[2], (faint as f32 * share) as u8]));
            at = next;
        }
    }
    parts
}
