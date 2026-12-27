// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the Far North besides themselves.

use crate::colors::shot_color;
use crate::decor::frost;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::Arena;
use std::f32::consts::{FRAC_PI_2, TAU};

const YARN: [u8; 4] = [226, 232, 240, 255];
const YARN_LINE: [u8; 4] = [120, 134, 152, 255];
const NAIL: [u8; 4] = [206, 214, 224, 255];
const FILINGS: [u8; 3] = [150, 170, 190];
const DEEP: [u8; 4] = [4, 10, 22, 225];
const FOAM: [u8; 3] = [176, 208, 226];

/// A point so far from another, at that angle.
fn from(at: Point, far: f32, angle: f32) -> Point {
    (at.0 + far * angle.cos(), at.1 + far * angle.sin())
}

/// The ball of ice over the heart of the Rat King, as long as nothing cracks it.
pub(super) fn yarn(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let Some((at, turned)) = arena.boss_body(1).filter(|_| arena.boss_has("heart")) else { return parts };
    if arena.boss_part_is_bare("heart") {
        return parts;
    }
    parts.push(Part { shape: Shape::Disc(at, 17.5), color: YARN_LINE });
    parts.push(Part { shape: Shape::Disc(at, 16.5), color: YARN });
    // Strands that go round it, a few one way, a few another.
    for (k, way) in [0.3f32, 1.5, 2.6].into_iter().enumerate() {
        for strand in -2..=2 {
            let aside = 4.6 * strand as f32 + k as f32;
            let half = (16.0f32.powi(2) - aside * aside).max(0.0).sqrt() * [1.0, 0.62, 0.45][k];
            let (sin, cos) = (way + turned).sin_cos();
            let on = |a: f32, b: f32| (at.0 + a * cos - b * sin, at.1 + a * sin + b * cos);
            parts.push(stroke(on(-half, aside), on(half, aside + 1.6), 0.45, YARN_LINE));
        }
    }
    parts
}

/// Nails that stand on the back of each half of the mountain, and the lines of filings between the
/// two as they line up; stuck, all the nails are on the seam.
pub(super) fn filings(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let (Some((a, turned)), Some((b, _))) = (arena.boss_body(0), arena.boss_body(1)) else { return parts };
    let far = (b.0 - a.0).hypot(b.1 - a.1);
    let toward = (b.1 - a.1).atan2(b.0 - a.0);
    if far < 50.0 {
        // Across the seam, side by side.
        let seam = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        for k in -4..=4 {
            let at = from(seam, 2.1 * k as f32, toward + FRAC_PI_2);
            parts.push(stroke(from(at, -7.0, toward), from(at, 7.0, toward), 0.55, NAIL));
        }
        return parts;
    }
    for (at, back) in [(a, turned - FRAC_PI_2), (b, turned + FRAC_PI_2)] {
        for k in -6..=6 {
            let angle = back + 0.19 * k as f32;
            let foot = 26.0 + 5.0 * (0.19 * k as f32).abs();
            parts.push(stroke(from(at, foot, angle), from(at, foot + 5.0 + (k & 1) as f32 * 2.0, angle), 0.7, NAIL));
        }
    }
    if arena.runs().is_some() || arena.whirlpool().is_some() {
        // Bent lines from one to the other, dashes that run to the middle.
        let ran = (arena.tick() % 60) as f32 / 60.0;
        for bend in [-34.0f32, -17.0, 0.0, 17.0, 34.0] {
            let on = |share: f32| {
                let along = 24.0 + share * (far - 48.0);
                let aside = bend * (share * std::f32::consts::PI).sin();
                from(from(a, along, toward), aside, toward + FRAC_PI_2)
            };
            let dashes = (far / 12.0).max(4.0) as usize;
            for k in 0..dashes {
                let share = (k as f32 + if k * 2 < dashes { ran } else { 1.0 - ran }) / dashes as f32;
                let color = [FILINGS[0], FILINGS[1], FILINGS[2], 150];
                parts.push(stroke(on(share.min(1.0)), on((share + 0.4 / dashes as f32).min(1.0)), 0.45, color));
            }
        }
    }
    parts
}

/// The heaps the children of snow come out of: rounds of snow, one on the other, a hole in front.
pub(super) fn heaps(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let Some((boss, _)) = arena.boss_body(0) else { return parts };
    for &at in arena.heaps() {
        for (x, y, radius, color) in [
            (0.0, 0.0, 15.0, YARN_LINE),
            (0.0, 0.0, 14.2, [196, 208, 222, 255]),
            (-2.0, -2.5, 11.0, [214, 224, 235, 255]),
            (-3.5, -4.5, 7.0, YARN),
        ] {
            parts.push(Part { shape: Shape::Disc((at.0 + x, at.1 + y), radius), color });
        }
        let toward = (boss.1 - at.1).atan2(boss.0 - at.0);
        parts.push(Part { shape: Shape::Disc(from(at, 8.0, toward), 4.6), color: [40, 52, 70, 255] });
        for (far, half) in [(12.0, 0.5f32), (9.5, 0.4)] {
            let back = toward + std::f32::consts::PI;
            arc(at, far, (back - half, back + half), 0.4, YARN_LINE, &mut parts);
        }
    }
    parts
}

/// The slab of ice on each door that is shut by it.
pub(super) fn slabs(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    for (at, angle) in arena.doors_shut_by_ice() {
        let on = |along: f32, across: f32| from(from(at, along, angle), across, angle + FRAC_PI_2);
        let slab = |half: f32, wide: f32| {
            Shape::Fan(vec![on(-half, -wide), on(half, -0.86 * wide), on(half, 0.86 * wide), on(-half, wide)])
        };
        parts.push(Part { shape: slab(8.0, 17.0), color: frost::RIM });
        parts.push(Part { shape: slab(7.2, 16.2), color: [120, 168, 200, 255] });
        for (a, b) in [((-6.0, -9.0), (1.0, -3.0)), ((1.0, -3.0), (6.0, -7.0)), ((-4.0, 8.0), (5.0, 3.0))] {
            parts.push(stroke(on(a.0, a.1), on(b.0, b.1), 0.4, frost::RIM));
        }
    }
    parts
}

/// The hole one of them fell in: dark water, and rings that spread from it.
pub(super) fn hole(arena: &Arena, bodies: std::ops::Range<usize>, radius: f32) -> Vec<Part> {
    let mut parts = Vec::new();
    for (at, _) in bodies.filter_map(|b| arena.boss_body(b)).filter(|b| arena.is_in_open_water(b.0)) {
        parts.push(Part { shape: Shape::Disc(at, radius), color: DEEP });
        for n in 0..3 {
            let age = ((arena.tick() + 60 * n) % 180) as f32 / 180.0;
            let color = [FOAM[0], FOAM[1], FOAM[2], (170.0 * (1.0 - age)) as u8];
            arc(at, radius * (0.8 + 0.5 * age), (0.0, TAU), 0.7, color, &mut parts);
        }
    }
    parts
}

/// The curtain of light the fox sweeps up behind her.
pub(super) fn curtain(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let (Some((at, turned)), Some(color)) = (arena.boss_body(0), arena.light_of_the_boss()) else { return parts };
    // Her front is down on the drawing.
    let behind = turned - FRAC_PI_2;
    let ring = |k: f32| from(from(at, 48.0, behind), k, behind + FRAC_PI_2);
    frost::veil(arena.tick(), ring, 44.0, shot_color(color), &mut parts);
    parts
}
