// SPDX-License-Identifier: GPL-3.0-or-later
//! What the works are made of: cranes, their stones and their pads, chimes lit in turn,
//! hammers, new basalt, listening posts.

use super::ground::{cut, dashes};
use super::things::{BRONZE, DARK, wave, waves_of};
use crate::colors::shot_color;
use crate::hud::{PLAYER, WARNING};
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Chime, Hearing, Heat, Load};
use sim::structure::{Rect, Structure};
use sim::tuning::SHOT_LEVELS;
use sim::tuning::{CRANE_FALLS, CRANE_STANDS, CRANE_STONE, SPARROWS_TIGHT, SPARROWS_WIDE};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Half as wide as the stone of a crane is.
const STONE: f32 = CRANE_STONE as f32 / 2.0;
const ROCK: [u8; 4] = [104, 97, 90, 255];
const IRON: [u8; 4] = [66, 62, 58, 255];
const ROCK_LIT: [u8; 4] = [150, 141, 130, 255];
/// The last part of its fall, when one sees the stone itself, as a share.
const SEEN_FALLING: f32 = 0.3;

/// The pads, cut in the ground: the ring a stone would fill, four marks that point at it.
/// Once set, the ring is full and shines.
pub(super) fn pads(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (crane, _, set) in arena.cranes() {
        for (&(pad, _), &set) in crane.pads.iter().zip(set) {
            let (left, top, right, bottom) = edges(pad);
            let at = ((left + right) / 2.0, (top + bottom) / 2.0);
            if !is_near(view, at) {
                continue;
            }
            let beat = 0.5 + 0.5 * (arena.tick() as f32 * 0.05).sin();
            let half = (right - left) / 2.0;
            let color = if set { PLAYER } else { cut(0.6 + 0.3 * beat) };
            for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = (at.0 + sx * (half - 0.6), at.1 + sy * (half - 0.6));
                parts.push(stroke(corner, (corner.0 - sx * 5.0, corner.1), 0.6, color));
                parts.push(stroke(corner, (corner.0, corner.1 - sy * 5.0), 0.6, color));
            }
            if set {
                parts.push(Part { shape: Shape::Disc(at, STONE), color: BRONZE });
                arc(at, STONE + 1.0, (0.0, TAU), 0.7, PLAYER, parts);
                continue;
            }
            parts.push(Part { shape: Shape::Disc(at, STONE), color: [4, 4, 8, 150] });
            arc(at, STONE, (0.0, TAU), 0.5, color, parts);
            for k in 0..4 {
                let (sin, cos) = (FRAC_PI_2 * k as f32).sin_cos();
                let on = |far: f32, aside: f32| (at.0 + far * cos - aside * sin, at.1 + far * sin + aside * cos);
                let tip = half - 0.8 - 1.2 * beat;
                let mark = vec![on(tip - 2.4, 0.0), on(tip, -1.9), on(tip, 1.9)];
                parts.push(Part { shape: Shape::Fan(mark), color });
            }
        }
    }
}

/// The shadow of a claw that follows, that shuts as it stops over someone; the stone that
/// falls from it, then the one that stands there.
pub(super) fn cranes(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (crane, load, _) in arena.cranes() {
        match load {
            Load::Away => {}
            Load::Follows { at, .. } if is_near(view, at) => claw(at, 0.0, [235, 235, 240, 150], parts),
            Load::Falls { at, lands } if is_near(view, at) => {
                let left = lands.saturating_sub(arena.tick()) as f32 / CRANE_FALLS as f32;
                let [r, g, b, _] = WARNING;
                parts.push(Part { shape: Shape::Disc(at, STONE * (1.0 - left)), color: [r, g, b, 90] });
                arc(at, STONE, (0.0, TAU), 0.7, WARNING, parts);
                claw(at, 1.0 - left, WARNING, parts);
                if left < SEEN_FALLING {
                    // Nearer to the eye than the ground is.
                    let high = left / SEEN_FALLING;
                    let light = (255.0 * (1.0 - 0.7 * high)) as u8;
                    let color = [ROCK[0], ROCK[1], ROCK[2], light];
                    parts.push(Part { shape: Shape::Disc(at, STONE * (1.0 + 1.3 * high)), color });
                }
            }
            Load::Stands { until } => {
                let stone = &arena.structures()[crane.stone];
                if is_near(view, stone.center()) {
                    standing(stone, until.saturating_sub(arena.tick()), parts);
                }
            }
            _ => {}
        }
    }
}

