// SPDX-License-Identifier: GPL-3.0-or-later
//! What red heats and blue cools: the lamps of the village, the irons of the forge, what a
//! furnace spits; and, on the doors they shut, how each has to be. After the sheets of the two lands: lamp A, gate B.

use super::things::{DARK, wave, waves_of};
use crate::colors::shot_color;
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, is_near, stroke};
use sim::arena::{Arena, EmberHeat, EmberLook, Sign};
use sim::structure::{Rect, Structure};
use sim::tuning::SHOT_LEVELS;
use std::f32::consts::TAU;

/// The outline of all of it.
const INK: [u8; 4] = [11, 12, 18, 255];
/// The metal of a lamp, its foot, its glass, dark then lit.
const TIN: [u8; 4] = [93, 93, 108, 255];
const FOOT: [u8; 4] = [81, 81, 94, 255];
const PLATE: [u8; 4] = [40, 40, 50, 255];
const GLASS: [u8; 4] = [25, 26, 36, 255];
const LIT_GLASS: [u8; 4] = [240, 220, 174, 255];
const FLAME: [u8; 4] = [255, 246, 223, 255];
const FLAME_HEART: [u8; 4] = [217, 168, 92, 255];
const EMBER: [u8; 4] = [217, 138, 86, 255];
const SMOKE: [u8; 3] = [195, 198, 211];
/// Iron: cold, its shine, its hoops, then soft, and quenched.
const STEEL: [f32; 3] = [104.0, 108.0, 122.0];
const SHINE: [u8; 4] = [146, 151, 171, 255];
const HOOP: [u8; 4] = [89, 93, 105, 255];
const RIVET: [u8; 4] = [52, 54, 61, 255];
const HOT: [f32; 3] = [171.0, 104.0, 54.0];
const MOLTEN: [u8; 4] = [239, 196, 140, 255];
const WHITE_HOT: [u8; 4] = [255, 241, 214, 255];
const QUENCHED: [u8; 4] = [150, 158, 178, 255];
const FROST: [u8; 4] = [178, 206, 216, 255];
/// The stem of a flower.
const STEM: [u8; 4] = [70, 96, 84, 255];
/// The ground they stand on, in the wall or out of it.
const NICHE: [u8; 4] = [22, 23, 30, 255];
/// The ticks smoke and steam last.
const PUFFS: u64 = 200;

pub(super) fn embers(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for EmberLook { body, heat, is_right, since } in arena.embers() {
        let s = &arena.structures()[body];
        if !is_near(view, s.center()) {
            continue;
        }
        let waits_for = match heat {
            EmberHeat::Lamp { lit: true, .. } | EmberHeat::Soft { .. } => SHOT_LEVELS[0],
            _ => SHOT_LEVELS[2],
        };
        // Soft, it is not done: it wants blue, and soon.
        niche(s.bounds(), waits_for, is_right && !matches!(heat, EmberHeat::Soft { .. }), parts);
        let since = since.filter(|&t| t < PUFFS);
        match heat {
            EmberHeat::Lamp { lit, turns } => {
                street_lamp(s, arena.tick(), (lit, turns), (!is_right).then_some(waits_for), since, parts);
            }
            _ => iron(s.center(), side(s.bounds()) / 28.0, heat, arena.tick(), since, parts),
        }
    }
}

/// The shorter side of a box, in cells.
fn side((x0, y0, x1, y1): Rect) -> f32 {
    (x1 - x0).min(y1 - y0) as f32
}

/// What it stands in, framed in the color it waits for; as it has to be, in white, as a trigger
/// that is on.
fn niche((x0, y0, x1, y1): Rect, waits_for: f32, is_right: bool, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    parts.push(block((x0, y0), (x1, y1), NICHE));
    let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
    let [r, g, b, _] = shot_color(waits_for);
    let (half, color) = if is_right { (0.8, PLAYER) } else { (0.6, [r, g, b, 190]) };
    parts.extend((0..4).map(|k| stroke(corners[k], corners[(k + 1) % 4], half, color)));
}

fn block(a: Point, b: Point, color: [u8; 4]) -> Part {
    Part { shape: Shape::Fan(vec![a, (b.0, a.1), b, (a.0, b.1)]), color }
}

