// SPDX-License-Identifier: GPL-3.0-or-later
//! The fair: its lamps on strings and their pools of light, steps, halves of faces, and who does
//! again what one did: hollow, and before it, dotted on the ground, all it is about to do. Told by
//! what is drawn, whatever its color.

use super::things::{DARK, wave, waves_of};
use crate::colors::shot_color;
use crate::echo;
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Moment, Sign};
use sim::structure::{Rect, Structure};
use sim::tuning::SHOT_LEVELS;
use std::f32::consts::{PI, TAU};

/// A lamp of a string, its light, and the string.
const BULB: [u8; 3] = [240, 230, 204];
const STRING: [u8; 4] = [92, 86, 84, 255];
const UNLIT: [u8; 4] = [66, 64, 70, 255];
/// Between two lamps, how far a string hangs, how far from the wall, in cells.
const APART: f32 = 15.0;
const HANGS: f32 = 6.0;
const FROM_THE_WALL: f32 = 5.0;
/// A step, up and down, and its marks.
const PLATE: [u8; 4] = [104, 100, 108, 255];
const PRESSED: [u8; 4] = [52, 50, 58, 255];
const EDGE: [u8; 4] = [196, 192, 200, 255];
/// The track: what comes within so many ticks is told by large dots, one every so many ticks.
const SOON: usize = 270;
const DOTS: usize = 14;
/// How still one has to be, in cells a dot, for a ring to say that one stood there.
const STILL: f32 = 1.0;

fn block(a: Point, b: Point, color: [u8; 4]) -> Part {
    Part { shape: Shape::Fan(vec![a, (b.0, a.1), b, (a.0, b.1)]), color }
}

fn with_light([r, g, b]: [u8; 3], light: f32) -> [u8; 4] {
    [r, g, b, (255.0 * light.clamp(0.0, 1.0)) as u8]
}

/// What is on the ground: pools of light, steps, the track.
pub(super) fn floor(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (room, lit) in arena.fairs().filter(|(r, _)| overlaps(*r, view)) {
        strings(arena, room, lit, parts);
    }
    plates(arena, view, parts);
    track(arena, parts);
}

/// The steps: once more over the night, where there is one.
pub(super) fn plates(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (k, (step, down)) in arena.steps().enumerate().filter(|(_, (s, _))| overlaps(s.at, view)) {
        plate(step.at, down, arena.marks_of(k), parts);
    }
}

fn overlaps(r: Rect, view: View) -> bool {
    r.2 as f32 >= view.0 && r.3 as f32 >= view.1 && r.0 as f32 <= view.2 && r.1 as f32 <= view.3
}

/// Two strings of lamps, along the longer walls of a room, each lamp over its pool of light. They
/// twinkle one after the other, slowly.
fn strings(arena: &Arena, (x0, y0, x1, y1): Rect, lit: bool, parts: &mut Vec<Part>) {
    let tick = arena.tick();
    let is_a_lair = arena.is_the_lair((x0, y0, x1, y1));
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let (long, wide) = (w.max(h), w.min(h));
    // `a` along the walls, `b` from the first one to the other.
    let at = |a: f32, b: f32| if w >= h { (x0 as f32 + a, y0 as f32 + b) } else { (x0 as f32 + b, y0 as f32 + a) };
    let count = (long / APART) as usize;
    for (side, away) in [(0, 1.0), (1, -1.0)] {
        let edge = if side == 0 { 0.0 } else { wide };
        // Where the rock ends there: none, if it is too thick.
        let wall = |a: f32| {
            // In the room of a boss there is no rock but its walls: it is not to hang on him.
            if is_a_lair {
                return Some(edge + away * FROM_THE_WALL);
            }
            let mut far = (0..12).map(|k| 6.0 * k as f32 + 1.0);
            let open = far.find(|&b| {
                let (x, y) = at(a, edge + away * b);
                !arena.is_wall(x as usize, y as usize)
            })?;
            Some(edge + away * (open - 1.0 + FROM_THE_WALL))
        };
        // Four lamps from a nail to the next one.
        let hung = |k: usize| {
            let share = (k % 4) as f32 / 4.0;
            let down = HANGS * (1.0 - (2.0 * share - 1.0).powi(2));
            let a = (k as f32 + 0.5) * long / count as f32;
            wall(a).map(|b| at(a, b + away * down))
        };
        let bulbs: Vec<Option<Point>> = (0..count).map(hung).collect();
        for two in bulbs.windows(2) {
            // Not from one bay to another.
            if let [Some(a), Some(b)] = two
                && (a.0 - b.0).hypot(a.1 - b.1) < 1.6 * APART
            {
                parts.push(stroke(*a, *b, 0.35, STRING));
            }
        }
        for (k, bulb) in bulbs.into_iter().enumerate().filter_map(|(k, b)| Some((k, b?))) {
            let twinkles = 0.5 + 0.5 * (tick as f32 * 0.02 + 1.9 * k as f32 + side as f32).sin();
            if lit {
                parts.push(Part { shape: Shape::Disc(bulb, 7.5), color: with_light(BULB, 0.05 + 0.02 * twinkles) });
                parts.push(Part { shape: Shape::Disc(bulb, 3.6), color: with_light(BULB, 0.10 + 0.05 * twinkles) });
            }
            let color = if lit { with_light(BULB, 0.75 + 0.25 * twinkles) } else { UNLIT };
            parts.push(Part { shape: Shape::Disc(bulb, 1.5), color: DARK });
            parts.push(Part { shape: Shape::Disc(bulb, 1.05), color });
        }
    }
}