/// Its shadow: a hub, three fingers round it, that close by this share.
fn claw(at: Point, shut: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    parts.push(Part { shape: Shape::Disc(at, STONE + 1.0), color: [0, 0, 0, 110] });
    for k in 0..3 {
        let (sin, cos) = (TAU * k as f32 / 3.0 - FRAC_PI_2).sin_cos();
        let on = |far: f32, aside: f32| (at.0 + far * cos - aside * sin, at.1 + far * sin + aside * cos);
        let out = STONE + 5.0 - 3.0 * shut;
        for points in [[on(3.0, 0.0), on(out, 2.2)], [on(out, 2.2), on(out - 2.0, -2.8 - 2.0 * shut)]] {
            parts.push(stroke(points[0], points[1], 1.5, [0, 0, 0, 120]));
            parts.push(stroke(points[0], points[1], 0.7, color));
        }
    }
    parts.push(Part { shape: Shape::Disc(at, 2.2), color });
}

/// A round stone, cracked more and more as its time goes, that shakes at the end of it.
fn standing(stone: &Structure, left: u64, parts: &mut Vec<Part>) {
    let (x, y) = stone.center();
    let worn = 1.0 - left as f32 / CRANE_STANDS as f32;
    let shakes = if left < 120 { 0.7 * (left as f32 * 1.1).sin() } else { 0.0 };
    let at = (x + shakes, y);
    let disc = |at: Point, radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
    parts.push(disc(at, STONE + 0.8, DARK));
    parts.push(disc(at, STONE - 0.2, ROCK));
    parts.push(disc((at.0 - 1.2, at.1 - 1.4), STONE - 2.4, ROCK_LIT));
    parts.push(disc((at.0 - 0.4, at.1 - 0.4), STONE - 2.9, ROCK));
    for k in 0..5 {
        // From its edge inward, one after the other.
        let deep = (5.0 * worn - k as f32).clamp(0.0, 1.0);
        if deep > 0.0 {
            let angle = 0.7 + TAU * (k * 2 % 5) as f32 / 5.0;
            let on = |far: f32, off: f32| (at.0 + far * (angle + off).cos(), at.1 + far * (angle + off).sin());
            let (from, bend, to) =
                (on(STONE - 0.6, 0.0), on(STONE - 0.6 - 2.6 * deep, 0.35), on(6.0 - 5.0 * deep, 0.0));
            parts.push(stroke(from, bend, 0.5, DARK));
            parts.push(stroke(bend, to, 0.4, DARK));
        }
    }
}

/// Over the triggers that are lit in turn: a veil on those that hear nothing, a frame that
/// closes round the next one, and for the one that is lit, a halo and the time it has left.
pub(super) fn chimes(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (i, how) in arena.chimes() {
        let s = &arena.structures()[i];
        let Some(trigger) = s.as_trigger().filter(|_| is_near(view, s.center())) else { continue };
        let [r, g, b, _] = shot_color(trigger.color);
        let (left, top, right, bottom) = edges(s.bounds());
        let frame = |out: f32| {
            [(left - out, top - out), (right + out, top - out), (right + out, bottom + out), (left - out, bottom + out)]
        };
        let mut around = |out: f32, half: f32, color| {
            let c = frame(out);
            parts.extend((0..4).map(|k| stroke(c[k], c[(k + 1) % 4], half, color)));
        };
        match how {
            Chime::Lit(time) => {
                around(1.5, 2.6, [r, g, b, 90]);
                around(1.0, 0.7, PLAYER);
                // Along the frame, from its first corner round, what is left.
                let c = frame(4.6);
                for k in 0..4 {
                    let share = (4.0 * time - k as f32).clamp(0.0, 1.0);
                    let (a, z) = (c[k], c[(k + 1) % 4]);
                    if share > 0.0 {
                        let end = (a.0 + share * (z.0 - a.0), a.1 + share * (z.1 - a.1));
                        parts.push(stroke(a, end, 0.8, [r, g, b, 255]));
                    }
                }
            }
            dark => {
                parts.push(Part { shape: Shape::Fan(frame(0.0).into()), color: [10, 10, 16, 175] });
                if let Chime::Next(near) = dark {
                    let c = frame(9.0 - 8.0 * near);
                    let color = [r, g, b, (80.0 + 170.0 * near) as u8];
                    parts.extend((0..4).map(|k| stroke(c[k], c[(k + 1) % 4], 0.6, color)));
                }
            }
        }
    }
}