/// How near it is to change, and the wave that would do it, if it has to.
fn street_lamp(
    s: &Structure,
    tick: u64,
    (lit, turns): (bool, f32),
    wants: Option<f32>,
    since: Option<u64>,
    parts: &mut Vec<Part>,
) {
    let ((x, y), tick) = (s.center(), tick as f32);
    // Whole in the smaller side, and never larger than drawn.
    let k = (side(s.bounds()) / 28.0).min(1.0);
    if lit {
        // It breathes; what blows on it makes it small.
        let breath = 1.0 + 0.03 * (tick * 0.04 + x).sin() - 0.3 * turns;
        for (radius, light) in [(26.0, 14), (19.0, 18), (12.0, 30)] {
            parts.push(Part { shape: Shape::Disc((x, y), radius * breath), color: [233, 207, 152, light] });
        }
    }
    let on = |dx: f32, dy: f32| (x + k * dx, y + k * dy);
    let flame = if lit { 1.0 - 0.6 * turns + 0.04 * (tick * 0.11 + y).sin() } else { 0.0 };
    lamp(on, k, flame, parts);
    plate(on, k, wants, parts);
    if !lit {
        if turns > 0.0 {
            parts.push(Part { shape: Shape::Disc(on(0.0, 3.0), k * (0.8 + 1.6 * turns)), color: EMBER });
        }
        if let Some(age) = since {
            smoke(on(0.0, -14.0), age, parts);
        }
    }
}

/// A lantern from the front, 16 by 28 cells, `on` telling where a point of it is; how high its
/// flame is, up to 1.
fn lamp(on: impl Fn(f32, f32) -> Point, k: f32, flame: f32, parts: &mut Vec<Part>) {
    let mut fan = |points: &[Point], color| {
        parts.push(Part { shape: Shape::Fan(points.iter().map(|p| on(p.0, p.1)).collect()), color });
    };
    fan(&[(-7.0, 7.4), (7.0, 7.4), (7.0, 13.6), (-7.0, 13.6)], INK);
    fan(&[(-6.2, 8.2), (6.2, 8.2), (6.2, 12.8), (-6.2, 12.8)], FOOT);
    fan(&[(-6.8, -7.0), (6.8, -7.0), (5.2, 8.4), (-5.2, 8.4)], INK);
    fan(&[(-5.4, -6.0), (5.4, -6.0), (4.2, 7.6), (-4.2, 7.6)], if flame > 0.0 { LIT_GLASS } else { GLASS });
    fan(&[(-8.2, -6.0), (-4.6, -12.0), (4.6, -12.0), (8.2, -6.0)], INK);
    fan(&[(-6.6, -6.9), (-3.9, -11.0), (3.9, -11.0), (6.6, -6.9)], TIN);
    fan(&[(-1.6, -14.4), (1.6, -14.4), (1.6, -11.4), (-1.6, -11.4)], INK);
    fan(&[(-0.9, -13.7), (0.9, -13.7), (0.9, -11.0), (-0.9, -11.0)], TIN);
    if flame > 0.0 {
        let drop = |wide: f32, high: f32| {
            [(0.0, 6.4 - high), (wide, 3.6 - 0.25 * high), (0.7 * wide, 5.4), (0.0, 6.4), (-0.7 * wide, 5.4)]
                .into_iter()
                .chain([(-wide, 3.6 - 0.25 * high)])
                .collect::<Vec<_>>()
        };
        fan(&drop(2.9, 11.0 * flame), FLAME);
        fan(&drop(1.3, 5.8 * flame), FLAME_HEART);
    } else {
        fan(&[(-0.6, 3.0), (0.6, 3.0), (0.6, 7.0), (-0.6, 7.0)], TIN);
    }
    for (top, bottom) in [(-5.4, -4.2), (5.4, 4.2)] {
        parts.push(stroke(on(top, -6.0), on(bottom, 7.6), 0.45 * k, TIN));
    }
}

/// Two threads that go up and fade.
fn smoke((x, y): Point, age: u64, parts: &mut Vec<Part>) {
    let gone = age as f32 / PUFFS as f32;
    let light = (190.0 * (1.0 - gone)) as u8;
    for (aside, late) in [(0.0, 0.0), (2.4, 0.25)] {
        let up = |t: f32| (x + aside + 1.8 * (TAU * (t - gone) * 1.4 + late).sin() * t, y - 14.0 * t * (0.4 + gone));
        parts.extend(
            (0..8).map(|k| {
                stroke(up(k as f32 / 8.0), up((k + 1) as f32 / 8.0), 0.6, [SMOKE[0], SMOKE[1], SMOKE[2], light])
            }),
        );
    }
}

