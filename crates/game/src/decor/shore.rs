// SPDX-License-Identifier: GPL-3.0-or-later
//! What the drowned shore is made of: lanterns on the water, water that runs, conches
//! in the rock.

use super::frost;
use super::things::{DARK, wave, waves_of};
use crate::colors::shot_color;
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::SPEED;
use sim::arena::{Arena, PEARLS, Shell, Song};
use sim::structure::outward;
use sim::tuning::{CURRENT_RUNS, SHOT_LEVELS, WAVE_STEPS_PER_TICK};
use std::f32::consts::TAU;

const CORK: [u8; 4] = [118, 108, 92, 255];
/// Running water, and what floats on it.
const WATER: [u8; 4] = [70, 130, 150, 46];
const FOAM: [u8; 4] = [170, 215, 225, 130];
const SHELL: [u8; 4] = [232, 219, 204, 255];
const SHELL_LINE: [u8; 4] = [150, 128, 116, 255];
const SHELL_SHUT: [u8; 4] = [128, 124, 124, 255];
const SHELL_SHUT_LINE: [u8; 4] = [84, 80, 82, 255];
/// A socket that waits, and the one the next pearl goes in.
const HOLLOW: [u8; 4] = [96, 82, 78, 255];
const NEXT: [u8; 4] = [40, 34, 36, 255];
const DULL: [u8; 4] = [52, 58, 66, 255];
/// How far the rings of a lantern show, in cells.
const RINGS: f32 = 70.0;

/// What the lanterns light: a color crosses it halfway to theirs. As far as it is so, the ground
/// has their color, a little more toward them.
pub(super) fn light(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    /// How bright the ground is at most, and how wide the squares it is drawn by are, in cells.
    const BRIGHT: f32 = 44.0;
    const SQUARE: usize = 6;
    if !arena.lanterns().any(|(_, lit)| lit) {
        return;
    }
    let inside = |v: f32, most: usize| (v.max(0.0) as usize / SQUARE * SQUARE).min(most.saturating_sub(1));
    let rows = inside(view.1, arena.height())..arena.height().min(view.3.max(0.0) as usize + SQUARE);
    for y in rows.step_by(SQUARE) {
        let columns = inside(view.0, arena.width())..arena.width().min(view.2.max(0.0) as usize + SQUARE);
        for x in columns.step_by(SQUARE) {
            let half = SQUARE / 2;
            for (color, light) in arena.light_at(x + half, y + half).filter(|l| l.1 > 0.01) {
                let [r, g, b, _] = shot_color(color);
                let bright = (BRIGHT * light / (light + 0.35)) as u8;
                let (x0, y0, x1, y1) = (x as f32, y as f32, (x + SQUARE) as f32, (y + SQUARE) as f32);
                let square = Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]);
                parts.push(Part { shape: square, color: [r, g, b, bright] });
            }
        }
    }
}