/// A plate that stands out, or is flat; on it, as many chevrons as on the door it is for.
fn plate((x0, y0, x1, y1): Rect, down: bool, marks: usize, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    parts.push(block((x0, y0), (x1, y1), DARK));
    let (lift, face) = if down { (0.0, PRESSED) } else { (1.6, PLATE) };
    parts.push(block((x0 + 1.4, y0 + 1.4 - lift), (x1 - 1.4, y1 - 1.4 - lift), face));
    let corners = [(x0 + 1.4, y0 + 1.4), (x1 - 1.4, y0 + 1.4), (x1 - 1.4, y1 - 1.4), (x0 + 1.4, y1 - 1.4)];
    let corners = corners.map(|(x, y)| (x, y - lift));
    let color = if down { PLAYER } else { EDGE };
    parts.extend((0..4).map(|k| stroke(corners[k], corners[(k + 1) % 4], if down { 0.7 } else { 0.45 }, color)));
    chevrons(((x0 + x1) / 2.0, (y0 + y1) / 2.0 - lift), 0.3 * (x1 - x0), marks, color, parts);
}

/// So many chevrons, one over the other, that point down: stand here.
fn chevrons((x, y): Point, half: f32, count: usize, color: [u8; 4], parts: &mut Vec<Part>) {
    let apart = 0.62 * half;
    for k in 0..count {
        let top = y + (k as f32 - (count as f32 - 1.0) / 2.0) * apart - 0.3 * half;
        let tip = (x, top + 0.6 * half);
        for from in [(x - half, top), (x + half, top)] {
            parts.push(stroke(from, tip, 0.13 * half, color));
        }
    }
}

/// The steps a door waits for, each with its marks.
pub(super) fn on_a_door((x0, y0, x1, y1): Rect, signs: &[(Sign, bool)], parts: &mut Vec<Part>) {
    let steps: Vec<(usize, bool)> = signs
        .iter()
        .filter_map(|&(sign, down)| if let Sign::Step { marks } = sign { Some((marks, down)) } else { None })
        .collect();
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    for (n, &(marks, down)) in steps.iter().enumerate() {
        let share = (n as f32 + 0.5) / steps.len() as f32;
        let (x, y) = if w <= h {
            (x0 as f32 + w / 2.0, y0 as f32 + share * h)
        } else {
            (x0 as f32 + share * w, y0 as f32 + h / 2.0)
        };
        let half = 5.0f32.min(0.42 * w.min(h));
        parts.push(block((x - half, y - half), (x + half, y + half), if down { PRESSED } else { PLATE }));
        chevrons((x, y), 0.62 * half, marks, if down { PLAYER } else { EDGE }, parts);
    }
}

