// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the Storm besides themselves.

use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::{Arena, StormSight};
use sim::structure::Rect;
use std::f32::consts::{PI, TAU};

const BARK: [u8; 4] = [92, 76, 60, 255];
const BARK_LIT: [u8; 4] = [150, 126, 98, 255];
const BRASS: [u8; 4] = [204, 176, 122, 255];
const DARK: [u8; 4] = [16, 16, 22, 255];
const IRON: [u8; 4] = [150, 154, 166, 255];

fn spark(share: f32) -> [u8; 4] {
    [244, 246, 255, (255.0 * share.clamp(0.0, 1.0)) as u8]
}

fn disc(at: Point, radius: f32, color: [u8; 4]) -> Part {
    Part { shape: Shape::Disc(at, radius), color }
}

/// From one place to another at random, always the same for a while.
fn jump(k: u64, tick: u64, every: u64) -> f32 {
    ((tick / every).wrapping_mul(31).wrapping_add(k.wrapping_mul(17)) as f32 * 0.618_034).fract() - 0.5
}

/// A crooked line of lightning between two points.
fn bolt(from: Point, to: Point, wide: f32, light: f32, tick: u64, parts: &mut Vec<Part>) {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let count = (long / 9.0).ceil().max(2.0) as u64;
    let on = |k: u64| {
        let along = long * k as f32 / count as f32;
        let aside = if k == 0 || k == count { 0.0 } else { 9.0 * jump(k, tick, 6) };
        (from.0 + along * ux - aside * uy, from.1 + along * uy + aside * ux)
    };
    for k in 0..count {
        parts.push(stroke(on(k), on(k + 1), 2.6 * wide, spark(0.22 * light)));
        parts.push(stroke(on(k), on(k + 1), wide, spark(light)));
    }
}

/// On the ground.
pub(super) fn under(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.storm_sight() {
        Some(StormSight::Road { from, to, near, herd, room }) => {
            road(from, to, near, arena.tick(), &mut parts);
            if let Some(herd) = herd {
                all_the_others(from, to, herd, room, arena.tick(), &mut parts);
            }
        }
        Some(StormSight::Line { lit, messages, .. }) => {
            if let Some((from, to)) = lit {
                let beat = 0.45 + 0.35 * (0.09 * arena.tick() as f32).sin();
                parts.push(stroke(from, to, 2.4, spark(0.35 * beat)));
            }
            for (at, back) in messages {
                message(at, back, arena.tick(), &mut parts);
            }
        }
        Some(StormSight::Chain { links, is_up }) => chain(&links, is_up, &mut parts),
        Some(StormSight::Beam { doors, out, bird }) => {
            if let Some((from, to)) = bird {
                lane(from, to, 14.0, arena.tick(), &mut parts);
            }
            // The beam each stands on, out of the door.
            for (from, to) in doors.into_iter().zip(out).filter_map(|(d, o)| Some((d, o?))) {
                parts.push(stroke(from, to, 4.0, DARK));
                parts.push(stroke(from, to, 3.0, BARK));
                parts.push(stroke((from.0 - 1.4, from.1), (to.0 - 1.4, to.1), 0.5, BARK_LIT));
            }
        }
        _ => {}
    }
    parts
}

/// Over all of it.
pub(super) fn over(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    if arena.boss().is_some_and(|b| b.kind().name() == "THE STORM CLOUD") {
        cloud(arena, &mut parts);
    }
    let tick = arena.tick();
    match arena.storm_sight() {
        Some(StormSight::Roots { at, way, share }) => roots(at, way, share, &mut parts),
        Some(StormSight::Glow { at }) => glow(at, tick, &mut parts),
        Some(StormSight::Line { key, way, is_down, posts, .. }) => {
            the_key(key, way, is_down, &mut parts);
            posts.into_iter().for_each(|at| post(at, &mut parts));
        }
        Some(StormSight::Arc { from, to, near }) => {
            if near < 1.0 {
                bolt(from, to, 0.3 + 0.3 * near, 0.3 + 0.5 * near, tick, &mut parts);
            } else {
                bolt(from, to, 1.5, 1.0, tick, &mut parts);
                bolt(from, to, 0.7, 0.9, tick + 100, &mut parts);
            }
        }
        Some(StormSight::Eye { at, clear, out, room }) => dark(at, clear, out, room, tick, &mut parts),
        Some(StormSight::Tide { sills, way, near }) => {
            sills.into_iter().zip(near).for_each(|(at, near)| spray(at, way, near, tick, &mut parts));
        }
        _ => {}
    }
    parts
}

