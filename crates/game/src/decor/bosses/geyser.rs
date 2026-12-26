// SPDX-License-Identifier: GPL-3.0-or-later
//! The Geyser: its eyes, that go to the arm about to throw, the swelling of that arm, its jets.

use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, stroke};
use sim::arena::Arena;

const DARK: [u8; 4] = [38, 39, 52, 255];
const WHITE: [u8; 4] = [228, 229, 236, 255];
const WATER: [u8; 4] = [190, 232, 244, 220];
const STEAM: [u8; 4] = [200, 210, 225, 46];

/// The middles of its eyes from the point it turns round, how wide each is, and its pupil.
const EYES: [Point; 2] = [(-9.5, -6.0), (9.5, -6.0)];
const EYE: f32 = 6.6;
const PUPIL: f32 = 2.7;
/// How long a jet lasts, in ticks, and how far it goes, in cells.
const JET: u64 = 60;
const LONG: f32 = 30.0;

pub(super) fn face_and_jets(arena: &Arena) -> Vec<Part> {
    let Some(((x, y), angle)) = arena.boss_body(0) else { return Vec::new() };
    let (sin, cos) = angle.sin_cos();
    let on = |(dx, dy): Point| (x + dx * cos - dy * sin, y + dx * sin + dy * cos);
    let mut parts = Vec::new();
    let disc = |at: Point, radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
    let arms = arena.in_turn();
    // Asleep: as it is drawn.
    if !arena.boss().is_some_and(|b| b.is_awake()) {
        return Vec::new();
    }
    let mut looks = None;
    for (k, arm) in arms.iter().enumerate().filter(|(_, arm)| arm.stands) {
        let (ax, ay) = arm.at;
        let far = (ax - x).hypot(ay - y).max(1.0);
        let (ux, uy) = ((ax - x) / far, (ay - y) / far);
        let at = |along: f32, aside: f32| (x + along * ux - aside * uy, y + along * uy + aside * ux);
        if let Some(share) = arm.near {
            // The next one to throw: rings of light go up it, from its root to its tip.
            if looks.is_none_or(|(_, s)| share > s) {
                looks = Some(((ux, uy), share));
            }
            let [r, g, b, _] = arm.color.map_or(WHITE, shot_color);
            let top = 18.0 + (far - 14.0) * share;
            for ring in 0..4 {
                let along = top - 7.0 * ring as f32;
                if along > 16.0 {
                    let bow = |s: f32| at(along + 2.5 * (1.0 - s * s), 11.0 * s);
                    let faint = 230 - 50 * ring as u8;
                    for q in 0..6 {
                        let s = |q: usize| q as f32 / 3.0 - 1.0;
                        parts.push(stroke(bow(s(q)), bow(s(q + 1)), 1.6, [r, g, b, faint]));
                    }
                }
            }
        }
        if let Some(ticks) = arm.since.filter(|&t| t < JET) {
            let share = ticks as f32 / JET as f32;
            let (from, to) = (far + 6.0, far + 8.0 + LONG * (4.0 * share).min(1.0));
            let faint = (220.0 * (1.0 - share)) as u8;
            let fan = [at(from, -4.0), at(from, 4.0), at(to, 8.0), at(to + 4.0, 0.0), at(to, -8.0)];
            parts.push(Part { shape: Shape::Fan(fan.to_vec()), color: [WATER[0], WATER[1], WATER[2], faint] });
        }
        // Steam, slowly.
        for puff in 0..2u64 {
            let age = ((arena.tick() + puff * 130 + k as u64 * 50) % 260) as f32 / 260.0;
            let faint = (STEAM[3] as f32 * (1.0 - age)) as u8;
            let rises = at(far + 8.0 + 16.0 * age, 3.0 * (age * 9.0 + k as f32).sin());
            parts.push(disc(rises, 3.0 + 5.0 * age, [STEAM[0], STEAM[1], STEAM[2], faint]));
        }
    }
    // Out of breath.
    let shut = arms.iter().any(|arm| arm.bare);
    for eye in EYES {
        let middle = on(eye);
        if shut {
            parts.push(disc(middle, EYE, WHITE));
            parts.push(stroke(on((eye.0 - 5.0, eye.1 + 1.5)), on((eye.0, eye.1 + 3.5)), 1.4, DARK));
            parts.push(stroke(on((eye.0, eye.1 + 3.5)), on((eye.0 + 5.0, eye.1 + 1.5)), 1.4, DARK));
            continue;
        }
        let Some(((ux, uy), _)) = looks else { continue };
        parts.push(disc(middle, EYE, WHITE));
        let seen = (middle.0 + 3.6 * ux, middle.1 + 3.6 * uy);
        parts.push(disc(seen, PUPIL, DARK));
        // Its lid, half way down: nothing surprises it any more.
        parts.push(stroke(on((eye.0 - EYE, eye.1 - 4.0)), on((eye.0 + EYE, eye.1 - 4.0)), 1.6, DARK));
    }
    parts
}