/// An iron, three bars side by side, `k` times as large as the gate it holds.
fn iron((x, y): Point, k: f32, heat: EmberHeat, tick: u64, since: Option<u64>, parts: &mut Vec<Part>) {
    if let EmberHeat::Soft { left } = heat {
        for (radius, light) in [(24.0, 26.0), (16.0, 40.0)] {
            let color = [184, 116, 60, (light * (0.3 + 0.7 * left)) as u8];
            parts.push(Part { shape: Shape::Disc((x, y), k * radius), color });
        }
    }
    let on = |a: f32, b: f32| (x + k * a, y + k * b);
    bars(on, k, heat, parts);
    let sign = match heat {
        EmberHeat::Soft { .. } => Some(SHOT_LEVELS[0]),
        EmberHeat::Quenched { .. } | EmberHeat::Lamp { .. } => None,
        EmberHeat::Cold { .. } => Some(SHOT_LEVELS[2]),
    };
    if let Some(color) = sign {
        parts.push(block(on(-3.2, -6.8), on(3.2, 6.8), INK));
        parts.push(block(on(-2.4, -6.0), on(2.4, 6.0), PLATE));
        wave(on(0.0, -4.6), on(0.0, 4.6), waves_of(color), 1.4 * k, 0.6, shot_color(color), 0.0, parts);
    }
    if let EmberHeat::Quenched { .. } = heat {
        for (a, b) in [(-10.5, -7.0), (-10.5, 7.0), (10.5, -7.0), (10.5, 7.0)] {
            frost(on(a, b), 2.0 * k, parts);
        }
        if let Some(age) = since {
            smoke(on(-4.0, -12.0), age, parts);
            smoke(on(4.0, -12.0), age, parts);
        }
    }
    if let EmberHeat::Soft { .. } = heat {
        // Drops of it fall.
        for (a, late) in [(-8.5, 0.0), (8.5, 0.5)] {
            let fall = (tick as f32 * 0.008 + late).fract();
            let light = (255.0 * (1.0 - fall)) as u8;
            let color = [MOLTEN[0], MOLTEN[1], MOLTEN[2], light];
            parts.push(Part { shape: Shape::Disc(on(a, 2.0 + 9.0 * fall), 1.1 * k), color });
        }
    }
}

/// Three bars 24 cells long, up from the middle of the gate and down from it, and two hoops:
/// straight, sagging, or twisted.
fn bars(on: impl Fn(f32, f32) -> Point, k: f32, heat: EmberHeat, parts: &mut Vec<Part>) {
    const STEPS: usize = 8;
    let sags = |b: f32| (std::f32::consts::PI * (b + 12.0) / 24.0).sin();
    // How far aside a bar is, that high.
    let bent = |bar: f32, b: f32| match heat {
        EmberHeat::Soft { .. } => 3.8 * bar + (3.0 * bar + 0.8) * sags(b),
        _ => 3.8 * bar,
    };
    let warm = match heat {
        EmberHeat::Cold { warm } | EmberHeat::Quenched { warm } => 0.8 * warm,
        _ => 0.0,
    };
    let [r, g, b] = [0, 1, 2].map(|c| (STEEL[c] + (HOT[c] - STEEL[c]) * warm) as u8);
    let layers: &[(f32, [u8; 4])] = match heat {
        EmberHeat::Soft { .. } => {
            &[(2.4, INK), (1.75, [HOT[0] as u8, HOT[1] as u8, HOT[2] as u8, 255]), (0.85, MOLTEN)]
        }
        _ => &[(1.75, INK), (1.2, [r, g, b, 255])],
    };
    for &(half, color) in layers {
        for bar in [-1.0, 0.0, 1.0] {
            let at = |n: usize| {
                let b = -12.0 + 24.0 * n as f32 / STEPS as f32;
                on(bent(bar, b), b)
            };
            parts.extend((0..STEPS).map(|n| stroke(at(n), at(n + 1), half * k, color)));
        }
    }
    match heat {
        EmberHeat::Soft { left } => {
            // White where it is the softest, less and less.
            let light = (255.0 * left) as u8;
            let color = [WHITE_HOT[0], WHITE_HOT[1], WHITE_HOT[2], light];
            for bar in [-1.0, 0.0, 1.0] {
                parts.push(stroke(on(bent(bar, -3.0), -3.0), on(bent(bar, 3.0), 3.0), 0.5 * k, color));
            }
        }
        EmberHeat::Quenched { .. } => {
            // Twisted as it was.
            for bar in [-1.0, 0.0, 1.0] {
                for n in 0..6 {
                    let (a, b) = (3.8 * bar, -10.0 + 4.0 * n as f32);
                    parts.push(stroke(on(a - 1.1, b - 1.0), on(a + 1.1, b + 1.0), 0.4 * k, INK));
                }
            }
        }
        _ => {
            for bar in [-1.0, 0.0, 1.0] {
                parts.push(stroke(on(3.8 * bar - 0.7, -11.0), on(3.8 * bar - 0.7, 11.0), 0.25 * k, SHINE));
            }
        }
    }
    let droops = if matches!(heat, EmberHeat::Soft { .. }) { 2.6 } else { 0.0 };
    for b in [-7.0, 7.0] {
        let at = |a: f32| on(a, b + droops * (1.0 - (a / 7.0).powi(2)));
        let color = match heat {
            EmberHeat::Soft { .. } => [HOT[0] as u8, HOT[1] as u8, HOT[2] as u8, 255],
            EmberHeat::Quenched { .. } => QUENCHED,
            _ => HOOP,
        };
        for (half, color) in [(1.8, INK), (1.2, color)] {
            for (from, to) in [(-7.0, -3.5), (-3.5, 0.0), (0.0, 3.5), (3.5, 7.0)] {
                parts.push(stroke(at(from), at(to), half * k, color));
            }
        }
        for a in [-3.8, 0.0, 3.8] {
            parts.push(Part { shape: Shape::Disc(at(a), 0.6 * k), color: RIVET });
        }
    }
}

