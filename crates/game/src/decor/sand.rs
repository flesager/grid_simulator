// SPDX-License-Identifier: GPL-3.0-or-later
//! The sand of the buried city, block by block: heaps, the glass red makes of them, its litter, and
//! the windows set in lead. Each is told by what is drawn on it, whatever its color: grain; two
//! glints; triangles; a red pane by wide bars, a blue one by thin lines, on its dust already.

use crate::colors::shot_color;
use crate::shapes::{Part, Shape, View, line, stroke};
use sim::arena::{Arena, Dust, SandLook, SandState};
use sim::structure::Rect;
use sim::tuning::SHOT_LEVELS;
use std::collections::HashSet;

/// A heap: duller than any wave, its shaded side, its grains and its lit crest.
const HEAP: [u8; 4] = [116, 104, 86, 255];
const GRAIN: [u8; 4] = [82, 73, 60, 255];
const SPECK: [u8; 4] = [150, 136, 114, 255];
const CREST: [u8; 4] = [192, 177, 150, 255];
/// Glass: hardly there, its glints, its rim; and how it glows.
const GLASS: [u8; 4] = [190, 214, 214, 26];
const GLINT: [u8; 4] = [236, 248, 248, 120];
const RIM: [u8; 4] = [206, 226, 226, 220];
const HOT: [u8; 3] = [255, 214, 170];
/// What is left of it.
const LITTER: [u8; 4] = [116, 104, 86, 92];
const SHARD: [u8; 4] = [206, 222, 220, 190];
/// The lead round the windows.
const LEAD: [u8; 4] = [58, 62, 70, 255];

/// All the sand in view.
pub(super) fn sand(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let near = |b: &Rect| b.2 as f32 >= view.0 && b.3 as f32 >= view.1 && b.0 as f32 <= view.2 && b.1 as f32 <= view.3;
    let blocks: Vec<SandLook> = arena.sand().filter(|s| near(&s.bounds)).collect();
    let alike = |a: SandState| -> HashSet<(usize, usize)> {
        blocks.iter().filter(|s| s.state == a).map(|s| (s.bounds.0, s.bounds.1)).collect()
    };
    let (heaps, glass, windows) = (alike(SandState::Heap), alike(SandState::Glass), alike(SandState::Window));
    for s in &blocks {
        let toss = tosses(s.bounds);
        match s.state {
            SandState::Heap => {
                heap(s, &toss, parts);
                marks(s, 0.6, parts);
                edges(s.bounds, &heaps, 0.5, CREST, parts);
            }
            SandState::Glass => {
                parts.push(sheet(s.bounds, GLASS));
                // Clear while it glows: its color comes as it cools.
                marks(s, 0.62 * (1.0 - s.glows), parts);
                glints(s.bounds, &toss, parts);
                glow(s, parts);
                let ([r, g, b], [r2, g2, b2, a]) = (HOT, RIM);
                let mix = |hot: u8, cold: u8| (cold as f32 + (hot as f32 - cold as f32) * s.glows) as u8;
                edges(s.bounds, &glass, 0.35 + 0.95 * s.glows, [mix(r, r2), mix(g, g2), mix(b, b2), a], parts);
            }
            SandState::Window => {
                parts.push(sheet(s.bounds, GLASS));
                marks(s, 0.62, parts);
                glints(s.bounds, &toss, parts);
                edges(s.bounds, &windows, 0.9, LEAD, parts);
            }
            SandState::Litter => litter(s, &toss, parts),
            // Not there: no lit crest, and one sees a little through it.
            SandState::Mirage => mirage(s, parts),
            SandState::Bare => {}
        }
    }
}

/// Glass that holds a machine by one of its corners: three points over it, and their lit sides.
pub(super) fn clasp((x, y): (f32, f32), (dx, dy): (f32, f32), parts: &mut Vec<Part>) {
    let on = |(a, b): (f32, f32)| (x + a * dx, y + b * dy);
    for [a, b, c] in [
        [(-2.0, -2.0), (4.0, -2.0), (6.5, 5.0)],
        [(-2.0, -2.0), (-2.0, 9.0), (2.5, 2.0)],
        [(-2.0, -2.0), (9.0, -2.0), (2.0, 2.5)],
    ] {
        parts.push(Part { shape: Shape::Fan(vec![on(a), on(b), on(c)]), color: SHARD });
        parts.push(stroke(on(a), on(c), 0.6, RIM));
    }
}