/// Half a face: an eye, and half a mouth, shut; it laughs while it hears its wave.
pub(super) fn mask(arena: &Arena, i: usize, parts: &mut Vec<Part>) {
    let s: &Structure = &arena.structures()[i];
    let Some(trigger) = s.as_trigger() else { return };
    let (x0, y0, x1, y1) = s.bounds();
    let ((x, y), (w, h)) = (s.center(), ((x1 - x0) as f32, (y1 - y0) as f32));
    // Its fellow is the other half of the face.
    let of_its_door = arena.structures()[..i].iter().filter(|o| o.is_half_a_mask());
    let is_left = of_its_door.filter(|o| o.as_trigger().is_some_and(|t| t.lock == trigger.lock)).count() % 2 == 0;
    let way = if is_left { 1.0 } else { -1.0 };
    let laughs = s.is_on();
    // The plate it hangs on lies along the wall, whichever way that is: the face stays upright.
    let (wide, high) = ((0.47 * w).min(1.1 * h), (0.44 * h).min(0.9 * w));
    let cut = x;
    let at = |a: f32, b: f32| (cut - way * a * wide, y + b * high);
    // Half a face, pale, its cut side jagged.
    let rim = (0..=10).map(|k| {
        let angle = PI * k as f32 / 10.0;
        at(angle.sin(), -angle.cos())
    });
    let jags = [(0.0, 0.6), (0.14, 0.3), (0.0, 0.0), (0.14, -0.3), (0.0, -0.6)].map(|(a, b)| at(a, b));
    let face = |more: f32| {
        let (mx, my) = at(0.42, 0.0);
        let grown = |(px, py): Point| {
            let far = (px - mx).hypot(py - my).max(1e-3);
            (px + more * (px - mx) / far, py + more * (py - my) / far)
        };
        let first = std::iter::once((mx, my));
        Shape::Fan(first.chain(rim.clone().chain(jags).chain([at(0.0, -1.0)]).map(grown)).collect())
    };
    parts.push(Part { shape: face(0.7), color: DARK });
    parts.push(Part { shape: face(0.0), color: if laughs { PLAYER } else { [176, 178, 190, 255] } });
    if laughs {
        // Its eye shut with laughing, its mouth wide open.
        let (ex, ey) = at(0.42, -0.18);
        arc((ex, ey), 0.24 * wide.min(high), (PI, TAU), 0.45, DARK, parts);
        let mouth = [(0.0, 0.12), (0.66, 0.12), (0.52, 0.45), (0.28, 0.64), (0.0, 0.7)].map(|(a, b)| at(a, b));
        parts.push(Part { shape: Shape::Fan(mouth.into()), color: DARK });
    } else {
        parts.push(Part { shape: Shape::Disc(at(0.42, -0.25), 0.15 * wide.min(high)), color: DARK });
        parts.push(stroke(at(0.06, 0.42), at(0.52, 0.42), 0.4, DARK));
    }
    // The wave it waits for, beside its face.
    let (from, to) = ((cut + way * 0.12 * wide, y), (cut + way * 0.12 * wide + way * 0.8 * wide, y));
    let ink = if laughs || s.charge() > 0.5 { DARK } else { PLAYER };
    wave(from, to, waves_of(trigger.color), 0.4 * high, 0.5, ink, 0.0, parts);
    // Its frame, as long as it hears; whole once it is for good.
    if laughs {
        let left = if trigger.kept { 1.0 } else { s.still_laughs().max(0.1) };
        let color = [PLAYER[0], PLAYER[1], PLAYER[2], (90.0 + 165.0 * left) as u8];
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| (x as f32, y as f32));
        parts.extend((0..4).map(|k| stroke(corners[k], corners[(k + 1) % 4], 0.8, color)));
    }
}