fn frost((x, y): Point, radius: f32, parts: &mut Vec<Part>) {
    for k in 0..3 {
        let (sin, cos) = (TAU * k as f32 / 6.0).sin_cos();
        let (dx, dy) = (radius * cos, radius * sin);
        parts.push(stroke((x - dx, y - dy), (x + dx, y + dy), 0.35, FROST));
    }
}

/// The lamps that moths come to, over the plain trigger each is: the red ones are lanterns too,
/// smaller; the others, night flowers that open to their color. True if this is one.
pub(super) fn moth_lamp(arena: &Arena, i: usize, parts: &mut Vec<Part>) -> bool {
    let is_one = arena.is_a_lamp_of_the_boss(i) || arena.moths().any(|(m, ..)| m.lamps.contains(&i));
    let s = &arena.structures()[i];
    let Some(trigger) = s.as_trigger().filter(|_| is_one) else { return false };
    // Those that open nothing are smaller than those a door waits for.
    let share = if arena.is_a_lamp_of_the_boss(i) { 1.0 } else { 0.75 };
    let ((x, y), k) = (s.center(), share * side(s.bounds()) / 28.0);
    let on = |dx: f32, dy: f32| (x + k * dx, y + k * dy);
    let open = if s.is_on() { 1.0 } else { 0.5 * s.charge() };
    niche(s.bounds(), trigger.color, s.is_on(), parts);
    if trigger.color == SHOT_LEVELS[2] {
        lamp(on, k, if s.is_on() { 1.0 } else { 0.0 }, parts);
        if !s.is_on() && open > 0.0 {
            parts.push(Part { shape: Shape::Disc(on(0.0, 3.0), k * (0.8 + 3.0 * open)), color: EMBER });
        }
    } else {
        flower(on, k, open, shot_color(trigger.color), parts);
    }
    plate(on, k, Some(trigger.color), parts);
    true
}

/// The plate of a lamp, and on it the wave it waits for: bare if it waits for none.
fn plate(on: impl Fn(f32, f32) -> Point, k: f32, color: Option<f32>, parts: &mut Vec<Part>) {
    parts.push(block(on(-6.4, 7.6), on(6.4, 14.0), INK));
    parts.push(block(on(-5.6, 8.4), on(5.6, 13.2), PLATE));
    if let Some(color) = color {
        wave(on(-4.4, 10.8), on(4.4, 10.8), waves_of(color), 1.5 * k, 0.6, shot_color(color), 0.0, parts);
    }
}

