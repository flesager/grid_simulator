// SPDX-License-Identifier: GPL-3.0-or-later
//! What stands in the rooms: mirrors of silvered glass, doors with a string for each
//! trigger they wait for, the sign of its wave on each trigger, the dust.

use super::Theme;
use crate::colors::{MIRROR, palette, shot_color};
use crate::hud::PLAYER;
use crate::shapes::{Part, Shape, along};
use sim::arena::{Arena, Unit};
use sim::structure::Structure;
use sim::tuning::SHOT_LEVELS;

type Point = (f32, f32);
/// Left, top, right, bottom, in map cells.
type View = (f32, f32, f32, f32);

const DARK: [u8; 4] = [10, 10, 16, 255];
/// A mirror: the light on its glass, its frame and its feet.
const SHINE: [u8; 4] = [233, 251, 255, 255];
const FRAME: [u8; 4] = [63, 102, 116, 255];
const FEET: [u8; 4] = [111, 150, 163, 255];
/// A string that snapped.
const SNAPPED: [u8; 4] = [107, 111, 128, 255];
const DUST: [u8; 3] = [223, 226, 234];
/// How high a wave is for the sign of a bounce to begin to show, and to show whole.
const BOUNCES: (f32, f32) = (0.02, 0.08);
/// One grain of dust in each square that wide, in cells.
const GRAINS: f32 = 50.0;
/// The wave that shakes a grain all it can.
const SHAKES: f32 = 0.3;

/// Drawn over the waves, under all else.
pub fn dust(arena: &Arena, view: View) -> Vec<Part> {
    let squares = |from: f32, to: f32| (from / GRAINS) as usize..=(to / GRAINS) as usize;
    let mut grains = Vec::new();
    for j in squares(view.1.max(0.0), view.3) {
        for i in squares(view.0.max(0.0), view.2) {
            // Always the same one in a square.
            let toss = |k: usize| ((i * 73 + j * 179 + k * 283) as f32 * 0.618_034).fract();
            let at = ((i as f32 + toss(1)) * GRAINS, (j as f32 + toss(2)) * GRAINS);
            let (x, y) = (at.0 as usize, at.1 as usize);
            let corners = [(-3, -3), (3, -3), (-3, 3), (3, 3), (0, 0)];
            let inside = |(dx, dy): (i64, i64)| {
                let (x, y) = (x as i64 + dx, y as i64 + dy);
                x >= 0 && y >= 0 && x < arena.width() as i64 && y < arena.height() as i64
            };
            let open = |(dx, dy): (i64, i64)| !arena.is_wall((x as i64 + dx) as usize, (y as i64 + dy) as usize);
            if !corners.into_iter().all(|c| inside(c) && open(c)) {
                continue;
            }
            let shaken = (arena.value(x, y).abs() / SHAKES).min(1.0);
            let angle = std::f32::consts::TAU * toss(3);
            let (dx, dy) = (angle.cos() * (0.35 + 1.6 * shaken), angle.sin() * (0.35 + 1.6 * shaken));
            let light = (255.0 * (0.26 + 0.44 * shaken)) as u8;
            let [r, g, b] = DUST;
            grains.push(stroke((at.0 - dx, at.1 - dy), (at.0 + dx, at.1 + dy), 0.4, [r, g, b, light]));
        }
    }
    grains
}

/// Drawn over the structures: what they are becomes what one sees.
pub fn things(arena: &Arena, theme: Theme, view: View) -> Vec<Part> {
    let mut parts = Vec::new();
    for s in arena.structures().iter().filter(|s| !s.is_of_a_boss()) {
        let (x0, y0, x1, y1) = s.bounds();
        const MORE: f32 = 30.0;
        let seen = x1 as f32 + MORE > view.0
            && y1 as f32 + MORE > view.1
            && (x0 as f32) < view.2 + MORE
            && (y0 as f32) < view.3 + MORE;
        if !seen {
            continue;
        }
        if s.is_mirror() && !s.is_broken() {
            mirror(arena, s, &mut parts);
        } else if let Some(lock) = s.door_lock() {
            let strings: Vec<(f32, bool)> = arena.lock(lock).collect();
            door(s, theme, &strings, arena.tick(), &mut parts);
        } else if let Some(trigger) = s.as_trigger().filter(|_| !s.is_broken()) {
            let (x, y) = s.center();
            let half = 0.21 * (x1 - x0).min(y1 - y0) as f32;
            // On its diamond, dark at rest, light once it is set.
            let color = if s.is_on() || s.charge() > 0.5 { DARK } else { PLAYER };
            wave((x - half, y), (x + half, y), waves_of(trigger.color), 0.5 * half, 0.5, color, 0.0, &mut parts);
        }
    }
    parts
}

/// How many waves fit in the sign of a color: more for a shorter one. It is told by
/// that, without its hue.
fn waves_of(wavelength: f32) -> f32 {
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
/// wave it waits for; set, it has snapped. Open, only what held them is left.
fn door(s: &Structure, theme: Theme, strings: &[(f32, bool)], tick: u64, parts: &mut Vec<Part>) {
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
    if !s.is_broken() {
        parts.push(block(-1.0, 0.0, thick + 1.0, long, DARK));
        parts.push(block(0.0, 0.0, thick, long, [29, 36, 48, 255]));
        parts.push(block(0.15, 0.0, 1.45, long, edge));
        parts.push(block(thick - 1.45, 0.0, thick - 0.15, long, edge));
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
            let hue = shot_color(color);
            let faint = [hue[0], hue[1], hue[2], 90];
            let (from, to) = (at(a, 1.0), at(a, long - 1.0));
            let waves = waves_of(color) * 1.6 * long / 24.0;
            let sings = tick as f32 * 0.09;
            let high = swing * (0.8 + 0.2 * (tick as f32 * 0.05 + k as f32).sin());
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

/// A straight line, half as wide as that, a little longer than from one point to the
/// other for the next one to join it.
fn stroke(from: Point, to: Point, half: f32, color: [u8; 4]) -> Part {
    let long = (to.0 - from.0).hypot(to.1 - from.1);
    along(from, to, (-0.4 * half, long + 0.4 * half, -half, half), color)
}

/// A line that waves so many times from one point to another, that high, half as wide as
/// that; still at both ends.
#[expect(clippy::too_many_arguments, reason = "a drawing primitive")]
fn wave(from: Point, to: Point, waves: f32, high: f32, half: f32, color: [u8; 4], phase: f32, parts: &mut Vec<Part>) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.1);
    let steps = (12.0 * waves).clamp(8.0, 60.0) as usize;
    let point = |k: usize| {
        let share = k as f32 / steps as f32;
        let held = (8.0 * share).min(8.0 * (1.0 - share)).min(1.0);
        let off = high * held * (std::f32::consts::TAU * waves * share + phase).sin();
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
            things(arena, Theme::Tale, view).iter().filter(|p| p.color == color).count()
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