/// Always the same for a block, and nothing like those of its neighbors: from 0 to 1.
fn tosses((left, top, ..): Rect) -> impl Fn(u32) -> f32 {
    let seed = (left as u32).wrapping_mul(0x9E37_79B1) ^ (top as u32).wrapping_mul(0x85EB_CA77);
    move |k| {
        let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
        ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
    }
}

fn sheet((x0, y0, x1, y1): Rect, color: [u8; 4]) -> Part {
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color }
}

/// A line on each side of a block where what it is ends.
fn edges(b: Rect, alike: &HashSet<(usize, usize)>, half: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    let (left, top, right, bottom) = b;
    let side = right - left;
    let (x0, y0, x1, y1) = (left as f32, top as f32, right as f32, bottom as f32);
    for (next, from, to) in [
        (left.checked_sub(side).map(|x| (x, top)), (x0, y0), (x0, y1)),
        (Some((right, top)), (x1, y0), (x1, y1)),
        (top.checked_sub(side).map(|y| (left, y)), (x0, y0), (x1, y0)),
        (Some((left, bottom)), (x0, y1), (x1, y1)),
    ] {
        if next.is_none_or(|n| !alike.contains(&n)) {
            parts.push(stroke(from, to, half, color));
        }
    }
}

fn mirage(s: &SandLook, parts: &mut Vec<Part>) {
    let [r, g, b, _] = HEAP;
    parts.push(sheet(s.bounds, [r, g, b, 150]));
    let (x, y) = (s.bounds.0 as f32, s.bounds.1 as f32);
    // Air that trembles, in place of grain.
    let [r, g, b, _] = CREST;
    parts.push(stroke((x, y + 2.2), (x + 3.0, y + 3.4), 0.25, [r, g, b, 90]));
    parts.push(stroke((x + 3.0, y + 3.4), (x + 6.0, y + 2.2), 0.25, [r, g, b, 90]));
}

fn heap(s: &SandLook, toss: &impl Fn(u32) -> f32, parts: &mut Vec<Part>) {
    let (x0, y0) = (s.bounds.0 as f32, s.bounds.1 as f32);
    parts.push(sheet(s.bounds, HEAP));
    // Ripples the wind left, and grains.
    if toss(1) < 0.3 {
        let y = y0 + 1.2 + 3.6 * toss(2);
        parts.push(stroke((x0 + 0.4, y), (x0 + 5.6, y + 1.6 * toss(3) - 0.8), 0.28, GRAIN));
    }
    for k in 0..2 {
        let at = (x0 + 0.6 + 4.8 * toss(4 + 3 * k), y0 + 0.6 + 4.8 * toss(5 + 3 * k));
        let color = if toss(6 + 3 * k) < 0.55 { GRAIN } else { SPECK };
        parts.push(Part { shape: Shape::Disc(at, 0.42), color });
    }
    // It reddens as it takes the heat in.
    if s.turns > 0.05 {
        let [r, g, b] = HOT;
        parts.push(sheet(s.bounds, [r, g, b, (150.0 * s.turns) as u8]));
    }
}

/// What tells a pane, or the dust it will be made of: one wide bar a block for the red, three thin
/// lines for the blue.
fn marks(s: &SandLook, seen: f32, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds;
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let (level, bars, half): (_, &[f32], _) = match s.dust {
        Dust::Plain => return,
        Dust::Red => (SHOT_LEVELS[2], &[0.5], 1.45),
        Dust::Blue => (SHOT_LEVELS[0], &[1.0 / 6.0, 0.5, 5.0 / 6.0], 0.38),
    };
    let [r, g, b, _] = shot_color(level);
    // A wash of its color, so that it is not only its bars.
    parts.push(sheet(s.bounds, [r, g, b, (60.0 * seen) as u8]));
    for share in bars {
        let x = x0 + share * (x1 - x0);
        parts.push(line((x, y0), (x, y1), 2.0 * half, [r, g, b, (225.0 * seen) as u8]));
    }
}

