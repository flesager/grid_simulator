// SPDX-License-Identifier: GPL-3.0-or-later
//! What stands in the rooms: mirrors of silvered glass, doors with a string for each
//! trigger they wait for, or a gong, the sign of its wave on each trigger, burrows.

use super::ground::BEAT;
use super::{
    Theme, buffer, creatures, devices, embers, fair, field, frost, glimmer, ground, hazards, machines, set_off, shore,
    storm, wood, works,
};
use crate::colors::{MIRROR, palette, shot_color};
use crate::hud::PLAYER;
use crate::play::Play;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Sign, Unit, VaneKind};
use sim::footprint::Side;
use sim::structure::{Structure, outward};
use sim::tuning::{SHOT_LEVELS, VIOLET, YELLOW};
use std::f32::consts::TAU;

pub(super) const DARK: [u8; 4] = [10, 10, 16, 255];
/// A mirror: the light on its glass, its frame and its feet.
const SHINE: [u8; 4] = [233, 251, 255, 255];
const FRAME: [u8; 4] = [63, 102, 116, 255];
const FEET: [u8; 4] = [111, 150, 163, 255];
/// The edge of a burrow's mouth, and a gong.
pub(super) const MOUTH: [u8; 4] = [70, 70, 84, 255];
pub(super) const BRONZE: [u8; 4] = [168, 156, 137, 255];
/// A string that snapped.
const SNAPPED: [u8; 4] = [107, 111, 128, 255];
/// How high a wave is for the sign of a bounce to begin to show, and to show whole.
const BOUNCES: (f32, f32) = (0.02, 0.08);

/// Drawn over the structures: what they are becomes what one sees.
pub fn things(play: &Play, view: View) -> Vec<Part> {
    let theme = Theme::of(play);
    let mut parts = Vec::new();
    if !play.arena().nights().is_empty() {
        ground::gifts(play, view, &mut parts);
        fair::plates(play.arena(), view, &mut parts);
    }
    parts.extend(of_the_arena(play.arena(), theme, view));
    if let Some(a) = play.adventure() {
        buffer::medal(a, theme, view, &mut parts);
        glimmer::glimmers(a, view, &mut parts);
    }
    field::medal(play, theme, view, &mut parts);
    fair::image(play.arena(), view, &mut parts);
    fair::late_one(play.arena(), view, &mut parts);
    parts
}

