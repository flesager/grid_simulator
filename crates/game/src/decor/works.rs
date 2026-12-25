// SPDX-License-Identifier: GPL-3.0-or-later
//! What the works are made of: cranes, their stones and their pads, chimes lit in turn.

use super::ground::cut;
use super::things::{BRONZE, DARK};
use crate::colors::shot_color;
use crate::hud::{PLAYER, WARNING};
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Chime, Load};
use sim::structure::{Rect, Structure};
use sim::tuning::{CRANE_FALLS, CRANE_STANDS, CRANE_STONE};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Half as wide as the stone of a crane is.
const STONE: f32 = CRANE_STONE as f32 / 2.0;
const ROCK: [u8; 4] = [104, 97, 90, 255];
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

fn edges((x0, y0, x1, y1): Rect) -> (f32, f32, f32, f32) {
    (x0 as f32, y0 as f32, x1 as f32, y1 as f32)
}
