// SPDX-License-Identifier: GPL-3.0-or-later
//! What lives in the rooms, besides the weasels: small moths, eyes in the walls, sparrows,
//! and the thread of the weasel that mends the others.

use super::things::DARK;
use crate::colors::shot_color;
use crate::hud::{PLAYER, WARNING};
use crate::shapes::{Part, Point, Shape, View, is_near, stroke};
use sim::arena::{Arena, Flight, Hand, SPARROWS};
use sim::footprint::Side;
use sim::structure::{Rect, Structure, outward};
use sim::tuning::{HAND_REACH, SHOT_LEVELS};
use std::f32::consts::FRAC_PI_2;

/// A moth: no color, nothing hurts it. Its wings, their edge, and what is drawn on them.
const WING: [u8; 4] = [150, 154, 172, 255];
/// The wings of one that sleeps, folded.
const ASLEEP: [u8; 4] = [96, 99, 114, 255];
const EDGE: [u8; 4] = [211, 214, 224, 255];
const SPOT: [u8; 4] = [70, 70, 84, 255];
/// How far its wings reach, from its middle, in cells.
const SPAN: f32 = 13.0;
/// The lids of an eye.
const LID: [u8; 4] = [104, 106, 122, 255];
const CREASE: [u8; 4] = [44, 45, 56, 255];

/// All of them, first part first.
pub(super) fn creatures(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (iris, looks, open) in arena.eyes().filter(|(s, ..)| is_near(view, s.center())) {
        eye(iris, looks, open, arena.tick(), parts);
    }
    for lamp in arena.small_lamps().map(|i| arena.structures()[i].center()) {
        let breath = 1.5 * (arena.tick() as f32 * 0.05).sin();
        for (radius, light) in [(36.0, 40), (27.0, 50)] {
            parts.push(Part { shape: Shape::Disc(lamp, radius + breath), color: [255, 250, 225, light] });
        }
    }
    let middle = |i: usize| arena.structures()[i].center();
    for (from, to) in arena.mended().map(|(from, to)| (middle(from), middle(to))) {
        thread(from, to, arena.tick(), parts);
    }
    for (beast, hand, does) in arena.tails() {
        tail(arena.structures()[beast].bounds(), hand, does, arena.tick(), parts);
    }
}

/// The tail of an ahuizotl, from its back to the wrist of its hand: it trails in a curve at
/// rest, goes up as it is about to throw, and is a straight rope once it did. Before that, the
/// ground shows where the hand will fly.
fn tail((x0, y0, x1, _): Rect, hand: Point, does: Hand, tick: u64, parts: &mut Vec<Part>) {
    const FUR: [u8; 4] = [30, 146, 58, 255];
    const EDGE: [u8; 4] = [12, 40, 22, 255];
    const LINE: [u8; 4] = [255, 236, 150, 200];
    let root = ((x0 + x1) as f32 / 2.0, y0 as f32 + 5.0);
    let (dx, dy) = (hand.0 - root.0, hand.1 - root.1);
    let far = dx.hypot(dy).max(1.0);
    let slack = match does {
        Hand::Flies { .. } => 0.0,
        Hand::Holds(_) => 2.0 * (tick as f32 * 0.4).sin(),
        Hand::Warns { .. } => 9.0 + 1.5 * (tick as f32 * 0.5).sin(),
        _ => 12.0 + 3.0 * (tick as f32 * 0.05).sin(),
    };
    let at = |k: usize| {
        let share = k as f32 / 10.0;
        let bow = slack * (share * std::f32::consts::PI).sin();
        (root.0 + dx * share - bow * dy / far, root.1 + dy * share + bow * dx / far)
    };
    for (half, color) in [(2.9, EDGE), (2.0, FUR)] {
        parts.extend((0..9).map(|k| stroke(at(k), at(k + 1), half - 0.08 * k as f32, color)));
    }
    if let Hand::Warns { to, .. } = does {
        let long = (to.0 - hand.0).hypot(to.1 - hand.1).max(1.0);
        let on = |v: f32| (hand.0 + v * (to.0 - hand.0) / long, hand.1 + v * (to.1 - hand.1) / long);
        let ran = tick as f32 % 10.0;
        let marks = (0..(HAND_REACH / 10.0) as usize + 2).map(|k| 10.0 + ran + 10.0 * k as f32);
        parts.extend(marks.map(|v| stroke(on(v), on(v + 5.0), 0.8, LINE)));
    }
}