fn of_the_arena(arena: &Arena, theme: Theme, view: View) -> Vec<Part> {
    let mut parts = Vec::new();
    let on_a_path = arena.structures().iter().any(Structure::is_bedrock);
    for (b, soon) in arena.burrows().filter(|(b, _)| is_near(view, b.at)) {
        burrow(b.at, b.out, soon.map(|color| (color, arena.tick())), &mut parts);
    }
    for (i, s) in arena.structures().iter().enumerate().filter(|(_, s)| !s.is_of_a_boss()) {
        let (x0, y0, x1, y1) = s.bounds();
        const MORE: f32 = 30.0;
        let seen = x1 as f32 + MORE > view.0
            && y1 as f32 + MORE > view.1
            && (x0 as f32) < view.2 + MORE
            && (y0 as f32) < view.3 + MORE;
        if !seen {
            continue;
        }
        if wood::is_forgotten(arena, i) {
            continue;
        }
        if s.is_plain_wall() && on_a_path {
            if s.is_broken() {
                continue;
            }
            // Plain walls, less loud than on the open maps.
            let [r, g, b] = theme.edge(palette()).map(|c| (0.92 * c) as u8);
            let seen = (x0, y0, x1, y1);
            for (y, a, b1) in s.spans_in(seen) {
                let y = y as f32 + 0.5;
                parts.push(stroke((a as f32, y), (b1 as f32, y), 0.5, [r, g, b, 255]));
            }
            continue;
        }
        if let Some((blade, (x, y))) = s.marks().filter(|_| s.is_enemy() && !s.is_broken()) {
            // Its blade shines, and its eye.
            for &(row, a, b) in blade.spans() {
                let row = (y0 + y + row) as f32 + 0.5;
                parts.push(stroke(((x0 + x + a) as f32, row), ((x0 + x + b) as f32, row), 0.5, PLAYER));
            }
            continue;
        }
        if arena.is_a_rod(i) {
            continue;
        }
        if s.is_mirror() && !s.is_broken() {
            mirror(arena, s, &mut parts);
        } else if let Some(lock) = s.door_lock() {
            // A string holds until the wave of its trigger is there.
            let coming = |sign| set_off::on_its_way(arena).any(|t| t.lock == lock && Sign::Wave(t.color) == sign);
            let signs: Vec<(Sign, bool)> = arena.lock(lock).map(|(sign, on)| (sign, on && !coming(sign))).collect();
            door(s, theme, &signs, arena.tick(), &mut parts);
            if let Some(left) = arena.held_open(i) {
                devices::about_to_shut(s, theme, left, &mut parts);
            }
        } else if s.is_gong() {
            gong(s, theme, arena.tick(), &mut parts);
        } else if s.is_gauge() {
            devices::gauge(s, &mut parts);
        } else if let Some(trigger) = s.as_trigger().filter(|_| !s.is_broken()) {
            if embers::moth_lamp(arena, i, &mut parts) {
                continue;
            }
            if s.is_half_a_mask() {
                fair::mask(arena, i, &mut parts);
                continue;
            }
            if s.is_thick() {
                frost::thick(s, &mut parts);
            }
            let (x, y) = s.center();
            let half = 0.21 * (x1 - x0).min(y1 - y0) as f32;
            if trigger.color == VIOLET && !s.is_on() && waits_for_a_well(arena, (x, y)) {
                // What a well holds, waited for: its double ring, that beats with it.
                let beat = 0.5 + 0.5 * (arena.tick() as f32 * BEAT).sin();
                let [r, g, b, _] = shot_color(VIOLET);
                for (more, light) in [(6.0, 255.0), (9.0 + 1.5 * beat, 120.0 + 130.0 * beat)] {
                    let radius = 0.71 * (x1 - x0) as f32 + more;
                    arc((x, y), radius, (0.0, TAU), 0.55, [r, g, b, light as u8], &mut parts);
                }
            }
            if s.is_on() {
                // Set: it stays lit, a halo round it, and a frame no other one has.
                let [r, g, b, _] = shot_color(trigger.color);
                let round = s.shape().area() * 10 < (x1 - x0) * (y1 - y0) * 9;
                let (left, top, right, bottom) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
                let corners = [(left, top), (right, top), (right, bottom), (left, bottom)];
                for (half, color) in [(3.0, [r, g, b, 70]), (0.8, PLAYER)] {
                    if round {
                        arc((x, y), (right - left) / 2.0, (0.0, TAU), half, color, &mut parts);
                    } else {
                        parts.extend((0..4).map(|k| stroke(corners[k], corners[(k + 1) % 4], half, color)));
                    }
                }
            }
            // On its diamond, dark at rest, light once it is set.
            let color = if s.is_on() || s.charge() > 0.5 { DARK } else { PLAYER };
            wave((x - half, y), (x + half, y), waves_of(trigger.color), 0.5 * half, 0.5, color, 0.0, &mut parts);
        }
    }
    storm::masts(arena, view, &mut parts);
    works::chimes(arena, view, &mut parts);
    works::hammers(arena, view, &mut parts);
    works::stones(arena, view, &mut parts);
    works::posts(arena, view, &mut parts);
    embers::embers(arena, view, &mut parts);
    frost::rime(arena, view, &mut parts);
    shore::lanterns(arena, view, &mut parts);
    shore::conches(arena, view, &mut parts);
    shore::rings(arena, view, &mut parts);
    creatures::sparrows(arena, view, &mut parts);
    machines::machines(arena, view, &mut parts);
    hazards::hazards(arena, theme, view, &mut parts);
    creatures::creatures(arena, view, &mut parts);
    for (v, does) in arena.vanes().filter(|(v, _)| is_near(view, v.at)) {
        let is_still = arena.structures()[v.tail].is_on();
        match v.kind {
            VaneKind::Arrow => devices::vane(v, does, theme, arena.tick(), &mut parts),
            VaneKind::Bird => hazards::bird(v, is_still, arena.tick(), &mut parts),
            VaneKind::Lion => hazards::lion(v, does, is_still, arena.tick(), &mut parts),
            VaneKind::Hut { legs } => {
                let limps = arena.lock(legs).all(|(_, on)| on);
                hazards::hut(v, limps, is_still, arena.tick(), &mut parts);
            }
        }
    }
    parts.extend(super::bosses::beneath_the_boss(arena));
    wood::things(arena, view, &mut parts);
    creatures::moths(arena, view, &mut parts);
    // Aloft.
    works::cranes(arena, view, &mut parts);
    parts
}

