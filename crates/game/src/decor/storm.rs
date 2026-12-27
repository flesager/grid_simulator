// SPDX-License-Identifier: GPL-3.0-or-later
//! The ground lightning runs through: hollow ground, dry or wet, wires, earths, rods, horns and jars;
//! the small spark that shows what a rod is joined to, what crackles before it is struck, and the
//! lightning. All of it is told by what is drawn, whatever its color: cracks and pebbles; ripples that
//! move; a rope between two studs; three bars, each shorter than the last.

use super::ground::cut;
use super::things::{BRONZE, DARK};
use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Lead, LeadLook};
use sim::structure::Rect;
use sim::tuning::{BOLT_LINGERS, SHOT_LEVELS};
use std::collections::HashMap;
use std::f32::consts::TAU;

/// Hollow ground: its bed, its cracks and its pebbles; wet, its bed, its ripples and its edge.
const BED: [u8; 4] = [54, 52, 54, 235];
const CRACK: [u8; 4] = [26, 25, 28, 255];
const PEBBLE: [u8; 4] = [104, 100, 100, 255];
const WET: [u8; 4] = [38, 62, 76, 215];
const RIPPLE: [u8; 4] = [150, 190, 202, 170];
const EDGE: [u8; 4] = [176, 208, 216, 220];
const RIM: [u8; 4] = [116, 112, 112, 255];
/// A wire and its studs.
const ROPE: [u8; 4] = [120, 98, 76, 255];
const STRAND: [u8; 4] = [196, 168, 130, 255];
/// Lightning: neither of the colors of a wave.
const SPARK: [u8; 3] = [244, 246, 255];
/// The small spark leaves the rods every so many ticks, and runs so many ticks a block.
const SPARK_EVERY: u64 = 360;
const SPARK_RUNS: u64 = 5;

fn spark(share: f32) -> [u8; 4] {
    [SPARK[0], SPARK[1], SPARK[2], (255.0 * share.clamp(0.0, 1.0)) as u8]
}

/// All of it in view, but what stands.
pub(super) fn circuits(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let near = |b: &Rect| b.2 as f32 >= view.0 && b.3 as f32 >= view.1 && b.0 as f32 <= view.2 && b.1 as f32 <= view.3;
    let blocks: Vec<LeadLook> = arena.leads().filter(|l| near(&l.bounds)).collect();
    let leads: HashMap<(usize, usize), Lead> = blocks.iter().map(|l| ((l.bounds.0, l.bounds.1), l.lead)).collect();
    for l in &blocks {
        match l.lead {
            Lead::Gutter { wet } => hollow(l, wet, &leads, arena.tick(), parts),
            Lead::Wire => wire(l, parts),
            Lead::Earth => earth(l, &leads, parts),
        }
    }
    for l in &blocks {
        runs(l, arena.tick(), parts);
    }
}

/// The jars, over the wells they are.
pub(super) fn jars(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (at, full) in arena.wells().zip(0..).filter(|(_, k)| arena.is_a_jar(*k)).map(|((w, full), _)| (w.at, full)) {
        if is_near(view, at) {
            jar(at, full, arena.tick(), parts);
        }
    }
}

/// The middle of a block, and half its side.
fn middle_of(b: Rect) -> (Point, f32) {
    (((b.0 + b.2) as f32 / 2.0, (b.1 + b.3) as f32 / 2.0), (b.2 - b.0) as f32 / 2.0)
}

/// Always the same for a block, and nothing like those of its neighbors: from 0 to 1.
fn toss((left, top, ..): Rect, k: u32) -> f32 {
    let seed = (left as u32).wrapping_mul(0x9E37_79B1) ^ (top as u32).wrapping_mul(0x85EB_CA77);
    let h = (seed ^ k.wrapping_mul(0xC2B2_AE3D)).wrapping_mul(0x27D4_EB2F);
    ((h ^ (h >> 15)) & 0xffff) as f32 / 65536.0
}

fn sheet(b: Rect, color: [u8; 4]) -> Part {
    let (x0, y0, x1, y1) = (b.0 as f32, b.1 as f32, b.2 as f32, b.3 as f32);
    Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color }
}

