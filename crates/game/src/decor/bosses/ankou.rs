// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ankou: the mist his cart comes out of, its ruts, his scythe, his lantern, and whoever
//! fell before him last, on the front of the cart.

use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::Arena;
use sim::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, TAU};

const RUT: [u8; 4] = [150, 176, 196, 210];
const EDGE: [u8; 4] = [255, 236, 150, 120];
const MIST: [u8; 3] = [168, 178, 196];
const WOOD: [u8; 4] = [122, 98, 74, 255];
const IRON: [u8; 4] = [224, 228, 238, 255];
const DARK: [u8; 4] = [30, 31, 43, 255];
/// How far apart its wheels run, from the middle of its way, and how far it wounds.
const WHEELS: f32 = 32.0;
const WOUNDS: f32 = 41.0;
/// Where the scythe turns, from the middle of the cart, then from that of the man; where the
/// lantern hangs on each.
const ON_THE_CART: Point = (0.0, -18.0);
const ON_FOOT: Point = (0.0, -6.0);

/// Its ruts, that light up from where it comes; the mist there, and rings as it creaks.
pub(super) fn ruts(arena: &Arena) -> Vec<Part> {
    let Some((ruts, along)) = arena.ruts() else { return Vec::new() };
    let tick = arena.tick();
    let mut parts = Vec::new();
    // Gone behind the cart.
    let first = (along as usize).min(ruts.len() - 1);
    let on = |k: usize, aside: f32| {
        let (a, b) = (ruts[k.saturating_sub(4)], ruts[(k + 4).min(ruts.len() - 1)]);
        let long = (b.0 - a.0).hypot(b.1 - a.1).max(0.1);
        let (ux, uy) = ((b.0 - a.0) / long, (b.1 - a.1) / long);
        (ruts[k].0 - aside * uy, ruts[k].1 + aside * ux)
    };
    for k in (first..ruts.len().saturating_sub(20)).step_by(8) {
        for side in [-1.0f32, 1.0] {
            parts.push(stroke(on(k, side * WHEELS), on(k + 8, side * WHEELS), 1.3, RUT));
            if (k / 8 + tick as usize / 12).is_multiple_of(3) {
                parts.push(stroke(on(k, side * WOUNDS), on(k + 8, side * WOUNDS), 0.6, EDGE));
            }
        }
    }
    if along < 40.0 {
        for n in 0..3u64 {
            let age = ((tick + n * 30) % 90) as f32 / 90.0;
            let color = [MIST[0], MIST[1], MIST[2], (150.0 * (1.0 - age)) as u8];
            arc(ruts[0], 14.0 + 40.0 * age, (0.0, TAU), 0.7, color, &mut parts);
        }
    }
    for (at, thick) in [(ruts[0], 1.0 - along / 120.0), (ruts[ruts.len() - 1], 0.6)] {
        mist(at, thick.clamp(0.0, 1.0), tick, &mut parts);
    }
    parts
}

fn mist((x, y): Point, thick: f32, tick: u64, parts: &mut Vec<Part>) {
    for k in 0..14 {
        let (turn, slow) = (k as f32 * 2.4, tick as f32 * 0.012 + k as f32);
        let far = 8.0 + 3.6 * k as f32;
        let at = (x + far * turn.cos() + 4.0 * slow.sin(), y + far * turn.sin() + 3.0 * slow.cos());
        let faint = (34.0 * thick * (1.0 - k as f32 / 18.0)) as u8;
        parts.push(Part { shape: Shape::Disc(at, 17.0 - 0.6 * k as f32), color: [MIST[0], MIST[1], MIST[2], faint] });
    }
}

pub(super) fn scythe_and_lantern(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let cart = arena.boss_body(0).filter(|_| arena.boss_has("cart"));
    let man = arena.boss_body(3).filter(|_| arena.boss_has("man"));
    let (Some((at, angle)), joint) = (if man.is_some() { (man, ON_FOOT) } else { (cart, ON_THE_CART) }) else {
        return parts;
    };
    let turned = |(dx, dy): Point, by: f32| {
        let (sin, cos) = by.sin_cos();
        (dx * cos - dy * sin, dx * sin + dy * cos)
    };
    let on = |p: Point| {
        let (dx, dy) = turned(p, angle);
        (at.0 + dx, at.1 + dy)
    };
    // It goes round with what it is about to strike, and strikes.
    let swing = arena.strikes().iter().map(|s| s.progress(arena.tick())).find(|p| *p < 1.6);
    let turn = swing.map_or(0.0, |p| if p < 0.8 { -0.7 * p } else { -0.56 + (p - 0.8) * 9.0 });
    let with = |(dx, dy): Point| {
        let (dx, dy) = turned((dx, dy), turn);
        on((joint.0 + dx, joint.1 + dy))
    };
    let (foot, head) = (with((-31.0, 21.0)), with((37.0, -31.0)));
    parts.push(stroke(foot, head, 2.1, DARK));
    parts.push(stroke(foot, head, 1.3, WOOD));
    // The blade, its edge outward.
    let blade: Vec<Point> = (0..=8)
        .map(|k| {
            let v = k as f32 / 8.0;
            (37.0 + 21.0 * (v * FRAC_PI_2).sin(), -31.0 + 48.0 * v * v)
        })
        .collect();
    let thick = |k: usize| 5.0 * (1.0 - k as f32 / 8.0) + 0.5;
    for k in 0..8 {
        let (a, b) = (blade[k], blade[k + 1]);
        let piece = [a, b, (b.0 - thick(k + 1), b.1 + 0.4), (a.0 - thick(k), a.1 + 2.0)];
        parts.push(Part { shape: Shape::Fan(piece.map(with).to_vec()), color: IRON });
        parts.push(stroke(with(a), with(b), 0.5, DARK));
    }
    // The lantern, at the end of a hook.
    let (hook, hangs) = (on((-38.0, joint.1 - 2.0)), on((-38.0, joint.1 + 6.0)));
    let beats = 0.6 * (arena.tick() as f32 * 0.09).sin();
    parts.push(stroke(on((-24.0, joint.1)), hook, 0.7, DARK));
    parts.push(stroke(hook, hangs, 0.5, DARK));
    let [r, g, b, _] = shot_color(SHOT_LEVELS[2]);
    parts.push(Part { shape: Shape::Disc(hangs, 8.0 + beats), color: [r, g, b, 70] });
    parts.push(Part { shape: Shape::Disc(hangs, 4.2), color: DARK });
    parts.push(Part { shape: Shape::Disc(hangs, 2.9 + 0.4 * beats), color: [255, 196, 150, 255] });
    // Whoever fell here last, on the front of the cart, heads up.
    if let (Some(_), None, Some(_)) = (cart, man, arena.who_fell_here()) {
        rider(&on, &mut parts);
    }
    parts
}

/// The two heads of Echo, small.
fn rider(on: &impl Fn(Point) -> Point, parts: &mut Vec<Part>) {
    const WHITE: [u8; 4] = [236, 236, 242, 255];
    let (x, y) = (16.5, 5.5);
    let disc = |p: Point, radius: f32, color| Part { shape: Shape::Disc(on(p), radius), color };
    parts.push(disc((x, y + 3.0), 2.6, WHITE));
    for (side, color) in [(-1.0f32, SHOT_LEVELS[0]), (1.0, SHOT_LEVELS[2])] {
        parts.push(disc((x + side * 2.3, y - 1.4), 2.4, WHITE));
        parts.push(disc((x + side * 2.9, y - 3.0), 1.6, shot_color(color)));
        parts.push(disc((x + side * 2.3, y - 0.6), 0.6, DARK));
    }
}