/// Whether what a violet trigger there waits for is in a well rather than sent by a plate:
/// whichever is the nearest.
fn waits_for_a_well(arena: &Arena, (x, y): Point) -> bool {
    let far = |at: Point| (at.0 - x).hypot(at.1 - y);
    let nearest = |all: &mut dyn Iterator<Item = Point>| all.map(far).fold(f32::INFINITY, f32::min);
    let plates = arena.structures().iter().filter(|s| s.exchange().is_some_and(|e| e.output == VIOLET));
    nearest(&mut arena.wells().map(|(w, _)| w.at)) < nearest(&mut plates.map(|s| s.center()))
}

/// How many waves fit in the sign of a color: more for a shorter one. It is told by
/// that, without its hue.
pub(super) fn waves_of(wavelength: f32) -> f32 {
    if wavelength == YELLOW {
        return 1.5;
    }
    match SHOT_LEVELS.iter().position(|&l| wavelength <= l * 1.2) {
        Some(0) => 3.0,
        Some(1) => 2.0,
        Some(_) => 1.0,
        None => 0.5,
    }
}

/// A plate of glass in a dark frame, two feet that hold it; on the side a wave has
/// reached, the way it is sent back.
fn mirror(arena: &Arena, s: &Structure, parts: &mut Vec<Part>) {
    let Some((from, to)) = ends(s) else { return };
    let long = (to.0 - from.0).hypot(to.1 - from.1).max(0.1);
    let along = ((to.0 - from.0) / long, (to.1 - from.1) / long);
    let at = |a: f32, b: f32| (from.0 + a * along.0 - b * along.1, from.1 + a * along.1 + b * along.0);
    let mut block = |a0: f32, a1: f32, b: f32, color| {
        parts.push(Part { shape: Shape::Fan(vec![at(a0, -b), at(a1, -b), at(a1, b), at(a0, b)]), color });
    };
    block(-3.4, long + 3.4, 4.0, DARK);
    block(-2.4, long + 2.4, 3.0, FRAME);
    block(0.0, long, 2.0, MIRROR);
    // Slanted lights, that slide on it slowly.
    let slides = arena.tick() as f32 * 0.012;
    const LIGHTS: f32 = 15.0;
    let count = (long / LIGHTS).ceil() as usize + 1;
    for k in 0..count {
        for (off, wide) in [(0.0, 3.2), (4.4, 0.9)] {
            let a = (k as f32 * LIGHTS + slides) % (count as f32 * LIGHTS) - 4.0 + off;
            let within = |v: f32| v.clamp(0.0, long);
            let corners = [(a + 1.8, -2.0), (a + 1.8 + wide, -2.0), (a - 1.8 + wide, 2.0), (a - 1.8, 2.0)];
            if a + 1.8 + wide > 0.0 && a - 1.8 < long {
                let corners = corners.map(|(a, b)| at(within(a), b));
                parts.push(Part { shape: Shape::Fan(corners.to_vec()), color: SHINE });
            }
        }
    }
    for a in [0.0, long] {
        for (half, tall, color) in [(2.2, 4.0, DARK), (1.5, 3.3, FEET)] {
            let corners = vec![at(a - half, -tall), at(a + half, -tall), at(a + half, tall), at(a - half, tall)];
            parts.push(Part { shape: Shape::Fan(corners), color });
        }
        parts.push(Part { shape: Shape::Disc(at(a, 0.0), 0.8), color: DARK });
    }
    let marks = (long / 17.0).round().max(1.0) as usize;
    for k in 0..marks {
        let a = long * (k as f32 + 0.5) / marks as f32;
        if let Some((side, way)) = bounce(arena.player(), at(a, 0.0), along) {
            // The highest wave a little before it: a shot is there for a moment.
            let high = (0..6).map(|n| {
                let (x, y) = at(a, side * (5.0 + 3.0 * n as f32));
                let on_map = x >= 0.0 && y >= 0.0 && x < arena.width() as f32 && y < arena.height() as f32;
                if on_map { arena.value(x as usize, y as usize).abs() } else { 0.0 }
            });
            let high = high.fold(0.0, f32::max);
            let light = ((high - BOUNCES.0) / (BOUNCES.1 - BOUNCES.0)).clamp(0.0, 1.0);
            if light == 0.0 {
                continue;
            }
            let color = [MIRROR[0], MIRROR[1], MIRROR[2], (230.0 * light) as u8];
            let on = |b: f32, off: f32| at(a + way * b, side * off);
            let (come, foot, gone) = (on(-5.4, 9.4), on(0.0, 4.6), on(5.4, 9.4));
            parts.push(stroke(come, foot, 0.55, color));
            parts.push(stroke(foot, gone, 0.55, color));
            let head = vec![gone, on(2.5, 8.6), on(4.8, 6.2)];
            parts.push(Part { shape: Shape::Fan(head), color });
        }
    }
}