/// All the late one is about to do, from it to the ship: a dot for each moment, the next ones
/// large; a ring where one stood, and across the line, where one fired, the way one aimed, three
/// thin strokes for blue, a thick one for red, both for green.
fn track(arena: &Arena, parts: &mut Vec<Part>) {
    let track: Vec<&Moment> = arena.late_track().collect();
    let fights = arena.structures().iter().any(|s| s.is_enemy() && !s.is_broken());
    let told = if fights { SOON.min(track.len()) } else { track.len() };
    // The same moments have a dot from one tick to the next.
    let first = DOTS - 1 - (arena.tick() as usize % DOTS);
    let mut last: Option<(Point, f32)> = None;
    for k in (first..told).step_by(DOTS) {
        let (at, soon) = (track[k].at, k < SOON);
        let light = if soon { 0.9 } else { 0.4 };
        if let Some((was, radius)) = &mut last
            && (at.0 - was.0).hypot(at.1 - was.1) < STILL
        {
            // Wider the longer one stood.
            *radius += 0.35;
            continue;
        }
        if let Some((was, radius)) = last.filter(|l| l.1 > 3.4) {
            arc(was, radius.min(9.0), (0.0, TAU), 0.35, with_light([PLAYER[0], PLAYER[1], PLAYER[2]], light), parts);
        }
        last = Some((at, 3.0));
        let color = with_light([PLAYER[0], PLAYER[1], PLAYER[2]], light);
        parts.push(Part { shape: Shape::Disc(at, if soon { 1.25 } else { 0.6 }), color });
    }
    if let Some((was, radius)) = last.filter(|l| l.1 > 3.4) {
        arc(was, radius.min(9.0), (0.0, TAU), 0.35, with_light([PLAYER[0], PLAYER[1], PLAYER[2]], 0.5), parts);
    }
    // One mark for each while of fire: where it begins, and as it turns.
    let mut marked: Option<(usize, [bool; 2], Point)> = None;
    for (k, m) in track.iter().enumerate().take(told).filter(|(_, m)| m.fired != [false; 2]) {
        let both = [0, 1].map(|c| track[k..(k + 90).min(track.len())].iter().any(|m| m.fired[c]));
        let far = |(x, y): Point| (m.at.0 - x).hypot(m.at.1 - y);
        if marked.is_some_and(|(since, how, at)| k < since + 120 && how == both && far(at) < 12.0) {
            marked = marked.map(|(_, how, at)| (k, how, at));
            continue;
        }
        marked = Some((k, both, m.at));
        fired(m, both, k < SOON, parts);
    }
}

fn fired(m: &Moment, [blue, red]: [bool; 2], soon: bool, parts: &mut Vec<Part>) {
    let ((x, y), (ux, uy)) = (m.at, m.aim);
    let light = if soon { 1.0 } else { 0.55 };
    let mut across = |far: f32, half: f32, wide: f32, color: f32| {
        let [r, g, b, _] = shot_color(color);
        let at = |a: f32| (x + far * ux - a * uy, y + far * uy + a * ux);
        parts.push(stroke(at(-half), at(half), wide + 0.4, DARK));
        parts.push(stroke(at(-half), at(half), wide, with_light([r, g, b], light)));
    };
    if blue {
        (0..3).for_each(|k| across(5.0 + 1.9 * k as f32, 3.6, 0.35, SHOT_LEVELS[0]));
    }
    if red {
        across(if blue { 11.6 } else { 6.0 }, 3.8, 1.1, SHOT_LEVELS[2]);
    }
}

/// One's image beyond a great glass: whole, as it does all at once, but dim, as in a glass; hollow once
/// that is cracked and it is late. The glass has its frame, and its crack.
pub(super) fn image(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let Some(glass) = arena.glass_here() else { return };
    let (x0, y0, x1, y1) = glass.room;
    let on = |along: f32, off: f32| if glass.lies { (along, glass.line + off) } else { (glass.line + off, along) };
    let (from, to) = if glass.lies { (x0 as f32, x1 as f32) } else { (y0 as f32, y1 as f32) };
    for off in [-3.2, 3.2] {
        parts.push(stroke(on(from, off), on(to, off), 0.7, [150, 134, 112, 255]));
    }
    if arena.is_the_glass_cracked() {
        let count = ((to - from) / 7.0) as usize;
        let at = |k: usize| {
            let off = [-2.2, 1.4, -0.6, 2.2, -1.6][k % 5];
            on(from + (to - from) * k as f32 / count as f32, off)
        };
        parts.extend((0..count).map(|k| stroke(at(k), at(k + 1), 0.45, DARK)));
    }
    let Some((image, out)) = arena.image().filter(|(i, _)| is_near(view, (i.x, i.y))) else { return };
    if arena.is_the_glass_cracked() {
        parts.extend(echo::hollow(&image, out));
        return;
    }
    let dim = if out { 0.25 } else { 0.62 };
    parts.extend(echo::look(&image, arena.tick()).into_iter().map(|p| {
        let [r, g, b, a] = p.color;
        Part { color: [r, g, b, (a as f32 * dim) as u8], ..p }
    }));
}

/// Who does it, over all that stands: it goes through what was not there when one did.
pub(super) fn late_one(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    if let Some((ship, out)) = arena.late_ship().filter(|(s, _)| is_near(view, (s.x, s.y))) {
        parts.extend(echo::hollow(&ship, out || arena.is_late_hushed()));
    }
}
