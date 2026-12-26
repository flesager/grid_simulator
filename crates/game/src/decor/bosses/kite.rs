// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kite and its Reel.

use crate::hud::OUTLINE;
use crate::shapes::{Part, Point, Shape, stroke};
use sim::arena::Arena;

const LINE: [u8; 4] = [214, 208, 190, 255];
const BOW: [u8; 4] = [228, 228, 234, 255];
/// The kite: its sail, and what is painted on it.
const SAIL: [u8; 4] = [228, 228, 234, 255];
const FOLD: [u8; 4] = [96, 98, 116, 255];
/// How high over its shadow it is seen, in cells.
const HIGH: f32 = 16.0;
const PLANK: [u8; 4] = [70, 62, 54, 255];
const GAP: [u8; 4] = [38, 34, 32, 255];

/// The jetty the reel lies on.
pub(super) fn jetty(arena: &Arena) -> Vec<Part> {
    let Some((x, y)) = arena.reel() else { return Vec::new() };
    let (half, deep) = (34.0, 28.0);
    let block = |x0: f32, y0: f32, x1: f32, y1: f32, color| Part {
        shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]),
        color,
    };
    let mut parts = vec![block(x - half - 1.0, y - deep - 1.0, x + half + 1.0, y + deep + 1.0, GAP)];
    for k in 0..7 {
        let top = y - deep + k as f32 * 2.0 * deep / 7.0;
        // No two planks end at the same place.
        let short = 3.0 * ((k * 5) as f32 * 0.618_034).fract();
        parts.push(block(x - half + short, top + 0.6, x + half - 3.0 + short, top + 2.0 * deep / 7.0 - 0.6, PLANK));
    }
    parts
}

/// Its line, that sags, and its tail with its bows, that trails behind.
pub(super) fn line(arena: &Arena) -> Vec<Part> {
    let mut points = arena.line(25);
    // From the kite down to the ground.
    let last = points.len().max(2) - 1;
    points.iter_mut().enumerate().for_each(|(k, p)| p.1 -= HIGH * (1.0 - k as f32 / last as f32));
    let mut parts: Vec<Part> = points.windows(2).map(|w| stroke(w[0], w[1], 0.65, LINE)).collect();
    let Some(((x, y), turned)) = arena.boss_body(0).filter(|_| arena.boss_has("kite") && !points.is_empty()) else {
        return parts;
    };
    // Over its shadow, as high as it flies.
    let (x, y) = (x, y - HIGH);
    // Behind it: it is drawn nose down.
    let (sin, cos) = (turned + std::f32::consts::FRAC_PI_2).sin_cos();
    let t = arena.tick() as f32 * 0.05;
    let on = |back: f32| -> Point {
        let aside = 0.14 * (back - 34.0).max(0.0) * (0.12 * back - t).sin();
        (x - back * cos - aside * sin, y - back * sin + aside * cos)
    };
    const STEP: f32 = 4.0;
    parts.extend((0..12).map(|k| stroke(on(34.0 + STEP * k as f32), on(38.0 + STEP * k as f32), 0.6, LINE)));
    for back in [48.0, 62.0, 76.0] {
        let ((ax, ay), (bx, by)) = (on(back - 2.0), on(back + 2.0));
        let far = (bx - ax).hypot(by - ay).max(0.1);
        let (ux, uy, (mx, my)) = ((bx - ax) / far, (by - ay) / far, on(back));
        for side in [-1.0, 1.0] {
            let wing = |along: f32, out: f32| (mx + along * ux - side * out * uy, my + along * uy + side * out * ux);
            parts.push(Part { shape: Shape::Fan(vec![(mx, my), wing(-2.6, 5.0), wing(2.6, 5.0)]), color: BOW });
        }
    }
    skate((x, y), (sin, cos), &mut parts);
    parts
}

/// The kite itself: a lozenge painted as a skate, its nose that way.
fn skate((x, y): Point, (sin, cos): (f32, f32), parts: &mut Vec<Part>) {
    let on = |(ahead, aside): Point| (x + ahead * cos - aside * sin, y + ahead * sin + aside * cos);
    let sail = |out: f32| {
        let corners = [(33.0 + out, 0.0), (-2.0, 36.0 + out), (-34.0 - out, 0.0), (-2.0, -36.0 - out)];
        Shape::Fan(corners.map(on).to_vec())
    };
    parts.push(Part { shape: sail(1.4), color: OUTLINE });
    parts.push(Part { shape: sail(0.0), color: SAIL });
    // Its frame, and the folds of its wings.
    for (a, b, half) in [
        ((32.0, 0.0), (-33.0, 0.0), 0.7),
        ((-2.0, 35.0), (-2.0, -35.0), 0.5),
        ((14.0, 12.0), (-20.0, 8.0), 0.4),
        ((14.0, -12.0), (-20.0, -8.0), 0.4),
        ((7.0, 21.0), (-13.0, 17.0), 0.4),
        ((7.0, -21.0), (-13.0, -17.0), 0.4),
    ] {
        parts.push(stroke(on(a), on(b), half, FOLD));
    }
    for side in [-1.0, 1.0] {
        let eye = on((17.0, 7.0 * side));
        let disc = |radius: f32, color| Part { shape: Shape::Disc(eye, radius), color };
        parts.extend([disc(4.0, OUTLINE), disc(3.0, SAIL), disc(1.6, OUTLINE)]);
    }
}