/// How a shot of the ship comes back from that point of a mirror whose plate goes along
/// that way: from which side of it, and which way along it (1 or -1 each). None while
/// the ship aims elsewhere.
fn bounce(ship: &Unit, at: Point, plate: Point) -> Option<(f32, f32)> {
    let (dx, dy) = (at.0 - ship.x, at.1 - ship.y);
    let ahead = dx * ship.aim().0 + dy * ship.aim().1 > 0.0;
    // The side it is on, against the plate's own.
    let side = (dx * plate.1 - dy * plate.0).signum();
    ahead.then_some((side, (dx * plate.0 + dy * plate.1).signum()))
}

/// The mouth of a burrow, in the wall: a dark hole, wider than what comes out of it.
/// Eyes shine in it as they are about to come, in their color.
fn burrow((x, y): Point, out: Side, soon: Option<(f32, u64)>, parts: &mut Vec<Part>) {
    let (dx, dy) = outward(out);
    let at = |deep: f32, aside: f32| (x - deep * dx - aside * dy, y - deep * dy + aside * dx);
    for (half, deep, color) in [(9.5, 12.0, MOUTH), (8.0, 10.5, DARK)] {
        let arch = (0..=10).map(|k| std::f32::consts::PI * k as f32 / 10.0);
        let points = arch.map(|a| at(deep * a.sin(), half * a.cos())).collect();
        parts.push(Part { shape: Shape::Fan(points), color });
    }
    // The line of the wall goes on across it no more.
    parts.push(stroke(at(0.6, -8.0), at(0.6, 8.0), 1.2, DARK));
    let Some((color, tick)) = soon else { return };
    // They blink now and then.
    if tick % 40 > 4 {
        for aside in [-4.6, -1.8, 1.8, 4.6] {
            parts.push(Part { shape: Shape::Disc(at(4.5, aside), 1.1), color: shot_color(color) });
        }
    }
}