/// The shadow of a hammer that is up, its color on it, that shakes and fills as it is about
/// to come down; the iron round the head of one that is down.
pub(super) fn hammers(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (i, near) in arena.hammers() {
        let head = &arena.structures()[i];
        let Some(trigger) = head.as_trigger().filter(|_| is_near(view, head.center())) else { continue };
        let (left, top, right, bottom) = edges(head.bounds());
        let frame = |x: f32, inside: f32| {
            let (left, top, right, bottom) = (left + inside + x, top + inside, right - inside + x, bottom - inside);
            [(left, top), (right, top), (right, bottom), (left, bottom)]
        };
        let mut around = |c: [Point; 4], half: f32, color| {
            parts.extend((0..4).map(|k| stroke(c[k], c[(k + 1) % 4], half, color)));
        };
        if !head.is_broken() {
            around(frame(0.0, 2.2), 2.2, IRON);
            around(frame(0.0, 0.4), 0.5, ROCK_LIT);
            around(frame(0.0, 4.6), 0.4, DARK);
            for bolt in frame(0.0, 2.2) {
                parts.push(Part { shape: Shape::Disc(bolt, 1.2), color: ROCK_LIT });
            }
            continue;
        }
        let shakes = if near > 0.0 { 1.1 * (arena.tick() as f32 * 1.3).sin() } else { 0.0 };
        let (cx, cy) = head.center();
        let [r, g, b, _] = shot_color(trigger.color);
        parts.push(Part { shape: Shape::Fan(frame(shakes, 0.0).into()), color: [0, 0, 0, 120] });
        let color = if near > 0.0 { WARNING } else { [235, 235, 240, 110] };
        let half = (right - left).min(bottom - top) / 2.0;
        for (corner, at) in frame(shakes, 0.8).into_iter().zip([(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]) {
            parts.push(stroke(corner, (corner.0 + 0.45 * half * at.0, corner.1), 0.7, color));
            parts.push(stroke(corner, (corner.0, corner.1 + 0.45 * half * at.1), 0.7, color));
        }
        if near > 0.0 {
            let [r, g, b, _] = WARNING;
            let fills = frame(shakes, half * (1.0 - near));
            parts.push(Part { shape: Shape::Fan(fills.into()), color: [r, g, b, 70] });
        }
        let half = 0.21 * 2.0 * half;
        wave((cx - half, cy), (cx + half, cy), waves_of(trigger.color), 0.5 * half, 0.8, [r, g, b, 150], 0.0, parts);
    }
}

/// Over a stone: embers in its cracks while it burns, that pale before it hardens; white
/// and closed once it is hard. Along its edge, the time left.
pub(super) fn stones(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    const CRUST: [u8; 4] = [58, 30, 30, 255];
    const WHITE: [u8; 3] = [222, 224, 232];
    /// The last part of its time, when it changes, as a share.
    const CHANGES: f32 = 0.2;
    for (i, heat) in arena.stones() {
        let s = &arena.structures()[i];
        if !is_near(view, s.center()) {
            continue;
        }
        let (left, top, right, bottom) = edges(s.bounds());
        let (wide, tall) = (right - left, bottom - top);
        let block = |x0: f32, y0: f32, x1: f32, y1: f32, color| Part {
            shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]),
            color,
        };
        // How white it is.
        let (white, time) = match heat {
            Heat::Burns(time) => ((1.0 - time / CHANGES).clamp(0.0, 0.8), time),
            Heat::Hard(time) => (if time < CHANGES { 0.55 + 0.45 * time / CHANGES } else { 1.0 }, time),
        };
        let burns = matches!(heat, Heat::Burns(_));
        let mix = |c: [u8; 4], by: f32| {
            let one = |k: usize| (c[k] as f32 + (WHITE[k] as f32 - c[k] as f32) * by) as u8;
            [one(0), one(1), one(2), 255]
        };
        parts.push(block(left, top, right, bottom, mix(CRUST, 0.75 * white)));
        // Basalt: columns side by side, six-sided, their middle glowing.
        let (across, down) = ((wide / 9.0).round().max(1.0), (tall / 9.0).round().max(1.0));
        for k in 0..(across * down) as usize {
            let (c, r) = (k % across as usize, k / across as usize);
            let at = (left + (c as f32 + 0.5) * wide / across, top + (r as f32 + 0.5) * tall / down);
            let radius = 0.55 * (wide / across).min(tall / down);
            let six = |radius: f32| {
                let corner = |k: usize| (TAU * k as f32 / 6.0 + 0.3).sin_cos();
                Shape::Fan((0..6).map(|k| (at.0 + radius * corner(k).1, at.1 + radius * corner(k).0)).collect())
            };
            let toss = ((k * 73 + i * 31) as f32 * 0.618_034).fract();
            let beat = 0.75 + 0.25 * (arena.tick() as f32 * 0.06 + TAU * toss).sin();
            let [red, g, b, _] = shot_color(SHOT_LEVELS[2]);
            let ember = [red, g, b].map(|c| (c as f32 * if burns { beat } else { 1.0 }) as u8);
            // The more it was hurt, the less is left of each.
            let whole = 1.0 - 0.6 * s.damage();
            parts.push(Part { shape: six(radius), color: mix([92, 40, 36, 255], white) });
            let middle = mix([ember[0], ember[1], ember[2], 255], white);
            parts.push(Part { shape: six(0.72 * radius * whole), color: middle });
        }
        let line = if burns { [255, 214, 190, 255] } else { [120, 124, 140, 255] };
        let long = 2.0 * (wide + tall);
        let mut left_to_draw = time * long;
        let c = [(left, top), (right, top), (right, bottom), (left, bottom)];
        for k in 0..4 {
            let (a, z) = (c[k], c[(k + 1) % 4]);
            let side = (z.0 - a.0).abs() + (z.1 - a.1).abs();
            let share = (left_to_draw / side).clamp(0.0, 1.0);
            if share > 0.0 {
                parts.push(stroke(a, (a.0 + share * (z.0 - a.0), a.1 + share * (z.1 - a.1)), 0.8, line));
            }
            left_to_draw -= side;
        }
    }
}