/// The lanterns: a lamp on a ring of cork, that rocks; lit, its light breathes, and rings run
/// out of it, as far apart as its wave is long. The sign on its glass is that of its color.
pub(super) fn lanterns(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (lantern, lit) in arena.lanterns().filter(|(l, _)| is_near(view, l.at)) {
        let t = arena.tick() as f32;
        let rocks = lantern.at.0 + lantern.at.1;
        let at = (lantern.at.0 + 0.6 * (0.017 * t + rocks).sin(), lantern.at.1 + 0.5 * (0.023 * t + rocks).cos());
        let [r, g, b, _] = shot_color(lantern.color);
        let disc = |radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
        if lit {
            let breath = 0.5 + 0.5 * (0.05 * t).sin();
            for (radius, light) in [(17.0, 34), (12.5, 52)] {
                parts.push(disc(radius + 1.5 * breath, [r, g, b, light]));
            }
            let first = (SPEED * WAVE_STEPS_PER_TICK as f32 * t).rem_euclid(lantern.color);
            let rings = std::iter::successors(Some(first), |far| Some(far + lantern.color));
            for far in rings.take_while(|&far| far < RINGS).filter(|&far| far > 8.0) {
                arc(at, far, (0.0, TAU), 0.6, [r, g, b, (190.0 * (1.0 - far / RINGS)) as u8], parts);
            }
        }
        parts.extend([disc(8.6, DARK), disc(7.8, CORK), disc(6.0, DARK)]);
        for k in 0..6 {
            // The rope round the cork.
            let (sin, cos) = (TAU * k as f32 / 6.0 + 0.004 * t).sin_cos();
            let on = |far: f32| (at.0 + far * cos, at.1 + far * sin);
            parts.push(stroke(on(6.1), on(7.9), 0.5, PLAYER));
        }
        // An aurora: its veil, that goes to its next color in the last second.
        if let Some(next) = arena.next_light(lantern).filter(|_| lit) {
            let ([r2, g2, b2, _], share) = (shot_color(next.0), next.1);
            let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * share) as u8;
            let on = |k: f32| (at.0 + k, at.1 + 0.12 * k * (0.02 * k + 0.01 * t).sin() + 2.0);
            frost::veil(arena.tick(), on, 34.0, [mix(r, r2), mix(g, g2), mix(b, b2), 255], parts);
        }
        parts.push(disc(5.4, if lit { [r, g, b, 255] } else { DULL }));
        sign(at, lantern.color, if lit { DARK } else { [r, g, b, 200] }, parts);
    }
}

/// Running water: a sheet a little lighter than the ground, streaks that run on it, and marks
/// along its middle that point the way.
pub(super) fn currents(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for current in arena.currents() {
        let (x0, y0, x1, y1) = current.bounds;
        let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
        if x1 < view.0 || y1 < view.1 || x0 > view.2 || y0 > view.3 {
            continue;
        }
        parts.push(Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color: WATER });
        let (ux, uy) = outward(current.way);
        let (long, wide) = if ux != 0.0 { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
        let from = (if ux < 0.0 { x1 } else { x0 }, if uy < 0.0 { y1 } else { y0 });
        // So far along it, so far across.
        let on = |along: f32, across: f32| {
            (from.0 + along * ux + across * uy.abs(), from.1 + along * uy + across * ux.abs())
        };
        let ran = CURRENT_RUNS * arena.tick() as f32;
        for k in 0..(long * wide / 260.0) as usize {
            let toss = |salt: f32| (k as f32 * salt).fract();
            let head = (toss(0.754_877) * long + ran * (0.8 + 0.4 * toss(0.381_966))) % long;
            let across = 1.0 + toss(0.618_034) * (wide - 2.0);
            let tail = (head - 9.0 - 9.0 * toss(0.236_068)).max(0.0);
            parts.push(stroke(on(tail, across), on(head, across), 0.35, FOAM));
        }
        let apart = 26.0;
        for k in 0..=(long / apart) as usize {
            let at = (k as f32 * apart + 0.4 * ran) % long;
            let light = (150.0 * (at.min(long - at) / 14.0).min(1.0)) as u8;
            for side in [-5.0, 5.0] {
                let color = [FOAM[0], FOAM[1], FOAM[2], light];
                parts.push(stroke(on((at - 4.0).max(0.0), wide / 2.0 + side), on(at, wide / 2.0), 0.7, color));
            }
        }
    }
}