/// The door that any wave opens: a gong hung in the doorway, its rim of the three
/// colors, that light up in turn; it swings and rings as it is hit.
fn gong(s: &Structure, theme: Theme, tick: u64, parts: &mut Vec<Part>) {
    door(s, theme, &[], tick, parts);
    if s.is_broken() {
        return;
    }
    let (x0, y0, x1, y1) = s.bounds();
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let ((cx, cy), radius) = (s.center(), (w.max(h) / 2.0 - 1.8).min(8.6));
    let hit = s.charge();
    let shake = 1.2 * hit * (tick as f32 * 0.9).sin();
    let across = if w <= h { (1.0, 0.0) } else { (0.0, 1.0) };
    let (cx, cy) = (cx + shake * across.0, cy + shake * across.1);
    let long = w.max(h) / 2.0;
    const ROPE: [u8; 4] = [143, 147, 163, 255];
    parts.push(stroke(
        (cx - long * across.1, cy - long * across.0),
        (cx + long * across.1, cy + long * across.0),
        0.45,
        ROPE,
    ));
    let mut disc = |r: f32, color| parts.push(Part { shape: Shape::Disc((cx, cy), r), color });
    disc(radius + 1.1, DARK);
    disc(radius, [111, 103, 92, 255]);
    let lit = (tick / 40) as usize % 3;
    for (k, &color) in SHOT_LEVELS.iter().enumerate() {
        let [r, g, b, _] = shot_color(color);
        let color = if k == lit || hit > 0.0 { [r, g, b, 255] } else { [r, g, b, 130] };
        let turn = TAU / 3.0;
        arc((cx, cy), radius - 0.8, (k as f32 * turn - 1.45, (k as f32 + 1.0) * turn - 1.7), 0.8, color, parts);
    }
    arc((cx, cy), radius * 0.66, (0.0, TAU), 0.45, BRONZE, parts);
    parts.push(Part { shape: Shape::Disc((cx, cy), radius * (0.42 + 0.3 * hit)), color: BRONZE });
    parts.push(Part { shape: Shape::Disc((cx - 0.6, cy - 0.7), radius * 0.2), color: [230, 221, 204, 255] });
}

/// The two ends of a mirror, along the middle of its plate.
fn ends(s: &Structure) -> Option<(Point, Point)> {
    let cells: Vec<Point> = s.cells().map(|(x, y)| (x as f32 + 0.5, y as f32 + 0.5)).collect();
    let count = cells.len() as f32;
    let (sx, sy) = cells.iter().fold((0.0, 0.0), |a, c| (a.0 + c.0, a.1 + c.1));
    let (cx, cy) = (sx / count, sy / count);
    // The way it is the longest: the main axis of its cells.
    let (xx, yy, xy) = cells.iter().fold((0.0, 0.0, 0.0), |a, c| {
        let (dx, dy) = (c.0 - cx, c.1 - cy);
        (a.0 + dx * dx, a.1 + dy * dy, a.2 + dx * dy)
    });
    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    let (sin, cos) = angle.sin_cos();
    let along = cells.iter().map(|c| (c.0 - cx) * cos + (c.1 - cy) * sin);
    let (low, high) = along.fold((f32::MAX, f32::MIN), |a, v| (a.0.min(v), a.1.max(v)));
    let at = |v: f32| (cx + v * cos, cy + v * sin);
    (count > 0.0).then(|| (at(low), at(high)))
}

