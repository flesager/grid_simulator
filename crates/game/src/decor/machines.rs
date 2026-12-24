// SPDX-License-Identifier: GPL-3.0-or-later
//! The machines of the rooms: furnaces and their lamps, small trains on their rails, vats
//! and their two columns.

use super::Theme;
use super::things::{BRONZE, DARK, wave, waves_of};
use crate::colors::{palette, shot_color};
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, is_near, stroke};
use sim::arena::{Arena, FurnaceLook, TrainLook, Vat};
use sim::structure::outward;
use sim::tuning::{SHOT_LEVELS, VAT_CLOSE};

/// What is out, or empty.
const DULL: [u8; 4] = [70, 70, 84, 255];
const IRON: [u8; 4] = [46, 48, 60, 255];

fn hue(color: f32, alpha: u8) -> [u8; 4] {
    let [r, g, b, _] = shot_color(color);
    [r, g, b, alpha]
}

/// The rails, under all that stands and flies.
pub(super) fn rails(arena: &Arena, theme: Theme, view: View, parts: &mut Vec<Part>) {
    const PIECE: usize = 8;
    const APART: f32 = 6.5;
    let [r, g, b] = theme.edge(palette()).map(|c| (0.55 * c) as u8);
    for train in arena.trains() {
        let count = train.rails.len();
        for k in (0..count).step_by(PIECE) {
            let (from, to) = (train.rails[k], train.rails[(k + PIECE) % count]);
            if !is_near(view, from) {
                continue;
            }
            let long = (to.0 - from.0).hypot(to.1 - from.1).max(0.1);
            let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
            let beside = |(x, y): Point, off: f32| (x - off * uy, y + off * ux);
            parts.push(stroke(beside(from, -APART - 2.5), beside(from, APART + 2.5), 0.9, [r / 2, g / 2, b / 2, 255]));
            for side in [-APART, APART] {
                parts.push(stroke(beside(from, side), beside(to, side), 0.6, [r, g, b, 255]));
            }
        }
    }
}

/// All of them, but the rails.
pub(super) fn machines(arena: &Arena, view: View, parts: &mut Vec<Part>) {
    let near = |(x0, y0, x1, y1): (usize, usize, usize, usize)| {
        is_near(view, ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0))
    };
    for f in arena.furnaces().filter(|f| near(f.bounds)) {
        furnace(&f, arena.tick(), parts);
    }
    for train in arena.trains() {
        small_train(&train, arena.tick(), parts);
    }
    for vat in arena.vats().iter().filter(|v| near(arena.structures()[v.body].bounds())) {
        columns(arena, vat, parts);
    }
}

/// Its mouth, in the color of the ball to come, that swells before it does; over it, a lamp
/// for each ball, lit once it is broken.
fn furnace(f: &FurnaceLook, tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = f.bounds;
    let (x, y) = ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0);
    let (ux, uy) = outward(f.spits);
    let (deep, wide) = if ux != 0.0 {
        ((x1 - x0) as f32 / 2.0, (y1 - y0) as f32 / 2.0)
    } else {
        ((y1 - y0) as f32 / 2.0, (x1 - x0) as f32 / 2.0)
    };
    let on = |ahead: f32, aside: f32| (x + ahead * ux - aside * uy, y + ahead * uy + aside * ux);
    let block = |a0: f32, b0: f32, a1: f32, b1: f32, color| Part {
        shape: Shape::Fan(vec![on(a0, b0), on(a1, b0), on(a1, b1), on(a0, b1)]),
        color,
    };
    // Its body goes back into the rock.
    parts.push(block(-deep - 9.0, -wide, deep, wide, DARK));
    parts.push(block(-deep - 8.0, -wide + 1.0, deep - 0.8, wide - 1.0, IRON));
    let next = f.colors.get(f.lit).copied();
    let mouth = on(deep - 3.0, 0.0);
    match next {
        Some(color) => {
            let beats = if f.soon > 0.0 { 0.5 + 0.5 * (tick as f32 * 0.25).sin() } else { 0.0 };
            let radius = 7.5 + 2.5 * f.soon * beats;
            parts.push(Part {
                shape: Shape::Disc(mouth, radius + 3.0),
                color: hue(color, (60.0 + 120.0 * f.soon) as u8),
            });
            parts.push(Part { shape: Shape::Disc(mouth, radius), color: hue(color, 255) });
            parts.push(Part { shape: Shape::Disc(mouth, radius - 2.2), color: DARK });
            let half = 4.4;
            wave((mouth.0 - half, mouth.1), (mouth.0 + half, mouth.1), waves_of(color), 1.6, 0.5, PLAYER, 0.0, parts);
        }
        None => {
            parts.push(Part { shape: Shape::Disc(mouth, 8.0), color: DULL });
            parts.push(Part { shape: Shape::Disc(mouth, 6.0), color: DARK });
        }
    }
    let count = f.colors.len();
    for (k, &color) in f.colors.iter().enumerate() {
        let at = on(-deep - 3.5, (k as f32 - (count as f32 - 1.0) / 2.0) * 7.0);
        let lit = k < f.lit;
        parts.push(Part { shape: Shape::Disc(at, 2.8), color: if lit { PLAYER } else { DARK } });
        parts.push(Part { shape: Shape::Disc(at, 1.9), color: if lit { hue(color, 255) } else { DULL } });
    }
}