/// Those that fly go over all the rest.
pub(super) fn moths(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (k, (m, at, does)) in arena.moths().enumerate().filter(|(_, m)| is_near(view, m.1)) {
        let (home, sleeps) = (arena.structures()[m.body].bounds(), m.sleeps && does == Flight::Sits);
        let tick = arena.tick() + 31 * k as u64;
        moth(at, does, home, sleeps, tick, parts);
        if sleeps {
            breath_of_a_sleeper(at, tick, parts);
        }
    }
}

fn moth((x, y): Point, does: Flight, home: Rect, sleeps: bool, tick: u64, parts: &mut Vec<Part>) {
    let t = tick as f32;
    // Settled, its wings are flat and shut the way; in flight, they beat.
    let flat = matches!(does, Flight::Sits | Flight::Stays(_));
    let spread = if sleeps {
        0.82 + 0.02 * (t * 0.02).sin()
    } else if flat {
        1.0 - 0.06 * (0.5 + 0.5 * (t * 0.03).sin())
    } else {
        0.35 + 0.65 * (t * 0.22).sin().abs()
    };
    let bob = if flat { 0.0 } else { 1.2 * (t * 0.11).sin() };
    // Across the way it shuts, and always the right side up.
    let upright = home.2 - home.0 < home.3 - home.1;
    let place = |(across, along): Point| {
        if upright { (x + along, y + across + bob) } else { (x + across, y + along + bob) }
    };
    for side in [-1.0f32, 1.0] {
        let wing = |corners: &[Point]| {
            Shape::Fan(corners.iter().map(|&(a, l)| place((side * a * spread * SPAN / 13.0, l))).collect())
        };
        let front = [(1.0, -1.5), (7.0, -6.4), (12.6, -5.6), (13.0, -1.6), (8.0, 1.4), (1.0, 1.0)];
        let back = [(1.0, 0.6), (8.0, 0.8), (10.4, 3.6), (7.6, 6.4), (3.4, 5.4), (1.0, 2.6)];
        for corners in [&back, &front] {
            parts.push(Part { shape: wing(corners), color: if sleeps { ASLEEP } else { WING } });
            for k in 1..corners.len() - 1 {
                let on = |(a, l): Point| place((side * a * spread, l));
                parts.push(stroke(on(corners[k]), on(corners[k + 1]), 0.45, EDGE));
            }
        }
        parts.push(Part { shape: Shape::Disc(place((side * 8.4 * spread, -2.8)), 1.9 * spread.max(0.5)), color: SPOT });
        parts.push(Part { shape: Shape::Disc(place((side * 8.4 * spread, -2.8)), 0.8), color: PLAYER });
        parts.push(stroke(place((side * 0.4, -4.6)), place((side * 3.0, -8.0)), 0.3, EDGE));
    }
    parts.push(stroke(place((0.0, -4.2)), place((0.0, 5.0)), 2.0, DARK));
    parts.push(stroke(place((0.0, -3.6)), place((0.0, 4.4)), 1.3, EDGE));
}

/// Two letters that rise from one that sleeps, and fade.
fn breath_of_a_sleeper((x, y): Point, tick: u64, parts: &mut Vec<Part>) {
    for k in 0..2 {
        let rises = ((tick as f32 * 0.004) + 0.5 * k as f32).fract();
        let (x, y, half) = (x + 7.0 + 5.0 * rises, y - 8.0 - 11.0 * rises, 1.2 + 1.2 * rises);
        let color = [EDGE[0], EDGE[1], EDGE[2], (230.0 * (1.0 - rises)) as u8];
        let points = [(x - half, y - half), (x + half, y - half), (x - half, y + half), (x + half, y + half)];
        parts.extend(points.windows(2).map(|p| stroke(p[0], p[1], 0.4, color)));
    }
}