/// A dark slab in the doorway, and across it a string for each trigger, that sings the
/// wave it waits for; set, it has snapped. Lamps and irons show there as they have to be.
/// Open, only what held them is left.
fn door(s: &Structure, theme: Theme, signs: &[(Sign, bool)], tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds();
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let (thick, long) = (w.min(h), w.max(h));
    // `a` through the doorway, `b` across it.
    let at = |a: f32, b: f32| if w <= h { (x0 as f32 + a, y0 as f32 + b) } else { (x0 as f32 + b, y0 as f32 + a) };
    let block = |a0: f32, b0: f32, a1: f32, b1: f32, color| Part {
        shape: Shape::Fan(vec![at(a0, b0), at(a1, b0), at(a1, b1), at(a0, b1)]),
        color,
    };
    let edge = theme.edge(palette()).map(|c| c as u8);
    let edge = [edge[0], edge[1], edge[2], 255];
    if !s.is_open() {
        parts.push(block(-1.0, 0.0, thick + 1.0, long, DARK));
        parts.push(block(0.0, 0.0, thick, long, [29, 36, 48, 255]));
        parts.push(block(0.15, 0.0, 1.45, long, edge));
        parts.push(block(thick - 1.45, 0.0, thick - 0.15, long, edge));
        let strings = signs.iter().filter_map(|&(sign, set)| match sign {
            Sign::Wave(color) => Some((Some(color), set)),
            Sign::Plain => Some((None, set)),
            Sign::Lamp { .. } | Sign::Iron | Sign::Step { .. } | Sign::Knocks { .. } => None,
        });
        let strings: Vec<(Option<f32>, bool)> = strings.collect();
        embers::on_a_door(s.bounds(), signs, parts);
        fair::on_a_door(s.bounds(), signs, parts);
        wood::on_a_door(s.bounds(), signs, parts);
        for (k, &(color, set)) in strings.iter().enumerate() {
            let (a, swing) = string(thick, k, strings.len());
            if set {
                // Two curls, at its ends.
                for (b, way) in [(1.0, 1.0), (long - 1.0, -1.0)] {
                    let points = [(0.0, 0.0), (0.9, 0.1), (-0.8, 0.17), (0.5, 0.2)];
                    for pair in points.windows(2) {
                        let on = |p: (f32, f32)| at(a + p.0, b + way * p.1 * long);
                        parts.push(stroke(on(pair[0]), on(pair[1]), 0.35, SNAPPED));
                    }
                }
                continue;
            }
            // What waits for no wave hangs still.
            let hue = color.map_or(BRONZE, shot_color);
            let faint = [hue[0], hue[1], hue[2], 90];
            let (from, to) = (at(a, 1.0), at(a, long - 1.0));
            let waves = color.map_or(1.0, waves_of) * 1.6 * long / 24.0;
            let sings = tick as f32 * 0.09;
            let high = if color.is_none() { 0.0 } else { swing } * (0.8 + 0.2 * (tick as f32 * 0.05 + k as f32).sin());
            wave(from, to, waves, high, 1.1, faint, sings, parts);
            wave(from, to, waves, high, STRING, hue, sings, parts);
            for end in [from, to] {
                parts.push(Part { shape: Shape::Disc(end, 1.0), color: [201, 204, 216, 255] });
            }
        }
    }
    for b in [0.0, long] {
        parts.push(block(-1.4, b - 1.4, thick + 1.4, b + 1.4, DARK));
        parts.push(block(-0.8, b - 0.9, thick + 0.8, b + 0.9, edge));
    }
}

/// Half as wide as a string is.
const STRING: f32 = 0.65;

/// Where the `k`th of a door's strings hangs through its thickness, and how far it
/// swings: never onto the next, they are counted.
fn string(thick: f32, k: usize, count: usize) -> (f32, f32) {
    let apart = thick / (count as f32 + 1.0);
    (apart * (k as f32 + 1.0), (0.5 * apart - STRING - 0.1).clamp(0.3, 1.5))
}