fn glints((x0, y0, ..): Rect, toss: &impl Fn(u32) -> f32, parts: &mut Vec<Part>) {
    if toss(1) < 0.22 {
        let (x, y) = (x0 as f32 + 0.8 + 1.6 * toss(2), y0 as f32 + 4.6);
        parts.push(stroke((x, y), (x + 2.4, y - 3.6), 0.3, GLINT));
        parts.push(stroke((x + 1.5, y), (x + 3.3, y - 2.7), 0.2, GLINT));
    }
}

/// Hot glass shines, and pales as blue is about to break it.
fn glow(s: &SandLook, parts: &mut Vec<Part>) {
    let [r, g, b] = HOT;
    if s.glows > 0.0 {
        parts.push(sheet(s.bounds, [r, g, b, (20.0 + 60.0 * s.glows) as u8]));
    }
    if s.turns > 0.05 {
        let (x0, y0, x1, y1) = s.bounds;
        let (x, y) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
        let far = 2.8 * s.turns;
        for (dx, dy) in [(1.0, 0.5), (-0.6, 1.0), (-0.9, -0.7)] {
            parts.push(stroke((x, y), (x + far * dx, y + far * dy), 0.25, GLINT));
        }
    }
}

/// Shards on the ground; they go under as it heaps up again.
fn litter(s: &SandLook, toss: &impl Fn(u32) -> f32, parts: &mut Vec<Part>) {
    let (x0, y0) = (s.bounds.0 as f32, s.bounds.1 as f32);
    let [r, g, b, a] = LITTER;
    parts.push(sheet(s.bounds, [r, g, b, a + (120.0 * s.turns) as u8]));
    for k in 0..2 {
        let (x, y) = (x0 + 1.2 + 3.6 * toss(10 + 4 * k), y0 + 1.2 + 3.6 * toss(11 + 4 * k));
        let turn = 6.3 * toss(12 + 4 * k);
        let long = (0.8 + 0.7 * toss(13 + 4 * k)) * (1.0 - 0.7 * s.turns);
        let tip = |by: f32, far: f32| (x + far * long * (turn + by).cos(), y + far * long * (turn + by).sin());
        parts.push(Part { shape: Shape::Fan(vec![tip(0.0, 1.5), tip(2.3, 0.9), tip(-2.3, 0.9)]), color: SHARD });
    }
}

/// The panes that go with a boss: their color, their bars or their lines, their edge.
pub(super) fn panes(arena: &Arena, parts: &mut Vec<Part>) {
    for pane in arena.panes() {
        let [r, g, b, _] = match pane.dust {
            Dust::Plain => GLASS,
            Dust::Red => shot_color(SHOT_LEVELS[2]),
            Dust::Blue => shot_color(SHOT_LEVELS[0]),
        };
        // One bar in so many cells, so wide: three wide ones, or nine thin, for one 40 across.
        let (every, wide) = match pane.dust {
            Dust::Plain => (0, 0),
            Dust::Red => (13, 7),
            Dust::Blue => (4, 2),
        };
        let row = |(x0, x1): (usize, usize), y: usize, color: [u8; 4]| {
            let (x0, x1, y) = (x0 as f32, x1 as f32, y as f32);
            Part { shape: Shape::Fan(vec![(x0, y), (x1, y), (x1, y + 1.0), (x0, y + 1.0)]), color }
        };
        let (first, last) = (pane.runs.iter().map(|r| r.0).min(), pane.runs.iter().map(|r| r.0).max());
        let is_upright = pane.runs.len() > pane.runs.first().map_or(0, |r| r.2 - r.1);
        for &(y, x0, x1) in &pane.runs {
            parts.push(row((x0, x1), y, [r, g, b, if every == 0 { 60 } else { 95 }]));
            if every > 0 && is_upright {
                if (y - first.unwrap_or(y)) % every < wide {
                    parts.push(row((x0, x1), y, [r, g, b, 235]));
                }
            } else if every > 0 {
                for x in (x0..x1).filter(|x| (x - x0) % every < wide) {
                    parts.push(row((x, x + 1), y, [r, g, b, 235]));
                }
            }
            let is_end = Some(y) == first || Some(y) == last;
            if is_end {
                parts.push(row((x0, x1), y, RIM));
            } else {
                parts.push(row((x0, x0 + 1), y, RIM));
                parts.push(row((x1 - 1, x1), y, RIM));
            }
        }
    }
}