/// The cloud over the room, half clear: dark folds, their pale edges, and the lights in them.
fn cloud(arena: &Arena, parts: &mut Vec<Part>) {
    const FOLDS: [u8; 4] = [52, 56, 72, 176];
    const HEMS: [u8; 4] = [176, 182, 202, 190];
    let up = arena.structures().iter().filter(|s| s.is_of_a_boss() && !s.is_broken() && s.is_aloft());
    for s in up {
        let (x, y) = s.position();
        let run = |row: usize, from: usize, to: usize, color, parts: &mut Vec<Part>| {
            let y0 = (y + row) as f32 + 0.5;
            parts.push(stroke(((x + from) as f32, y0), ((x + to) as f32, y0), 0.5, color));
        };
        let light = s.color().map(shot_color);
        let marks: Vec<(usize, usize, usize)> = s
            .marks()
            .map(|(m, (dx, dy))| m.spans().iter().map(|&(row, a, b)| (row + dy, a + dx, b + dx)).collect())
            .unwrap_or_default();
        for &(row, from, to) in s.shape().spans() {
            // What is dark on the drawing, then what is left of the row between.
            let mut at = from;
            for &(_, a, b) in marks.iter().filter(|m| m.0 == row && m.1 >= from && m.2 <= to) {
                if a > at {
                    run(row, at, a, light.unwrap_or(HEMS), parts);
                }
                run(row, a, b, if light.is_some() { [90, 70, 20, 255] } else { FOLDS }, parts);
                at = b;
            }
            if to > at {
                run(row, at, to, light.unwrap_or(HEMS), parts);
            }
        }
    }
}

/// Tendrils over the gutter, that spread as they come out and draw in at the end.
fn roots((x, y): Point, way: f32, share: f32, parts: &mut Vec<Part>) {
    let out = (share * 12.0).min(1.0).min((1.0 - share) * 12.0).max(0.0);
    let (sin, cos) = way.sin_cos();
    for (k, aside) in [-7.0f32, -3.0, 1.0, 5.0, 8.0].into_iter().enumerate() {
        let long = out * (34.0 + 9.0 * (k as f32 * 2.3).sin());
        let on = |s: f32| {
            let (along, off) = (s * long - 4.0, aside * (0.4 + 0.7 * s) + 2.6 * (5.0 * s + k as f32 * 1.9).sin());
            (x + along * cos - off * sin, y + along * sin + off * cos)
        };
        for n in 0..8 {
            let (a, b) = (n as f32 / 8.0, (n + 1) as f32 / 8.0);
            parts.push(stroke(on(a), on(b), 2.3 * (1.0 - 0.75 * a), DARK));
            parts.push(stroke(on(a), on(b), 1.7 * (1.0 - 0.75 * a), if n % 3 == 1 { BARK_LIT } else { BARK }));
        }
    }
}