/// A listening post: a horn on its base, turned to the last shot it heard, rings that run
/// into it; deaf, it hangs its head.
pub(super) fn posts(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (post, hears) in arena.posts() {
        let at = arena.structures()[post.body].center();
        if !is_near(view, at) {
            continue;
        }
        let disc = |radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
        parts.extend([disc(12.0, DARK), disc(11.0, IRON), disc(8.0, DARK)]);
        let deaf = hears == Hearing::Deaf;
        let (way, ago) = match hears {
            Hearing::Shot { at: (x, y), tick } => ((y - at.1).atan2(x - at.0), (arena.tick() - tick) as f32),
            // It turns slowly, all ears.
            Hearing::Nothing => (arena.tick() as f32 * 0.01, f32::MAX),
            Hearing::Deaf => (FRAC_PI_2, f32::MAX),
        };
        let (sin, cos) = way.sin_cos();
        let on = |ahead: f32, aside: f32| (at.0 + ahead * cos - aside * sin, at.1 + ahead * sin + aside * cos);
        let (long, wide) = if deaf { (8.0, 5.0) } else { (17.0, 10.0) };
        let horn = |more: f32| {
            vec![
                on(-7.0 - more, -2.4 - more),
                on(long + more, -wide - more),
                on(long + more, wide + more),
                on(-7.0 - more, 2.4 + more),
            ]
        };
        parts.push(Part { shape: Shape::Fan(horn(1.0)), color: DARK });
        parts.push(Part { shape: Shape::Fan(horn(0.0)), color: if deaf { ROCK } else { BRONZE } });
        for k in 1..4 {
            let share = k as f32 / 4.0;
            let (far, half) = (-7.0 + share * (long + 7.0), 2.4 + share * (wide - 2.4));
            parts.push(stroke(on(far, -half), on(far, half), 0.4, DARK));
        }
        parts.push(stroke(on(long, -wide), on(long, wide), 1.0, if deaf { ROCK_LIT } else { PLAYER }));
        if ago < 90.0 {
            for k in 0..3 {
                let near = (ago / 90.0 + k as f32 / 3.0).fract();
                let light = (200.0 * (1.0 - ago / 90.0)) as u8;
                let far = long + 4.0 + 16.0 * (1.0 - near);
                arc(at, far, (way - 0.45, way + 0.45), 0.5, [WARNING[0], WARNING[1], WARNING[2], light], parts);
            }
        }
    }
}

/// Where a flock turns: the circle it will draw in to, on the ground.
pub(super) fn roosts(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (flock, ..) in arena.flocks().filter(|(f, ..)| is_near(view, f.at)) {
        dashes(flock.at, SPARROWS_TIGHT, cut(0.6), parts);
        dashes(flock.at, SPARROWS_WIDE, cut(0.25), parts);
        parts.push(Part { shape: Shape::Disc(flock.at, 2.0), color: cut(0.6) });
    }
}

fn edges((x0, y0, x1, y1): Rect) -> (f32, f32, f32, f32) {
    (x0 as f32, y0 as f32, x1 as f32, y1 as f32)
}