fn hollow(l: &LeadLook, wet: bool, leads: &HashMap<(usize, usize), Lead>, tick: u64, parts: &mut Vec<Part>) {
    let b = l.bounds;
    let (x, y) = (b.0 as f32, b.1 as f32);
    let ((cx, cy), half) = middle_of(b);
    if wet {
        parts.push(sheet(b, WET));
        // It pales as it dries.
        if l.turns > 0.05 {
            parts.push(sheet(b, [BED[0], BED[1], BED[2], (200.0 * l.turns) as u8]));
        }
        // One ripple that goes along from block to block.
        let phase = |x: f32, y: f32| 0.55 * x + 0.35 * y - 0.05 * tick as f32;
        for row in [1.6, 4.4] {
            let at = |dx: f32| (x + dx, y + row + 0.75 * phase(x + dx, 3.0 * (y + row)).sin());
            for k in 0..3 {
                parts.push(stroke(at(2.0 * k as f32), at(2.0 * k as f32 + 2.0), 0.32, RIPPLE));
            }
        }
    } else {
        parts.push(sheet(b, BED));
        for k in 0..3 {
            let at = (x + 0.9 + 4.2 * toss(b, 2 * k), y + 0.9 + 4.2 * toss(b, 2 * k + 1));
            parts.push(Part { shape: Shape::Disc(at, 0.45 + 0.35 * toss(b, 20 + k)), color: PEBBLE });
        }
        let on = |k: u32| (x + 6.0 * toss(b, k), y + 6.0 * toss(b, k + 1));
        let through = (cx + 2.0 * toss(b, 9) - 1.0, cy + 2.0 * toss(b, 10) - 1.0);
        parts.push(stroke(on(11), through, 0.3, CRACK));
        parts.push(stroke(through, on(13), 0.3, CRACK));
        // Drops, more and more of them.
        if l.turns > 0.05 {
            parts
                .push(Part { shape: Shape::Disc((cx, cy), 0.6 + 2.6 * l.turns), color: [WET[0], WET[1], WET[2], 230] });
        }
    }
    // The stone it is cut in, where it ends; and the edge of the water, where it does.
    let side = b.2 - b.0;
    for (k, (dx, dy)) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)].into_iter().enumerate() {
        let next = match k {
            0 => b.0.checked_sub(side).map(|x| (x, b.1)),
            1 => Some((b.0 + side, b.1)),
            2 => b.1.checked_sub(side).map(|y| (b.0, y)),
            _ => Some((b.0, b.1 + side)),
        };
        let next = next.and_then(|n| leads.get(&n));
        let (from, to) =
            ((cx + half * (dx - dy), cy + half * (dy + dx)), (cx + half * (dx + dy), cy + half * (dy - dx)));
        match next {
            None => parts.push(stroke(from, to, 0.5, if wet { EDGE } else { RIM })),
            Some(Lead::Gutter { wet: false }) if wet => parts.push(stroke(from, to, 0.35, EDGE)),
            _ => {}
        }
    }
}

/// A twisted rope that goes to each side it is joined to; a stud where it starts, turns or parts.
fn wire(l: &LeadLook, parts: &mut Vec<Part>) {
    let ((x, y), half) = middle_of(l.bounds);
    let ways = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];
    let joined: Vec<(f32, f32)> = ways.into_iter().zip(l.links).filter(|w| w.1).map(|w| w.0).collect();
    for &(dx, dy) in &joined {
        parts.push(stroke((x, y), (x + half * dx, y + half * dy), 1.25, DARK));
    }
    for &(dx, dy) in &joined {
        parts.push(stroke((x, y), (x + half * dx, y + half * dy), 0.85, ROPE));
        for k in 0..2 {
            let far = half * (0.25 + 0.5 * k as f32);
            let (px, py) = (x + far * dx, y + far * dy);
            let (ax, ay) = (0.75 * dy + 0.5 * dx, 0.75 * dx + 0.5 * dy);
            parts.push(stroke((px - ax, py - ay), (px + ax, py + ay), 0.22, STRAND));
        }
    }
    let straight = joined.len() == 2 && joined[0].0 + joined[1].0 == 0.0 && joined[0].1 + joined[1].1 == 0.0;
    if !straight {
        parts.push(Part { shape: Shape::Disc((x, y), 1.9), color: DARK });
        parts.push(Part { shape: Shape::Disc((x, y), 1.4), color: BRONZE });
        parts.push(Part { shape: Shape::Disc((x - 0.3, y - 0.4), 0.5), color: STRAND });
    }
}