/// Up there: folds of cloud, two eyes in them, and what jumps from its coat.
fn glow((x, y): Point, tick: u64, parts: &mut Vec<Part>) {
    let now = tick as f32;
    for k in 0..7 {
        let turn = TAU * k as f32 / 7.0 + 0.004 * now;
        let far = 17.0 + 4.0 * (0.03 * now + k as f32).sin();
        parts.push(disc((x + far * turn.cos(), y + 0.7 * far * turn.sin()), 13.0, [58, 62, 78, 90]));
    }
    parts.push(disc((x, y), 17.0, [188, 196, 226, 60]));
    for side in [-1.0, 1.0] {
        parts.push(disc((x + 6.0 * side, y + 1.0), 3.0, spark(0.95)));
        parts.push(disc((x + 6.0 * side, y + 2.0), 1.2, DARK));
    }
    for k in 0..4 {
        let turn = TAU * (jump(k, tick, 10) + 0.5);
        let on = |far: f32, bend: f32| (x + far * (turn + bend).cos(), y + 0.8 * far * (turn + bend).sin());
        parts.push(stroke(on(9.0, 0.0), on(16.0, 0.3), 0.5, spark(0.9)));
        parts.push(stroke(on(16.0, 0.3), on(24.0, -0.1), 0.4, spark(0.7)));
    }
}

/// The key of the desk, seen from above: a lever on its pivot, its knob over the contact.
fn the_key((x, y): Point, way: f32, is_down: bool, parts: &mut Vec<Part>) {
    let (sin, cos) = way.sin_cos();
    // Across the desk.
    let on = |along: f32, aside: f32| (x - along * sin + aside * cos, y + along * cos + aside * sin);
    let tilt = if is_down { 0.0 } else { 3.0 };
    parts.push(stroke(on(-19.0, -tilt), on(19.0, tilt), 2.6, DARK));
    parts.push(stroke(on(-18.0, -tilt), on(18.0, tilt), 1.9, BRASS));
    parts.push(stroke(on(0.0, -5.0), on(0.0, 5.0), 1.6, IRON));
    parts.push(disc(on(17.0, tilt), 4.6, DARK));
    parts.push(disc(on(17.0, tilt), 3.8, [96, 72, 54, 255]));
    if is_down {
        arc(on(17.0, 0.0), 6.2, (0.0, TAU), 0.5, spark(0.9), parts);
    }
}

/// The foot of a post, its two arms, and the glass each wire is tied to.
fn post((x, y): Point, parts: &mut Vec<Part>) {
    let foot = vec![(x - 6.0, y - 6.0), (x + 6.0, y - 6.0), (x + 6.0, y + 6.0), (x - 6.0, y + 6.0)];
    parts.push(Part { shape: Shape::Fan(foot), color: DARK });
    parts.push(disc((x, y), 5.0, BARK));
    parts.push(stroke((x - 11.0, y), (x + 11.0, y), 1.8, DARK));
    parts.push(stroke((x - 10.4, y), (x + 10.4, y), 1.2, BARK_LIT));
    for aside in [-9.0, 9.0] {
        parts.push(disc((x + aside, y), 2.4, DARK));
        parts.push(disc((x + aside, y), 1.7, [150, 206, 206, 255]));
    }
}

/// Dots and dashes of light that run down a line; or a flame that goes back up it.
fn message((x, y): Point, back: bool, tick: u64, parts: &mut Vec<Part>) {
    if back {
        parts.push(disc((x, y), 7.0, spark(0.25)));
        for k in 0..5 {
            let turn = TAU * (jump(k, tick, 5) + 0.5);
            parts.push(stroke((x, y), (x + 9.0 * turn.cos(), y + 9.0 * turn.sin()), 0.6, spark(0.95)));
        }
        return;
    }
    parts.push(stroke((x, y - 15.0), (x, y + 15.0), 4.0, spark(0.16)));
    parts.push(disc((x, y - 12.0), 2.2, spark(1.0)));
    parts.push(stroke((x, y - 6.0), (x, y + 6.0), 1.9, spark(1.0)));
    parts.push(disc((x, y + 12.0), 2.2, spark(1.0)));
}

