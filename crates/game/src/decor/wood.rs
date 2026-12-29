// SPDX-License-Identifier: GPL-3.0-or-later
//! The wood at night: what is only there when it is called, and the fireflies that sit where it
//! would be, never moving: four for a trunk, three for a log, two for a mirror; the lantern and its
//! light; hollow trees, that hum; those that knock, and count. Dashes always mean: not there.

use super::things::DARK;
use crate::hud::PLAYER;
use crate::night;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, ForgottenKind, ForgottenLook, Knocking, Sign};
use sim::structure::{Rect, middle, rects_overlap};
use sim::tuning::{WOOD_LIGHT, WOOD_STAYS};
use std::f32::consts::TAU;

const BARK: [u8; 3] = [74, 66, 62];
const HEARTWOOD: [u8; 3] = [118, 108, 98];
/// The pale rim all that is there has here, and the light of fireflies.
const RIM: [u8; 3] = [206, 206, 194];
const BANK: [u8; 3] = [120, 142, 158];
const FIREFLY: [u8; 3] = [236, 238, 214];
/// The flame of the lantern, pale, and its light on the ground.
const LIGHT: [u8; 3] = [240, 232, 208];
/// For how many ticks before it goes a thing is but an outline.
const GOING: f32 = 126.0;

fn block(a: Point, b: Point, color: [u8; 4]) -> Part {
    Part { shape: Shape::Fan(vec![a, (b.0, a.1), b, (a.0, b.1)]), color }
}

fn disc(at: Point, radius: f32, color: [u8; 4]) -> Part {
    Part { shape: Shape::Disc(at, radius), color }
}

fn with_light([r, g, b]: [u8; 3], light: f32) -> [u8; 4] {
    [r, g, b, (255.0 * light.clamp(0.0, 1.0)) as u8]
}