/// A stake, and under it three bars, each shorter: drawn once for all the blocks of one.
fn earth(l: &LeadLook, leads: &HashMap<(usize, usize), Lead>, parts: &mut Vec<Part>) {
    let b = l.bounds;
    let side = b.2 - b.0;
    let is_one = |x: usize, y: usize| leads.get(&(x, y)) == Some(&Lead::Earth);
    if (b.0 >= side && is_one(b.0 - side, b.1)) || (b.1 >= side && is_one(b.0, b.1 - side)) {
        return;
    }
    let count = |way: (usize, usize)| (0..8).take_while(|k| is_one(b.0 + k * way.0, b.1 + k * way.1)).count().max(1);
    let (wide, high) = ((count((side, 0)) * side) as f32, (count((0, side)) * side) as f32);
    let (x0, y0) = (b.0 as f32, b.1 as f32);
    let (x, y, half) = (x0 + wide / 2.0, y0 + high / 2.0, wide.min(high) / 2.0);
    let pit = vec![(x0, y0), (x0 + wide, y0), (x0 + wide, y0 + high), (x0, y0 + high)];
    parts.push(Part { shape: Shape::Fan(pit), color: [30, 28, 32, 235] });
    let light = [214, 212, 206, 255];
    parts.push(stroke((x, y - 0.9 * half), (x, y - 0.05 * half), 0.09 * half + 0.35, light));
    for (k, long) in [0.86, 0.56, 0.24].into_iter().enumerate() {
        let down = y + half * (0.0 + 0.36 * k as f32);
        parts.push(stroke((x - long * half, down), (x + long * half, down), 0.06 * half + 0.35, light));
    }
}

/// The small spark, what crackles, and the lightning, over a block.
fn runs(l: &LeadLook, tick: u64, parts: &mut Vec<Part>) {
    let ((x, y), half) = middle_of(l.bounds);
    let jump = |k: u64, every: u64| {
        let of_the_block =
            (l.bounds.0 as u64).wrapping_mul(0x9E37_79B9) ^ (l.bounds.1 as u64).wrapping_mul(0x85EB_CA77);
        let h = (of_the_block ^ (tick / every).wrapping_mul(0xC2B2_AE3D) ^ k.wrapping_mul(0x1656_67B1))
            .wrapping_mul(0x27D4_EB2F);
        (((h >> 15) ^ (h >> 27)) & 0xff) as f32 / 127.5 - 1.0
    };
    let ways = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];
    let sides = || ways.into_iter().zip(l.links).filter(|w| w.1).map(|w| w.0);
    if let Some(ago) = l.struck {
        let left = 1.0 - ago as f32 / BOLT_LINGERS as f32;
        let knot = (x + 1.6 * jump(1, 6), y + 1.6 * jump(2, 6));
        for (dx, dy) in sides() {
            let end = (x + half * dx, y + half * dy);
            parts.push(stroke(knot, end, 1.7 * left + 0.3, spark(0.3 * left)));
            parts.push(stroke(knot, end, 0.55 * left + 0.15, spark(left)));
        }
        return;
    }
    if let Some(near) = l.crackles {
        // Three short sparks that jump from place to place, more and more of them seen.
        for k in 0..3 {
            if jump(10 + k, 9) > 1.3 * near {
                continue;
            }
            let from = (x + 2.7 * jump(20 + k, 9), y + 2.7 * jump(30 + k, 9));
            let to = (from.0 + 2.6 * jump(40 + k, 9), from.1 + 2.6 * jump(50 + k, 9));
            let on = (to.0 + 1.9 * jump(60 + k, 9), to.1 + 1.9 * jump(70 + k, 9));
            parts.push(stroke(from, to, 0.3 + 0.2 * near, spark(0.55 + 0.45 * near)));
            parts.push(stroke(to, on, 0.3, spark(0.4 + 0.5 * near)));
        }
        return;
    }
    if let Some(far) = l.far {
        let since = (tick % SPARK_EVERY) as f32 - (far as u64 * SPARK_RUNS) as f32;
        let share = 1.0 - (since / 26.0 - 0.3).abs() / 0.7;
        if since > 0.0 && share > 0.0 {
            parts.push(Part { shape: Shape::Disc((x, y), 1.5), color: spark(0.3 * share) });
            parts.push(Part { shape: Shape::Disc((x, y), 0.8), color: spark(0.9 * share) });
        }
    }
}

/// The rods, and the horns: over the walls.
pub(super) fn masts(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (body, near, struck) in arena.rods() {
        let s = &arena.structures()[body];
        if is_near(view, s.center()) {
            rod(s.center(), s.charge(), near, struck, arena.tick(), parts);
        }
    }
    for (body, color) in arena.horns() {
        let s = &arena.structures()[body];
        if is_near(view, s.center()) {
            horn(s.center(), color, arena.tick(), parts);
        }
    }
}