/// The locks in rings: under the one that is bare, the next ones, one in the other, each with
/// its sign on its upper band. One that sings is gray, but for the note it sings.
pub(super) fn rings(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    const BAND: f32 = 4.6;
    const GRAY: [u8; 4] = [70, 76, 86, 255];
    for (i, under, song) in arena.rings() {
        let s = &arena.structures()[i];
        let Some(trigger) = s.as_trigger().filter(|_| is_near(view, s.center())) else { continue };
        let ((x, y), (x0, _, x1, _)) = (s.center(), s.bounds());
        let half = (x1 - x0) as f32 / 2.0;
        let all: Vec<f32> = std::iter::once(trigger.color).chain(under.iter().copied()).collect();
        let square = |half: f32, color| Part {
            shape: Shape::Fan(vec![
                (x - half, y - half),
                (x + half, y - half),
                (x + half, y + half),
                (x - half, y + half),
            ]),
            color,
        };
        for (k, &color) in all.iter().enumerate() {
            let shown = match song {
                Song::Written => true,
                Song::Silent => false,
                Song::Note(n) => n == k,
            };
            let out = half - BAND * k as f32;
            if out < 1.5 {
                break;
            }
            let hue = if shown { shot_color(color) } else { GRAY };
            parts.push(square(out, DARK));
            parts.push(square(out - 0.7, hue));
            if shown {
                let up = if k + 1 == all.len() { y } else { y - out + 0.7 + (BAND - 0.7) / 2.0 };
                let wide = (out - 1.4).min(5.0);
                wave((x - wide, up), (x + wide, up), waves_of(color), 1.3, 0.5, DARK, 0.0, parts);
            }
        }
    }
}