/// Links that hang one in the other, and the plate at the end.
fn chain(links: &[Point], is_up: bool, parts: &mut Vec<Part>) {
    let shade = if is_up { 5.0 } else { 0.0 };
    let steel = if is_up { [214, 220, 232, 255] } else { IRON };
    let count = links.len();
    for (k, pair) in links.windows(2).enumerate() {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        if is_up {
            parts.push(stroke((x0 + shade, y0 + shade), (x1 + shade, y1 + shade), 2.0, [0, 0, 0, 90]));
        }
        let at = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        if k % 2 == 0 {
            parts.push(disc(at, 5.0, DARK));
            arc(at, 3.6, (0.0, TAU), 1.0, steel, parts);
        } else {
            parts.push(stroke((x0, y0), (x1, y1), 2.6, DARK));
            parts.push(stroke((x0, y0), (x1, y1), 1.4, steel));
        }
    }
    let end = links[count - 1];
    parts.push(disc(end, 8.0, DARK));
    parts.push(disc(end, 7.0, steel));
    parts.push(disc(end, 3.0, DARK));
}

/// The edges of the way of something that is about to go by, or does: dashes that go from one end to the other.
fn lane(from: Point, to: Point, half: f32, tick: u64, parts: &mut Vec<Part>) {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let on = |along: f32, aside: f32| (from.0 + along * ux - aside * uy, from.1 + along * uy + aside * ux);
    for k in 0..(long / 20.0) as usize {
        let at = 20.0 * k as f32 + (1.5 * tick as f32) % 20.0;
        for side in [-half, half] {
            parts.push(stroke(on(at, side), on((at + 9.0).min(long), side), 0.7, [255, 236, 150, 170]));
        }
    }
}

/// A road across the room, pale, two ruts in it: dust runs along it as they come.
fn road(from: Point, to: Point, near: f32, tick: u64, parts: &mut Vec<Part>) {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let on = |along: f32, aside: f32| (from.0 + along * ux - aside * uy, from.1 + along * uy + aside * ux);
    let light = 60.0 + 60.0 * near.min(1.0);
    parts.push(stroke(on(0.0, 0.0), on(long, 0.0), 21.0, [146, 140, 128, light as u8]));
    for side in [-10.0, 10.0] {
        parts.push(stroke(on(0.0, side), on(long, side), 2.6, [70, 66, 62, 150]));
    }
    for side in [-21.0, 21.0] {
        for k in 0..(long / 16.0) as usize {
            let at = 16.0 * k as f32;
            parts.push(stroke(on(at, side), on(at + 9.0, side), 0.7, [226, 222, 210, 190]));
        }
    }
    if near < 2.0 {
        for k in 0..16 {
            let along = ((0.011 * tick as f32 + 0.37 * k as f32).fract()) * long;
            let aside = 34.0 * jump(k, 7, 1);
            parts.push(disc(on(along, aside), 1.6, [226, 222, 210, (150.0 * near) as u8]));
        }
    }
}

/// What comes through a gate that strains: drops, more and more of them; foam once it is open.
fn spray((x, y): Point, way: f32, near: f32, tick: u64, parts: &mut Vec<Part>) {
    const FOAM: [u8; 3] = [206, 228, 236];
    if near <= 0.0 {
        return;
    }
    let (sin, cos) = way.sin_cos();
    let on = |ahead: f32, aside: f32| (x + ahead * cos - aside * sin, y + ahead * sin + aside * cos);
    let count = if near >= 2.0 { 22 } else { (14.0 * near) as usize };
    for k in 0..count {
        let share = (0.017 * tick as f32 + 0.377 * k as f32).fract();
        let far = share * if near >= 2.0 { 64.0 } else { 18.0 };
        let aside = 34.0 * jump(k as u64, 5, 1) * (0.6 + 0.8 * share);
        let [r, g, b] = FOAM;
        parts.push(disc(on(far, aside), 0.8 + 0.9 * share, [r, g, b, (190.0 * (1.0 - share)) as u8]));
    }
}