fn corners((x0, y0, x1, y1): Rect, inside: f32) -> [Point; 4] {
    let (x0, y0, x1, y1) = (x0 as f32 + inside, y0 as f32 + inside, x1 as f32 - inside, y1 as f32 - inside);
    [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn frame(r: Rect, inside: f32, half: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    let c = corners(r, inside);
    parts.extend((0..4).map(|k| stroke(c[k], c[(k + 1) % 4], half, color)));
}

/// On the ground, under the night: the light of the lantern.
pub(super) fn floor(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for lamp in arena.hand_lamps().filter(|l| is_near(view, l.at)) {
        parts.push(disc(lamp.at, WOOD_LIGHT, with_light(LIGHT, 0.07)));
        parts.push(disc(lamp.at, 0.6 * WOOD_LIGHT, with_light(LIGHT, 0.05)));
    }
}

fn is_near_box(arena: &Arena, f: &ForgottenLook, view: View) -> bool {
    is_near(view, middle(arena.structures()[f.body].bounds()))
}

/// How full a thing still is, by the share of its time that is left.
fn full(left: f32) -> f32 {
    (left * WOOD_STAYS as f32 / GOING).min(1.0)
}

/// Whether that structure is one of them: drawn here, not as a plain wall.
pub(super) fn is_forgotten(arena: &Arena, i: usize) -> bool {
    arena.forgotten().any(|f| f.body == i && f.kind == ForgottenKind::Trunk) || arena.knockers().any(|k| k.0.body == i)
}

/// Over the night: whatever it is, one always sees it.
pub(super) fn things(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    banks(arena, view, parts);
    for f in arena.forgotten().filter(|f| is_near_box(arena, f, view)) {
        let at = arena.structures()[f.body].bounds();
        match (f.left, f.kind) {
            (None, kind) => fireflies(at, kind, arena.tick(), parts),
            (Some(left), ForgottenKind::Trunk) => trunk(at, full(left), parts),
            (Some(left), ForgottenKind::Log) => log(at, full(left), parts),
            // Drawn as any other is: only its rim goes on.
            (Some(left), ForgottenKind::Mirror) => frame(at, 0.4, 0.4, with_light(RIM, 0.4 + 0.5 * full(left)), parts),
        }
    }
    for (body, hums) in arena.hollows() {
        let s = &arena.structures()[body];
        if is_near(view, s.center()) {
            hollow(s.bounds(), hums, arena.tick(), parts);
        }
    }
    for (tree, does, (knocks, now)) in arena.knockers() {
        let at = arena.structures()[tree.body].bounds();
        if is_near(view, middle(at)) {
            knocker(at, tree.times, does, (knocks, now), parts);
        }
    }
    for lamp in arena.hand_lamps() {
        if is_near(view, lamp.hook) {
            hook(lamp.hook, parts);
        }
        if is_near(view, lamp.at) {
            arc(lamp.at, WOOD_LIGHT, (0.0, TAU), 0.35, with_light(LIGHT, 0.45), parts);
            // In hand, it hangs beside her.
            let at = if lamp.in_hand { (lamp.at.0 + 6.0, lamp.at.1 + 4.0) } else { lamp.at };
            lantern(at, arena.tick(), parts);
        }
    }
}

/// The banks of the brooks, faint: what stops the ship shows, however dark it is.
fn banks(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let by_night = |r: Rect| arena.nights().iter().any(|&n| rects_overlap(n, r));
    let brooks = arena.structures().iter().enumerate().filter(|(_, s)| s.is_ditch() && !s.is_broken());
    // Where a log would be is told by its fireflies.
    let is_other = |i: usize| arena.hollows().any(|h| h.0 == i) || arena.forgotten().any(|f| f.body == i);
    for (_, s) in brooks.filter(|&(i, s)| by_night(s.bounds()) && !is_other(i)) {
        let (x0, y0, ..) = s.bounds();
        let on = |p: (usize, usize)| ((x0 + p.0) as f32, (y0 + p.1) as f32);
        for edge in s.shape().outline() {
            let (from, to) = (on(edge.from), on(edge.to));
            if is_near(view, from) || is_near(view, to) {
                parts.push(stroke(from, to, 0.35, with_light(BANK, 0.4)));
            }
        }
    }
}

/// Not there: fireflies that sit where it would be; its shape in dashes, if one asked for outlines.
fn fireflies(at: Rect, kind: ForgottenKind, tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = (at.0 as f32, at.1 as f32, at.2 as f32, at.3 as f32);
    let ((x, y), (w, h)) = (middle(at), (x1 - x0, y1 - y0));
    let sit: Vec<Point> = match kind {
        ForgottenKind::Trunk => corners(at, 2.0).into(),
        ForgottenKind::Log if w >= h => vec![(x0 + 4.0, y), (x, y), (x1 - 4.0, y)],
        ForgottenKind::Log => vec![(x, y0 + 4.0), (x, y), (x, y1 - 4.0)],
        ForgottenKind::Mirror => vec![(x0 + 2.0, y0 + 2.0), (x1 - 2.0, y1 - 2.0)],
    };
    if night::outlines() {
        dashes(at, parts);
    }
    for (k, at) in sit.into_iter().enumerate() {
        // They breathe, slowly: nothing twinkles here.
        let breath = 0.82 + 0.18 * (0.012 * tick as f32 + 2.1 * k as f32).sin();
        parts.push(disc(at, 3.2, with_light(FIREFLY, 0.10 * breath)));
        parts.push(disc(at, 1.9, with_light(FIREFLY, 0.22 * breath)));
        parts.push(disc(at, 0.85, with_light(FIREFLY, 0.95 * breath)));
    }
}

fn dashes(at: Rect, parts: &mut Vec<Part>) {
    let c = corners(at, 0.5);
    for k in 0..4 {
        let (a, b) = (c[k], c[(k + 1) % 4]);
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        let count = (long / 6.0).round().max(1.0);
        let on = |t: f32| (a.0 + (b.0 - a.0) * t / count, a.1 + (b.1 - a.1) * t / count);
        parts.extend(
            (0..count as usize).map(|n| stroke(on(n as f32 + 0.2), on(n as f32 + 0.8), 0.3, with_light(RIM, 0.45))),
        );
    }
}

/// Seen from above: bark round it, rings in it; a hedge is a row of them.
fn trunk(at: Rect, full: f32, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = (at.0 as f32, at.1 as f32, at.2 as f32, at.3 as f32);
    parts.push(block((x0, y0), (x1, y1), DARK));
    let (w, h) = (x1 - x0, y1 - y0);
    let (long, wide) = (w.max(h), w.min(h));
    let count = (long / wide).round().max(1.0);
    let step = long / count;
    for k in 0..count as usize {
        let along = (k as f32 + 0.5) * step;
        let c = if w >= h { (x0 + along, y0 + wide / 2.0) } else { (x0 + wide / 2.0, y0 + along) };
        let r = 0.48 * step.min(wide);
        parts.push(disc(c, r, with_light(BARK, full)));
        parts.push(disc(c, 0.8 * r, with_light(HEARTWOOD, 0.75 * full)));
        for (n, ring) in [0.6, 0.38, 0.16].into_iter().enumerate() {
            if ring * r > 0.8 {
                let turn = 0.7 * (k + n) as f32;
                arc(c, ring * r, (turn, turn + 0.86 * TAU), 0.3, with_light(BARK, full), parts);
            }
        }
    }
    frame(at, 0.6, 0.6, with_light(RIM, 0.95), parts);
}

/// Over the brook: a trunk that lies, its bark in long lines, sawn at both ends.
fn log(at: Rect, full: f32, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = (at.0 as f32, at.1 as f32, at.2 as f32, at.3 as f32);
    parts.push(block((x0, y0), (x1, y1), with_light(BARK, 0.35 + 0.65 * full)));
    let lies = x1 - x0 >= y1 - y0;
    let (long, wide) = if lies { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
    let on = |a: f32, b: f32| if lies { (x0 + a, y0 + b) } else { (x0 + b, y0 + a) };
    let lines = (wide / 5.0) as usize;
    for k in 1..=lines {
        let b = wide * k as f32 / (lines + 1) as f32;
        let from = 3.0 + 5.0 * (k % 3) as f32;
        parts.push(stroke(
            on(from, b),
            on(long - 9.0 + 2.0 * (k % 2) as f32, b),
            0.35,
            with_light(HEARTWOOD, 0.8 * full),
        ));
    }
    frame(at, 0.5, 0.5, with_light(RIM, 0.9), parts);
}

/// A stump with a hole in it, black; as it hums, rings go out from it, nearer and nearer to its call.
fn hollow(at: Rect, hums: Option<f32>, tick: u64, parts: &mut Vec<Part>) {
    let (x, y) = middle(at);
    let r = 0.5 * (at.2 - at.0).min(at.3 - at.1) as f32;
    let shake = hums.map_or(0.0, |near| near * (0.9 * tick as f32).sin() * 0.7);
    let c = (x + shake, y);
    for k in 0..8 {
        // Its roots.
        let angle = TAU * (k as f32 + 0.3) / 8.0;
        let to = |far: f32| (c.0 + far * angle.cos(), c.1 + far * angle.sin());
        parts.push(stroke(to(0.7 * r), to(1.12 * r), 1.1, with_light(BARK, 1.0)));
    }
    parts.push(disc(c, r, DARK));
    parts.push(disc(c, r - 0.8, with_light(BARK, 1.0)));
    arc(c, r - 0.6, (0.0, TAU), 0.5, with_light(RIM, 0.9), parts);
    parts.push(disc(c, 0.56 * r, [4, 4, 7, 255]));
    arc(c, 0.56 * r, (0.0, TAU), 0.35, with_light(HEARTWOOD, 1.0), parts);
    if let Some(near) = hums {
        for k in 0..3 {
            let out = (near * 3.0 + k as f32 / 3.0).fract();
            arc(c, 0.5 * r * out, (0.0, TAU), 0.4, with_light(PALE, (1.0 - out) * (0.4 + 0.6 * near)), parts);
        }
    }
}
const PALE: [u8; 3] = [PLAYER[0], PLAYER[1], PLAYER[2]];

/// A thick trunk with a dent where it knocks; on its bark, a mark for each knock, lit once it made it,
/// and a ring round each that was heard back.
fn knocker(at: Rect, times: u32, does: Knocking, (knocks, now): (u32, bool), parts: &mut Vec<Part>) {
    trunk(at, 1.0, parts);
    let (x, y) = middle(at);
    let half = 0.3 * (at.2 - at.0).min(at.3 - at.1) as f32;
    parts.push(disc((x, y), half + 1.0, DARK));
    parts.push(disc((x, y), half, with_light(if now { PALE } else { HEARTWOOD }, 1.0)));
    let heard = match does {
        Knocking::Listens { heard } => heard,
        Knocking::Heard => times,
        _ => 0,
    };
    let top = at.1 as f32 - 6.0;
    for k in 0..times {
        let c = (x + (k as f32 - (times as f32 - 1.0) / 2.0) * 7.0, top);
        parts.push(disc(c, 2.9, DARK));
        parts.push(disc(c, 2.1, with_light(PALE, if k < knocks { 1.0 } else { 0.22 })));
        if k < heard {
            arc(c, 3.6, (0.0, TAU), 0.55, PLAYER, parts);
        }
    }
}

/// On a door that waits for a tree to be answered: as many dots as it knocks.
pub(super) fn on_a_door(at: Rect, signs: &[(Sign, bool)], parts: &mut Vec<Part>) {
    let asked =
        signs.iter().filter_map(|&(s, done)| if let Sign::Knocks { times } = s { Some((times, done)) } else { None });
    let ((x, y), lies) = (middle(at), at.2 - at.0 > at.3 - at.1);
    for (times, done) in asked {
        for k in 0..times {
            let off = (k as f32 - (times as f32 - 1.0) / 2.0) * 6.0;
            let c = if lies { (x + off, y) } else { (x, y + off) };
            parts.push(disc(c, 2.6, DARK));
            parts.push(disc(c, 1.9, with_light(PALE, if done { 1.0 } else { 0.55 })));
        }
    }
}

fn hook((x, y): Point, parts: &mut Vec<Part>) {
    for (half, color) in [(1.3, DARK), (0.7, with_light(HEARTWOOD, 1.0))] {
        parts.push(stroke((x, y - 11.0), (x + 7.0, y - 11.0), half, color));
        parts.push(stroke((x + 7.0, y - 11.0), (x + 7.0, y + 6.0), half, color));
        parts.push(stroke((x, y - 11.0), (x, y - 8.0), half, color));
    }
}

/// Four panes round a flame that never flickers much.
fn lantern((x, y): Point, tick: u64, parts: &mut Vec<Part>) {
    let breath = 0.9 + 0.1 * (0.03 * tick as f32).sin();
    parts.push(disc((x, y), 9.0, with_light(LIGHT, 0.10 * breath)));
    parts.push(block((x - 4.4, y - 5.4), (x + 4.4, y + 5.8), DARK));
    parts.push(block((x - 3.4, y - 3.6), (x + 3.4, y + 4.0), with_light(LIGHT, 0.55 + 0.25 * breath)));
    parts.push(disc((x, y + 0.6), 1.7, with_light([255, 252, 240], breath)));
    for side in [-3.6, 0.0, 3.6] {
        parts.push(stroke((x + side, y - 3.6), (x + side, y + 4.0), 0.35, [40, 38, 44, 255]));
    }
    parts.push(block((x - 4.0, y - 5.2), (x + 4.0, y - 3.6), with_light(RIM, 0.9)));
    parts.push(block((x - 4.0, y + 4.0), (x + 4.0, y + 5.4), with_light(RIM, 0.9)));
    arc((x, y - 6.2), 1.8, (0.5 * TAU, TAU), 0.4, with_light(RIM, 0.9), parts);
}