/// The conches: a shell that plugs a hole in the rock, its mouth on the side it throws from; on
/// its back, a socket for each pearl. A blue pearl is small, a red one large, each with its
/// sign. Shut, it is dull; about to throw, it shakes, and its mouth fills with what is coming.
pub(super) fn conches(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    for (conch, pearls, shell) in arena.conches() {
        let s = &arena.structures()[conch.body];
        if !is_near(view, s.center()) {
            continue;
        }
        let t = arena.tick() as f32;
        let (x0, y0, x1, y1) = s.bounds();
        let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
        parts.push(Part { shape: Shape::Fan(vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]), color: DARK });
        let shakes = |salt: f32| match shell {
            Shell::Shakes { near, .. } => (0.4 + 1.2 * near) * (1.1 * t + salt).sin(),
            _ => 0.0,
        };
        let (x, y) = (s.center().0 + shakes(0.0), s.center().1 + shakes(2.0));
        let (ux, uy) = outward(conch.mouth);
        let on = |ahead: f32, aside: f32| (x + ahead * ux - aside * uy, y + ahead * uy + aside * ux);
        let half = (x1 - x0).min(y1 - y0) / 2.0;
        let is_shut = shell == Shell::Shut;
        let (pale, line) = if is_shut { (SHELL_SHUT, SHELL_SHUT_LINE) } else { (SHELL, SHELL_LINE) };
        let disc = |at: Point, radius: f32, color| Part { shape: Shape::Disc(at, radius), color };
        // A trumpet toward its mouth, and the round of its turns, one in the other.
        let trumpet = |out: f32| {
            let (wide, near) = (0.92 * half + out, 0.45 * half + out);
            Shape::Fan(vec![on(half + out, -wide), on(half + out, wide), on(-0.1 * half, near), on(-0.1 * half, -near)])
        };
        let heart = on(-0.12 * half, 0.0);
        for (out, color) in [(0.0, line), (-1.0, pale)] {
            parts.push(Part { shape: trumpet(out), color });
            parts.push(disc(heart, 0.86 * half + out, color));
        }
        // Its ribs on the trumpet, then the spiral, from the rim to the heart.
        for side in [-0.66, -0.24, 0.24, 0.66] {
            parts.push(stroke(on(0.66 * half, 0.8 * side * half), on(0.95 * half, side * half), 0.4, line));
        }
        const STEPS: usize = 34;
        let spiral = |k: usize| {
            let along = k as f32 / STEPS as f32;
            let far = 0.8 * half * (1.0 - along).powf(0.8);
            let (sin, cos) = (0.9 + 2.3 * TAU * along).sin_cos();
            on(-0.12 * half + far * cos, far * sin)
        };
        parts.extend((0..STEPS).map(|k| stroke(spiral(k), spiral(k + 1), 0.55, line)));
        // Where shots go in: lips, ajar or shut.
        let gap = if shell == Shell::Open { 2.6 + 0.5 * (0.04 * t).sin() } else { 0.0 };
        for side in [-1.0, 1.0] {
            parts.push(stroke(on(-half, side * 0.55 * half), on(-half, side * gap), 1.1, pale));
        }
        // Its mouth: dark, then in the color it is about to throw.
        let mouth = [on(half - 0.2, -0.8 * half), on(half - 0.2, 0.8 * half)];
        parts.push(stroke(mouth[0], mouth[1], 2.4, DARK));
        if let Shell::Shakes { color, near } = shell {
            let [r, g, b, _] = shot_color(color);
            parts.push(disc((x, y), half * (1.1 + 0.5 * near), [r, g, b, (90.0 * near) as u8]));
            let wide = 0.8 * half * (0.3 + 0.7 * near);
            parts.push(stroke(on(half - 0.2, -wide), on(half - 0.2, wide), 1.9, [r, g, b, 255]));
            // The color to come, over the pearls that make it.
            let at = on(0.5 * half, 0.0);
            parts.extend([disc(at, 4.2, DARK), disc(at, 3.6, [r, g, b, 255])]);
            wave((at.0 - 2.6, at.1), (at.0 + 2.6, at.1), waves_of(color), 1.4, 0.5, DARK, 0.0, parts);
        }
        for k in 0..PEARLS {
            // On the outer turn, round the back.
            let (sin, cos) = (std::f32::consts::PI + 1.05 * (k as f32 - 1.0)).sin_cos();
            let at = on(-0.12 * half + 0.56 * half * cos, 0.56 * half * sin);
            let next = k == pearls.len() && !is_shut;
            let beat = if next { 0.5 + 0.5 * (0.07 * t).sin() } else { 0.0 };
            parts.extend([disc(at, 3.5 + 0.5 * beat, line), disc(at, 2.9, if next { NEXT } else { HOLLOW })]);
            // The next one grows as it is fed: a shot too weak or aside is not for nothing.
            let (pearl, formed) = match pearls.get(k) {
                Some(&pearl) => (pearl, 1.0),
                None if next => arena.forming_pearl(conch),
                None => continue,
            };
            let small = pearl == SHOT_LEVELS[0];
            parts.push(disc(at, formed.sqrt() * if small { 2.3 } else { 3.1 }, shot_color(pearl)));
            if formed < 1.0 {
                continue;
            }
            let half = if small { 1.6 } else { 2.2 };
            wave((at.0 - half, at.1), (at.0 + half, at.1), waves_of(pearl), 1.1, 0.32, PLAYER, 0.0, parts);
        }
    }
}

/// The sign of a color: so many waves.
fn sign((x, y): Point, color: f32, ink: [u8; 4], parts: &mut Vec<Part>) {
    wave((x - 3.6, y), (x + 3.6, y), waves_of(color), 1.8, 0.65, ink, 0.0, parts);
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Lantern;
    use sim::map::Map;
    use sim::structure::Structure;

    #[test]
    fn a_lantern_only_shines_once_it_is_lit() {
        let shines = |lock| {
            let trigger = Structure::trigger((400, 250, 424, 274), SHOT_LEVELS[0], 3);
            let mut map = Map::one_screen((150.0, 150.0), vec![trigger]);
            map.lanterns =
                vec![Lantern { room: (6, 6, 474, 294), at: (216.0, 72.0), color: SHOT_LEVELS[2], lock, turns: None }];
            let mut parts = Vec::new();
            lanterns(&Arena::from_map(&map), (0.0, 0.0, 480.0, 300.0), &mut parts);
            let halo = |p: &Part| matches!(p.shape, Shape::Disc(_, r) if r > 10.0);
            (parts.iter().any(halo), parts.len() > 8)
        };
        assert_eq!([shines(None), shines(Some(3))], [(true, true), (false, true)]);
    }
}