/// A flower on its stem: a bud, its petals folded up, then spread as it opens.
fn flower(on: impl Fn(f32, f32) -> Point, k: f32, open: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    let heart = (0.0, -1.0 - 2.0 * open);
    parts.push(stroke(on(0.0, 8.0), on(heart.0, heart.1), 1.0 * k, STEM));
    for way in [-1.0, 1.0] {
        let leaf = [(0.0, 6.5), (3.2 * way, 3.6), (6.0 * way, 3.4), (3.6 * way, 6.0)];
        parts.push(Part { shape: Shape::Fan(leaf.map(|p| on(p.0, p.1)).into()), color: STEM });
    }
    const PETALS: usize = 7;
    let shade = |share: f32| [0, 1, 2, 3].map(|c| if c < 3 { (color[c] as f32 * share) as u8 } else { 255 });
    // From the sides to the middle, that is before them.
    for n in [0, 6, 1, 5, 2, 4, 3] {
        let aside = 2.0 * n as f32 / (PETALS - 1) as f32 - 1.0;
        let angle = aside * (0.6 + 1.5 * open);
        let (sin, cos) = angle.sin_cos();
        let (long, wide) = (11.0 - 1.0 * open, 2.3 + 0.5 * open);
        let at = |far: f32, off: f32| on(heart.0 + far * sin + off * cos, heart.1 - far * cos + off * sin);
        let petal = |more: f32| {
            let (long, wide) = (long + more, wide + more);
            vec![at(-more, 0.0), at(0.45 * long, wide), at(0.8 * long, 0.7 * wide), at(long, 0.0)]
                .into_iter()
                .chain([at(0.8 * long, -0.7 * wide), at(0.45 * long, -wide)])
                .collect()
        };
        let light = 0.8 + 0.2 * open - 0.15 * aside.abs();
        parts.push(Part { shape: Shape::Fan(petal(0.7)), color: INK });
        parts.push(Part { shape: Shape::Fan(petal(0.0)), color: shade(light) });
    }
    if open > 0.6 {
        parts.push(Part { shape: Shape::Disc(on(heart.0, heart.1), 2.6 * k), color: FLAME });
    }
}

/// What a furnace spits, and the Bonnacon: blue is frost, red is an ember, `projectile_look`
/// over it.
pub fn frost_and_embers(arena: &Arena) -> Vec<Part> {
    let beast = arena.boss().is_some_and(|b| b.kind().name() == "THE BONNACON" && b.is_awake());
    let mut parts = Vec::new();
    for p in arena.projectiles().iter().filter(|p| beast || p.of_a_furnace().is_some()) {
        let ((x, y), r) = (p.at, p.radius());
        if p.color == SHOT_LEVELS[0] {
            for n in 0..6 {
                let (sin, cos) = (TAU * n as f32 / 6.0 + 0.012 * arena.tick() as f32).sin_cos();
                let at = |far: f32, off: f32| (x + far * cos - off * sin, y + far * sin + off * cos);
                let (tip, fork) = (at(r + 5.0, 0.0), at(r + 2.2, 0.0));
                for (half, color) in [(1.0, INK), (0.5, FROST)] {
                    parts.push(stroke(at(r, 0.0), tip, half, color));
                    parts.push(stroke(fork, at(r + 4.0, 2.0), half, color));
                    parts.push(stroke(fork, at(r + 4.0, -2.0), half, color));
                }
            }
        } else if p.color == SHOT_LEVELS[2] {
            // It leaves sparks behind.
            let fast = p.velocity.0.hypot(p.velocity.1).max(1e-3);
            let (ux, uy) = (p.velocity.0 / fast, p.velocity.1 / fast);
            for n in 0..5 {
                let age = (arena.tick() as f32 * 0.02 + 0.2 * n as f32).fract();
                let (back, off) = (r + 12.0 * age, (n as f32 - 2.0) * 1.6 * (0.6 + age));
                let at = (x - back * ux - off * uy, y - back * uy + off * ux);
                let [red, green, blue, _] = if n % 2 == 0 { MOLTEN } else { EMBER };
                let color = [red, green, blue, (230.0 * (1.0 - age)) as u8];
                parts.push(Part { shape: Shape::Disc(at, 1.5 * (1.0 - 0.6 * age)), color });
            }
        }
    }
    parts
}