/// The wings of the sparrows, that beat, and their beaks, the way they turn.
pub(super) fn sparrows(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (flock, _, startled) in arena.flocks().filter(|(f, ..)| is_near(view, f.at)) {
        let fast = if startled { 0.9 } else { 0.35 };
        for (k, s) in arena.structures()[flock.first..flock.first + SPARROWS].iter().enumerate() {
            let Some(color) = s.color().filter(|_| !s.is_broken()) else { continue };
            let (x, y) = s.center();
            let way = (y - flock.at.1).atan2(x - flock.at.0) + FRAC_PI_2;
            let (sin, cos) = way.sin_cos();
            let on = |ahead: f32, aside: f32| (x + ahead * cos - aside * sin, y + ahead * sin + aside * cos);
            let [r, g, b, _] = shot_color(color);
            let beat = 0.55 + 0.45 * (arena.tick() as f32 * fast + 1.7 * k as f32).sin();
            for side in [-1.0f32, 1.0] {
                let wing = |more: f32| {
                    vec![
                        on(2.2 + more, side * 1.5),
                        on(-0.5, side * (4.5 + 4.5 * beat + more)),
                        on(-3.2 - more, side * 2.0),
                    ]
                };
                parts.push(Part { shape: Shape::Fan(wing(0.8)), color: DARK });
                parts.push(Part { shape: Shape::Fan(wing(0.0)), color: [r, g, b, 255] });
            }
            let tail = vec![on(-3.0, 0.0), on(-7.0, -1.8), on(-7.0, 1.8)];
            parts.push(Part { shape: Shape::Fan(tail), color: [r, g, b, 255] });
            parts.push(Part { shape: Shape::Disc(on(2.6, 0.0), 2.2), color: PLAYER });
            if startled {
                // They cry out.
                for side in [-0.7f32, 0.7] {
                    let cry = |far: f32| on(6.0 + far * side.cos(), far * side.sin());
                    parts.push(stroke(cry(4.0), cry(7.0), 0.5, WARNING));
                }
            }
            parts.push(Part { shape: Shape::Fan(vec![on(4.2, -1.0), on(7.2, 0.0), on(4.2, 1.0)]), color: WARNING });
        }
    }
}

/// The iris is a block of its color; over it, two lids of stone, or its pupil.
fn eye(iris: &Structure, looks: Side, open: bool, tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = iris.bounds();
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let ((x, y), (ux, uy)) = (iris.center(), outward(looks));
    // `ahead` the way it looks, `aside` along the wall.
    let (deep, wide) = if ux == 0.0 { ((y1 - y0) / 2.0, (x1 - x0) / 2.0) } else { ((x1 - x0) / 2.0, (y1 - y0) / 2.0) };
    let on = |ahead: f32, aside: f32| (x + ahead * ux - aside * uy, y + ahead * uy + aside * ux);
    let block = |a0: f32, b0: f32, a1: f32, b1: f32, color| Part {
        shape: Shape::Fan(vec![on(a0, b0), on(a1, b0), on(a1, b1), on(a0, b1)]),
        color,
    };
    if open {
        let wanders = 1.6 * (tick as f32 * 0.05).sin();
        parts.push(Part { shape: Shape::Disc(on(0.5, wanders), 4.6), color: DARK });
        parts.push(Part { shape: Shape::Disc(on(1.6, wanders + 1.2), 1.4), color: PLAYER });
        // What is left of the lids, above and below.
        parts.push(block(-deep, -wide, -deep + 1.6, wide, LID));
        parts.push(block(deep - 1.0, -wide, deep, wide, LID));
        return;
    }
    parts.push(block(-deep, -wide, deep, wide, LID));
    // Shut: the line where they meet, and lashes.
    for k in 0..8 {
        let at = |k: i32| {
            let share = k as f32 / 8.0;
            on(1.0 + 2.6 * (share * std::f32::consts::PI).sin(), (2.0 * share - 1.0) * (wide - 1.0))
        };
        parts.push(stroke(at(k), at(k + 1), 0.7, CREASE));
    }
    for aside in [-6.0, -2.0, 2.0, 6.0] {
        parts.push(stroke(on(-deep + 1.5, aside), on(-deep + 4.0, 0.9 * aside), 0.5, CREASE));
    }
}

/// Drops of green on their way to who is mended.
fn thread(from: Point, to: Point, tick: u64, parts: &mut Vec<Part>) {
    let [r, g, b, _] = crate::colors::shot_color(SHOT_LEVELS[1]);
    parts.push(stroke(from, to, 0.5, [r, g, b, 110]));
    for k in 0..4 {
        let along = ((tick as f32 * 0.012) + 0.25 * k as f32).fract();
        let at = (from.0 + along * (to.0 - from.0), from.1 + along * (to.1 - from.1));
        parts.push(Part { shape: Shape::Disc(at, 1.7), color: DARK });
        parts.push(Part { shape: Shape::Disc(at, 1.2), color: [r, g, b, 255] });
    }
}