/// Over its walls: a chimney, a lantern before it, and a roof on each wagon.
fn small_train(train: &TrainLook, tick: u64, parts: &mut Vec<Part>) {
    let ((x, y), way) = train.engine;
    let (sin, cos) = way.sin_cos();
    let on = |ahead: f32, aside: f32| (x + ahead * cos - aside * sin, y + ahead * sin + aside * cos);
    if train.runs {
        // Its light, far before it: do not stand there.
        for (far, light) in [(46.0, 26), (34.0, 34), (22.0, 46)] {
            let fan = vec![
                on(12.0, -4.0),
                on(12.0 + far, -0.36 * far - 4.0),
                on(12.0 + far, 0.36 * far + 4.0),
                on(12.0, 4.0),
            ];
            parts.push(Part { shape: Shape::Fan(fan), color: [255, 245, 170, light] });
        }
    }
    parts.push(stroke(on(-10.0, 0.0), on(9.0, 0.0), 6.2, DARK));
    parts.push(stroke(on(-9.6, 0.0), on(8.6, 0.0), 5.2, IRON));
    parts.push(stroke(on(-9.0, -7.0), on(-9.0, 7.0), 1.6, BRONZE));
    parts.push(Part { shape: Shape::Disc(on(4.0, 0.0), 3.2), color: BRONZE });
    parts.push(Part { shape: Shape::Disc(on(4.0, 0.0), 2.0), color: DARK });
    let lantern = if train.runs { [255, 245, 170, 255] } else { DULL };
    parts.push(Part { shape: Shape::Disc(on(11.0, 0.0), 2.2), color: lantern });
    if train.runs {
        for k in 0..4 {
            let age = ((tick as f32 * 0.008) + 0.25 * k as f32).fract();
            let (px, py) = on(4.0 - 26.0 * age, 5.0 * (age * 5.0 + k as f32).sin() * age);
            let light = (120.0 * (1.0 - age)) as u8;
            parts.push(Part { shape: Shape::Disc((px, py), 2.0 + 4.5 * age), color: [190, 194, 208, light] });
        }
    }
    for &((x, y), way) in &train.wagons {
        let (sin, cos) = way.sin_cos();
        let on = |ahead: f32, aside: f32| (x + ahead * cos - aside * sin, y + ahead * sin + aside * cos);
        parts.push(stroke(on(5.0, -8.0), on(5.0, 8.0), 1.4, IRON));
        parts.push(stroke(on(9.0, -8.0), on(9.0, 8.0), 1.0, BRONZE));
        for side in [-8.6, 8.6] {
            parts.push(stroke(on(-10.0, side), on(10.0, side), 0.8, BRONZE));
        }
    }
}

/// Two glasses side by side, always upright: blue, red; a notch for each tenth; at each
/// mark a bracket, that closes once its column is close enough.
fn columns(arena: &Arena, vat: &Vat, parts: &mut Vec<Part>) {
    let s = &arena.structures()[vat.body];
    let Some(held) = s.columns() else { return };
    let (x0, y0, x1, y1) = s.bounds();
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let block = |a: Point, b: Point, color| Part { shape: Shape::Fan(vec![a, (b.0, a.1), b, (a.0, b.1)]), color };
    parts.push(block((x0, y0), (x1, y1), IRON));
    let (low, high) = (y1 - 9.0, y0 + 3.0);
    let wide = (x1 - x0) / 2.0;
    for (k, &share) in held.iter().enumerate() {
        let color = SHOT_LEVELS[2 * k];
        let (left, right) = (x0 + k as f32 * wide + 4.0, x0 + (k + 1) as f32 * wide - 4.0);
        let at = |share: f32| low - share.min(1.0) * (low - high);
        parts.push(block((left, high), (right, low), DARK));
        if share > 0.005 {
            parts.push(block((left, at(share)), (right, low), hue(color, 225)));
            parts.push(stroke((left, at(share)), (right, at(share)), 0.6, PLAYER));
        }
        for tenth in 1..10 {
            let y = at(tenth as f32 / 10.0);
            parts.push(stroke((left, y), (left + if tenth == 5 { 3.0 } else { 1.8 }, y), 0.25, DULL));
        }
        if let Some(marks) = vat.marks {
            let done = (share - marks[k]).abs() <= VAT_CLOSE;
            let (top, bottom) = (at(marks[k] + VAT_CLOSE), at(marks[k] - VAT_CLOSE));
            let light = if done { PLAYER } else { [211, 214, 224, 200] };
            // Open to the middle, then closed on it.
            let reach = if done { (right - left) / 2.0 } else { 2.5 };
            for (side, way) in [(left, 1.0), (right, -1.0)] {
                parts.push(stroke((side - way, top), (side - way, bottom), 0.8, light));
                for y in [top, bottom] {
                    parts.push(stroke((side - way, y), (side + way * reach, y), 0.6, light));
                }
            }
        }
        let middle = (left + right) / 2.0;
        wave(
            (middle - 4.0, y1 - 4.5),
            (middle + 4.0, y1 - 4.5),
            waves_of(color),
            1.6,
            0.6,
            hue(color, 255),
            0.0,
            parts,
        );
    }
    if s.is_on() {
        for (from, to) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
            parts.push(stroke(from, to, 0.9, PLAYER));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::footprint::Side;

    #[test]
    fn a_furnace_shows_its_mouth_on_the_side_it_spits_to() {
        for spits in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
            let mut parts = Vec::new();
            let look =
                FurnaceLook { bounds: (100, 100, 130, 130), spits, colors: &[SHOT_LEVELS[0]], lit: 0, soon: 0.0 };
            furnace(&look, 0, &mut parts);
            let mouth = parts.iter().find_map(|p| match p.shape {
                Shape::Disc(at, _) if p.color == hue(SHOT_LEVELS[0], 255) => Some(at),
                _ => None,
            });
            let ((mx, my), (ux, uy)) = (mouth.expect("a mouth"), outward(spits));
            assert!((mx - 115.0) * ux + (my - 115.0) * uy > 8.0, "{spits:?}");
        }
    }
}