/// All those that nobody sees well: dark backs and pale manes over all of the room but the road.
fn all_the_others(from: Point, to: Point, (first, last): (f32, f32), room: Rect, tick: u64, parts: &mut Vec<Part>) {
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
    let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let middle = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
    let inside = |(x, y): Point| {
        x > room.0 as f32 + 8.0 && x < room.2 as f32 - 8.0 && y > room.1 as f32 + 8.0 && y < room.3 as f32 - 8.0
    };
    for lane in 0..15 {
        for side in [-1.0f32, 1.0] {
            let aside = side * (66.0 + 16.0 * lane as f32);
            for row in 0..6 {
                let along = first - 26.0 - 40.0 * row as f32 - 13.0 * ((lane * 7 + row * 3) % 3) as f32;
                if along < last {
                    continue;
                }
                let bob = 1.5 * (0.13 * tick as f32 + lane as f32 + 2.0 * row as f32).sin();
                let on = |ahead: f32, off: f32| {
                    let (a, b) = (along + ahead + bob, aside + off);
                    (middle.0 + a * ux - b * uy, middle.1 + a * uy + b * ux)
                };
                if !inside(on(0.0, 0.0)) {
                    continue;
                }
                // Rumps, ribs, shoulders, a neck and a head; a mane, a tail.
                for (ahead, radius) in [(-10.0, 6.6), (-4.0, 6.0), (2.0, 6.4), (8.0, 4.4), (13.0, 3.4), (18.0, 2.9)] {
                    parts.push(disc(on(ahead, 0.0), radius, [38, 38, 50, 235]));
                }
                for k in 0..4 {
                    let from = 1.0 + 3.6 * k as f32;
                    parts.push(stroke(on(from, 0.0), on(from - 3.0, 2.4 - 0.4 * bob), 0.7, [150, 156, 172, 190]));
                }
                parts.push(stroke(on(-15.0, 0.0), on(-23.0, 1.6 * bob), 0.9, [150, 156, 172, 160]));
            }
        }
    }
}

/// The dark of the cloud all over the room, but for its eye: folds that turn round it; it closes in on
/// who stays out of it.
fn dark((x, y): Point, clear: f32, out: f32, room: Rect, tick: u64, parts: &mut Vec<Part>) {
    const SIDES: usize = 64;
    let (x0, y0, x1, y1) = (room.0 as f32, room.1 as f32, room.2 as f32, room.3 as f32);
    // Where a ray from the eye gets to the wall.
    let wall = |turn: f32| {
        let (sin, cos) = turn.sin_cos();
        let across = if cos > 0.001 {
            (x1 - x) / cos
        } else if cos < -0.001 {
            (x0 - x) / cos
        } else {
            f32::MAX
        };
        let down = if sin > 0.001 {
            (y1 - y) / sin
        } else if sin < -0.001 {
            (y0 - y) / sin
        } else {
            f32::MAX
        };
        across.min(down)
    };
    let at = |turn: f32, far: f32| (x + far * turn.cos(), y + far * turn.sin());
    for (near, alpha) in [(clear - 5.0, 70), (clear + 1.0, 110), (clear + 9.0, 150)] {
        for k in 0..SIDES {
            let (a, b) = (TAU * k as f32 / SIDES as f32, TAU * (k + 1) as f32 / SIDES as f32);
            let (fa, fb) = (wall(a), wall(b));
            if fa <= near && fb <= near {
                continue;
            }
            let quad = vec![at(a, near.min(fa)), at(b, near.min(fb)), at(b, fb), at(a, fa)];
            parts.push(Part { shape: Shape::Fan(quad), color: [18, 20, 30, alpha] });
        }
    }
    let now = 0.006 * tick as f32;
    for k in 0..14 {
        let turn = now + TAU * k as f32 / 14.0;
        let from = clear + 3.0 + 3.0 * (3.0 * now + k as f32).sin();
        if from + 14.0 < wall(turn).min(wall(turn + 0.5)) {
            arc((x, y), from, (turn, turn + 0.34), 0.9, [128, 134, 156, 190], parts);
            arc((x, y), from + 12.0, (turn + 0.1, turn + 0.5), 0.7, [90, 96, 118, 150], parts);
        }
    }
    if out > 0.25 {
        for k in 0..6 {
            let turn = PI * 2.0 * (jump(k, tick, 9) + 0.5);
            let far = clear + 16.0;
            if far + 12.0 < wall(turn) {
                bolt(at(turn, far), at(turn + 0.12, far + 12.0), 0.5, out, tick, parts);
            }
        }
    }
}
