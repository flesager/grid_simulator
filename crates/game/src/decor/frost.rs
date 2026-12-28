// SPDX-License-Identifier: GPL-3.0-or-later
//! The water of the North and its ice, block by block, on the ground: waves show through both.

use super::things::DARK;
use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, View, is_near, stroke};
use sim::arena::Arena;
use sim::structure::Structure;
use sim::tuning::SHOT_LEVELS;

/// Open water: darker and bluer than the ground.
const WATER: [u8; 4] = [8, 30, 58, 170];
/// Where it ends, against the ground.
const SHORE: [u8; 4] = [92, 128, 162, 210];
const RIPPLE: [u8; 3] = [120, 165, 205];
/// Ice: a pale sheet, its cracks, its rim.
const ICE: [u8; 4] = [168, 205, 226, 74];
const CRACK: [u8; 4] = [226, 242, 250, 90];
pub(super) const RIM: [u8; 4] = [232, 246, 252, 215];

/// The water and the ice.
pub(super) fn ice(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let near = |b: &sim::structure::Rect| {
        b.2 as f32 >= view.0 && b.3 as f32 >= view.1 && b.0 as f32 <= view.2 && b.1 as f32 <= view.3
    };
    let blocks: Vec<_> = arena.ice().filter(|i| near(&i.bounds)).collect();
    let frozen: std::collections::HashSet<(usize, usize)> =
        blocks.iter().filter(|i| i.frozen).map(|i| (i.bounds.0, i.bounds.1)).collect();
    let wet: std::collections::HashSet<(usize, usize)> = blocks.iter().map(|i| (i.bounds.0, i.bounds.1)).collect();
    let now = arena.tick() as f32;
    for i in &blocks {
        let (left, top, right, bottom) = i.bounds;
        let (x0, y0, x1, y1) = (left as f32, top as f32, right as f32, bottom as f32);
        // Always the same for a block, and nothing like that of its neighbors.
        let seed = (left as u32).wrapping_mul(0x9E37_79B1) ^ (top as u32).wrapping_mul(0x85EB_CA77);
        let toss = |k: u32| {
            let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
            ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
        };
        let sheet = |color| Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color };
        // On its way from one to the other: a little of the other already.
        let [r, g, b, a] = ICE;
        let there = if i.frozen { 1.0 - 0.6 * i.turns } else { 0.55 * i.turns };
        if !i.frozen {
            parts.push(sheet(WATER));
            // A ripple in three blocks, that comes and goes.
            if toss(1) < 0.34 {
                let beat = (0.017 * now + 6.3 * toss(2)).sin();
                let (x, y) = (x0 + 1.0 + 3.0 * toss(3) + beat, y0 + 1.0 + 4.0 * toss(4));
                let [r, g, b] = RIPPLE;
                parts.push(stroke((x, y), (x + 3.2, y), 0.3, [r, g, b, (60.0 + 45.0 * beat) as u8]));
            }
        }
        if there > 0.03 {
            parts.push(sheet([r, g, b, (a as f32 * there) as u8]));
        }
        if i.frozen && toss(5) < 0.3 {
            let (from, to) = ((x0 + 5.0 * toss(6), y0 + 0.5), (x0 + 5.0 * toss(7), y1 - 0.5));
            let middle = (x0 + 5.5 * toss(8), (y0 + y1) / 2.0);
            parts.extend([stroke(from, middle, 0.22, CRACK), stroke(middle, to, 0.22, CRACK)]);
        }
        let side = right - left;
        for (next, from, to) in [
            (left.checked_sub(side).map(|x| (x, top)), (x0, y0), (x0, y1)),
            (Some((right, top)), (x1, y0), (x1, y1)),
            (top.checked_sub(side).map(|y| (left, y)), (x0, y0), (x1, y0)),
            (Some((left, bottom)), (x0, y1), (x1, y1)),
        ] {
            let ends = |blocks: &std::collections::HashSet<(usize, usize)>| next.is_none_or(|n| !blocks.contains(&n));
            if i.frozen && ends(&frozen) {
                parts.push(stroke(from, to, 0.4, RIM));
            } else if !i.frozen && ends(&wet) {
                parts.push(stroke(from, to, 0.35, SHORE));
            }
        }
    }
}

/// A trigger that only goes on under red carried or gathered by ice: a frame as thick as it is, that lights
/// up from its corners as it takes it in.
pub(super) fn thick(s: &Structure, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds();
    let (x0, y0, x1, y1) = (x0 as f32 - 2.2, y0 as f32 - 2.2, x1 as f32 + 2.2, y1 as f32 + 2.2);
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let full = if s.is_on() { 1.0 } else { s.charge() };
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        parts.push(stroke(a, b, 1.9, DARK));
        parts.push(stroke(a, b, 1.2, [86, 100, 116, 255]));
        let on = |t: f32| (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1));
        if full > 0.02 {
            parts.push(stroke(a, on(full), 1.2, shot_color(SHOT_LEVELS[2])));
        }
    }
}

/// A curtain of northern lights: strips side by side along `on`, given how far from its middle,
/// `half` on each side, that wave and fade upward.
pub(super) fn veil(tick: u64, on: impl Fn(f32) -> Point, half: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    const STRIPS: i32 = 13;
    let ([r, g, b, _], t) = (color, tick as f32);
    for k in -STRIPS..=STRIPS {
        let share = k as f32 / STRIPS as f32;
        let (x, y) = on(share * half);
        let sway = 3.0 * (0.021 * t + 0.7 * k as f32).sin();
        let tall = (15.0 + 7.0 * (0.013 * t + 1.9 * k as f32).sin()) * (1.0 - 0.55 * share.abs());
        let light = 90.0 * (1.0 - 0.6 * share.abs());
        let wide = 0.5 * half / STRIPS as f32;
        for (low, high, by) in [(0.0, 0.34, 1.0f32), (0.34, 0.68, 0.6), (0.68, 1.0, 0.28)] {
            let at = |up: f32, side: f32| (x + side + sway * up, y - tall * up);
            let shape = Shape::Fan(vec![at(low, -wide), at(low, wide), at(high, wide), at(high, -wide)]);
            parts.push(Part { shape, color: [r, g, b, (light * by) as u8] });
        }
    }
}

/// Rime at the feet of what the ice holds still; where glass does, it climbs them in points.
pub(super) fn rime(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for ((x0, y0, x1, y1), is_glass) in arena.held_still() {
        let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
        if !is_near(view, ((x0 + x1) / 2.0, (y0 + y1) / 2.0)) {
            continue;
        }
        let corners = [(x0, y0, 1.0, 1.0), (x1, y0, -1.0, 1.0), (x1, y1, -1.0, -1.0), (x0, y1, 1.0, -1.0)];
        for (x, y, dx, dy) in corners {
            if is_glass {
                super::sand::clasp((x, y), (dx, dy), parts);
                continue;
            }
            for (a, b) in [((-1.5, 0.0), (6.5, 0.0)), ((0.0, -1.5), (0.0, 6.5)), ((-1.0, -1.0), (3.5, 3.5))] {
                let on = |(a, b): (f32, f32)| (x + a * dx, y + b * dy);
                parts.push(stroke(on(a), on(b), 0.8, RIM));
            }
        }
    }
}