/// A line that waves so many times from one point to another, that high, half as wide as
/// that; still at both ends.
#[expect(clippy::too_many_arguments, reason = "a drawing primitive")]
pub(super) fn wave(
    from: Point,
    to: Point,
    waves: f32,
    high: f32,
    half: f32,
    color: [u8; 4],
    phase: f32,
    parts: &mut Vec<Part>,
) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.1);
    let steps = (12.0 * waves).clamp(8.0, 60.0) as usize;
    let point = |k: usize| {
        let share = k as f32 / steps as f32;
        let held = (8.0 * share).min(8.0 * (1.0 - share)).min(1.0);
        let off = high * held * (TAU * waves * share + phase).sin();
        (from.0 + share * dx - off * dy / long, from.1 + share * dy + off * dx / long)
    };
    parts.extend((0..steps).map(|k| stroke(point(k), point(k + 1), half, color)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Input;
    use sim::footprint::Footprint;

    #[test]
    fn a_mirror_is_drawn_from_one_end_of_its_plate_to_the_other() {
        for angle in [0.0f32, 0.4, 1.2, 1.571, 2.6] {
            let on = |v: f32| (60.0 + v * angle.cos(), 60.0 + v * angle.sin());
            let cells = (0..120).flat_map(|y| (0..120).map(move |x| (x, y))).filter(|&(x, y)| {
                let (dx, dy) = (x as f32 + 0.5 - 60.0, y as f32 + 0.5 - 60.0);
                let (along, off) = (dx * angle.cos() + dy * angle.sin(), dy * angle.cos() - dx * angle.sin());
                along.abs() < 25.0 && off.abs() < 1.5
            });
            let (shape, corner) = Footprint::from_cells(cells).unwrap();
            let (from, to) = ends(&Structure::mirror_shaped(corner, shape)).unwrap();
            let far = |a: Point, b: Point| (a.0 - b.0).hypot(a.1 - b.1);
            let best = (far(from, on(-25.0)) + far(to, on(25.0))).min(far(from, on(25.0)) + far(to, on(-25.0)));
            assert!(best < 3.0, "at {angle}: {from:?} to {to:?}");
        }
    }

    #[test]
    fn mirrors_and_strings_show_what_the_arena_holds() {
        let (plate, corner) =
            Footprint::from_cells((0..60).flat_map(|x| (0..3).map(move |y| (100 + x, 250 + y)))).unwrap();
        let mut arena = Arena::with_layout(
            (92.0, 150.0),
            &[
                Structure::mirror_shaped(corner, plate),
                Structure::trigger((190, 138, 214, 162), SHOT_LEVELS[0], 0),
                Structure::trigger((400, 20, 424, 44), SHOT_LEVELS[2], 0),
                Structure::door((300, 100, 312, 160), 0),
            ],
        );
        let count = |arena: &Arena, color: [u8; 4], view: View| {
            of_the_arena(arena, Theme::Tale, view).iter().filter(|p| p.color == color).count()
        };
        let whole = (0.0, 0.0, 480.0, 300.0);
        assert_eq!(count(&arena, MIRROR, whole), 1, "its glass");
        assert_eq!(count(&arena, MIRROR, (300.0, 0.0, 480.0, 100.0)), 0, "out of view");
        assert_eq!(count(&arena, SNAPPED, whole), 0, "no trigger is on yet");
        for _ in 0..720 {
            arena.step(Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() });
        }
        assert_eq!(arena.lock(0).filter(|l| l.1).count(), 1, "the blue one is on");
        assert_eq!(count(&arena, SNAPPED, whole), 6, "one string, in two curls of three lines");
    }

    #[test]
    fn the_arrows_of_a_mirror_go_on_away_from_the_ship() {
        let mut arena = Arena::with_layout((240.0, 150.0), &[]);
        arena.step(Input { aim: (1.0, 1.0), ..Input::default() });
        let from = |at: Point, plate: Point| bounce(arena.player(), at, plate);
        // A plate below the ship: seen from above it, and on toward the right; the
        // same told from its other end.
        assert_eq!(from((300.0, 200.0), (1.0, 0.0)), Some((-1.0, 1.0)));
        assert_eq!(from((300.0, 200.0), (-1.0, 0.0)), Some((1.0, -1.0)));
        assert_eq!(from((230.0, 280.0), (1.0, 0.0)), Some((-1.0, -1.0)));
        assert_eq!(from((100.0, 100.0), (1.0, 0.0)), None, "behind the ship");
    }

    #[test]
    fn a_doors_strings_stay_on_it_and_apart() {
        for count in 1..=3 {
            let strings: Vec<_> = (0..count).map(|k| string(12.0, k, count)).collect();
            // Within its two bright edges, 1.45 wide.
            assert!(strings.iter().all(|&(a, swing)| a - swing - STRING > 1.45 && a + swing + STRING < 10.55));
            let apart = |s: &[(f32, f32)]| s[1].0 - s[0].0 - s[0].1 - s[1].1 - 2.0 * STRING;
            assert!(strings.windows(2).all(|s| apart(s) > 0.0), "{count} strings touch");
        }
    }

    #[test]
    fn each_color_has_a_sign_of_its_own() {
        let signs = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], sim::tuning::VIOLET].map(waves_of);
        assert!(signs.windows(2).all(|s| s[0] > s[1]), "{signs:?}");
    }
}