/// How a door shows the lamps and the irons it waits for. Lamps: one under the other, each with
/// the flame it has to have or without; those that are right are ticked. Irons: the gate that
/// hangs from them, and a plate for each.
pub(super) fn on_a_door((x0, y0, x1, y1): Rect, signs: &[(Sign, bool)], parts: &mut Vec<Part>) {
    let (w, h) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let (thick, long) = (w.min(h), w.max(h));
    let (x0, y0) = (x0 as f32, y0 as f32);
    let at = |a: f32, b: f32| if w <= h { (x0 + a, y0 + b) } else { (x0 + b, y0 + a) };
    let irons: Vec<bool> = signs.iter().filter(|s| s.0 == Sign::Iron).map(|s| s.1).collect();
    if !irons.is_empty() {
        let (k, stretch) = (thick / 12.0, long / 24.0);
        let on = |a: f32, b: f32| at(thick / 2.0 + 0.9 * k * a, long / 2.0 + stretch * b);
        bars(on, 0.9 * k, EmberHeat::Cold { warm: 0.0 }, parts);
    }
    for (n, &done) in irons.iter().enumerate() {
        let (x, y) = at(thick / 2.0, long * (n as f32 + 0.5) / irons.len() as f32);
        parts.push(block((x - 4.6, y - 2.9), (x + 4.6, y + 2.9), INK));
        parts.push(block((x - 3.9, y - 2.2), (x + 3.9, y + 2.2), PLATE));
        if done {
            tick((x, y), 2.4, parts);
        } else {
            let red = SHOT_LEVELS[2];
            wave((x - 3.0, y), (x + 3.0, y), waves_of(red), 1.2, 0.5, shot_color(red), 0.0, parts);
        }
    }
    let lamps: Vec<(bool, bool)> = signs
        .iter()
        .filter_map(|&(sign, done)| if let Sign::Lamp { lit } = sign { Some((lit, done)) } else { None })
        .collect();
    let apart = long / lamps.len().max(1) as f32;
    let k = (apart / 30.0).min(0.36);
    for (n, &(lit, done)) in lamps.iter().enumerate() {
        let (x, y) = at(thick / 2.0, apart * (n as f32 + 0.5));
        let aside = if done { 1.6 } else { 0.0 };
        if lit {
            parts.push(Part { shape: Shape::Disc((x - aside, y), 16.0 * k), color: [233, 207, 152, 50] });
        }
        lamp(|a, b| (x - aside + k * a, y + k * b), k, if lit { 1.0 } else { 0.0 }, parts);
        if done {
            tick((x + 2.6, y + 0.4), 1.5, parts);
        }
    }
}

/// It is as it has to be.
fn tick((x, y): Point, size: f32, parts: &mut Vec<Part>) {
    let points = [(x - size, y), (x - 0.3 * size, y + 0.8 * size), (x + size, y - 0.9 * size)];
    for (half, color) in [(1.0, DARK), (0.5, PLAYER)] {
        parts.push(stroke(points[0], points[1], half, color));
        parts.push(stroke(points[1], points[2], half, color));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::{Ember, Input, Temper};
    use sim::map::Map;

    const LAMP: Rect = (200, 138, 224, 162);

    /// The ship before a lamp that burns and should not.
    fn arena() -> Arena {
        let all = vec![Structure::vat(LAMP), Structure::door((20, 20, 32, 44), 1)];
        let mut map = Map::one_screen((150.0, 150.0), all);
        let temper = Temper::Lamp { lit: true, wanted: false };
        map.embers = vec![Ember { room: (0, 0, 480, 300), body: 0, lock: 1, temper }];
        Arena::from_map(&map)
    }

    fn count(parts: &[Part], color: [u8; 4]) -> usize {
        parts.iter().filter(|p| p.color == color).count()
    }

    #[test]
    fn a_lamp_shows_its_flame_and_a_white_frame_once_it_is_right() {
        let mut a = arena();
        let look = |a: &Arena| {
            let mut parts = Vec::new();
            embers(a, (0.0, 0.0, 480.0, 300.0), &mut parts);
            (count(&parts, LIT_GLASS), count(&parts, PLAYER))
        };
        assert_eq!(look(&a), (1, 0));
        (0..360).for_each(|_| drop(a.step(Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() })));
        assert_eq!(look(&a), (0, 4));
    }

    #[test]
    fn a_door_shows_each_lamp_as_it_has_to_be_and_ticks_those_that_are() {
        for door in [(20, 20, 32, 44), (20, 20, 44, 32)] {
            let signs = [(Sign::Lamp { lit: true }, true), (Sign::Lamp { lit: false }, false)];
            let mut parts = Vec::new();
            on_a_door(door, &signs, &mut parts);
            assert_eq!((count(&parts, LIT_GLASS), count(&parts, GLASS), count(&parts, PLAYER)), (1, 1, 2), "{door:?}");
        }
    }
}