/// A foot of stone, a ball of copper on three rings, and a star of points: seen from above. Around it,
/// a circle that fills as both keys are held on it, then closes in as the lightning comes.
fn rod((x, y): Point, called: f32, near: Option<f32>, struck: Option<u64>, tick: u64, parts: &mut Vec<Part>) {
    let block = |half: f32, color| Part {
        shape: Shape::Fan(vec![(x - half, y - half), (x + half, y - half), (x + half, y + half), (x - half, y + half)]),
        color,
    };
    parts.push(block(6.0, DARK));
    parts.push(block(5.2, [72, 74, 82, 255]));
    for k in 0..8 {
        let (sin, cos) = (TAU * k as f32 / 8.0).sin_cos();
        let far = if k % 2 == 0 { 7.4 } else { 5.4 };
        parts.push(stroke((x, y), (x + far * cos, y + far * sin), 0.55, STRAND));
    }
    parts.push(Part { shape: Shape::Disc((x, y), 3.6), color: DARK });
    parts.push(Part { shape: Shape::Disc((x, y), 3.0), color: BRONZE });
    parts.push(Part { shape: Shape::Disc((x - 0.7, y - 0.8), 1.0), color: [236, 214, 176, 255] });
    if let Some(ago) = struck {
        // Down on it, from above the picture: one crooked line, that fades.
        let left = 1.0 - ago as f32 / BOLT_LINGERS as f32;
        let mut from = (x, y);
        for k in 0..7 {
            let aside = ((ago / 9 + 3 * k as u64) as f32 * 0.618_034).fract() - 0.5;
            let to = (x + 26.0 * aside * (k as f32 + 1.0) / 7.0 + 5.0 * (k as f32 + 1.0), y - 17.0 * (k as f32 + 1.0));
            parts.push(stroke(from, to, 2.6 * left, spark(0.25 * left)));
            parts.push(stroke(from, to, 0.9 * left, spark(left)));
            from = to;
        }
        return;
    }
    if let Some(near) = near {
        let radius = 9.0 + 26.0 * (1.0 - near);
        arc((x, y), radius, (0.0, TAU), 0.5 + 0.5 * near, spark(0.35 + 0.6 * near), parts);
        for k in 0..4 {
            let turn = TAU * (k as f32 / 4.0 + ((tick / 8 + k) as f32 * 0.618_034).fract());
            let (sin, cos) = turn.sin_cos();
            parts.push(stroke((x + 4.0 * cos, y + 4.0 * sin), (x + 9.5 * cos, y + 9.5 * sin), 0.4, spark(near)));
        }
    } else if called > 0.02 {
        arc((x, y), 9.5, (-TAU / 4.0, -TAU / 4.0 + TAU * called.min(1.0)), 0.8, spark(0.9), parts);
    }
}

/// A horn on its foot, its bell up, its ring as wide as the waves it sings: one wide band for a red
/// one, three thin ones for a blue one.
fn horn(at: Point, color: f32, tick: u64, parts: &mut Vec<Part>) {
    let [r, g, b, _] = shot_color(color);
    parts.push(Part { shape: Shape::Disc(at, 6.2), color: DARK });
    parts.push(Part { shape: Shape::Disc(at, 5.6), color: BRONZE });
    parts.push(Part { shape: Shape::Disc(at, 4.6), color: DARK });
    if color == SHOT_LEVELS[0] {
        for radius in [4.0, 2.8, 1.6] {
            arc(at, radius, (0.0, TAU), 0.32, [r, g, b, 255], parts);
        }
    } else {
        arc(at, 2.8, (0.0, TAU), 1.2, [r, g, b, 255], parts);
    }
    let beat = 0.5 + 0.5 * (0.03 * tick as f32).sin();
    arc(at, 7.2 + 0.8 * beat, (0.0, TAU), 0.3, cut(0.5), parts);
}

/// A jar: a round of glass with a stopper, empty or full of violet sparks. What it holds is drawn as
/// for a well.
fn jar(at: Point, full: f32, tick: u64, parts: &mut Vec<Part>) {
    let glass = [196, 216, 222, 200];
    for k in 0..12 {
        let turn = TAU * k as f32 / 12.0;
        let on = |far: f32| (at.0 + far * turn.cos(), at.1 + far * turn.sin());
        parts.push(stroke(on(13.0), on(15.2), 0.8, BRONZE));
    }
    arc(at, 12.6, (0.0, TAU), 0.7, glass, parts);
    arc(at, 10.4, (-2.4, -1.5), 0.5, glass, parts);
    parts.push(Part { shape: Shape::Disc(at, 2.4), color: BRONZE });
    parts.push(Part { shape: Shape::Disc(at, 1.2), color: DARK });
    if full >= 1.0 {
        for k in 0..5 {
            let turn = TAU * (k as f32 / 5.0 + 0.004 * tick as f32);
            let bend = turn + 0.5 * (((tick / 9 + k) as f32 * 0.618_034).fract() - 0.5);
            let on = |far: f32, turn: f32| (at.0 + far * turn.cos(), at.1 + far * turn.sin());
            parts.push(stroke(on(2.6, turn), on(6.5, bend), 0.35, spark(0.9)));
            parts.push(stroke(on(6.5, bend), on(11.0, turn), 0.3, spark(0.7)));
        }
    }
}
