// SPDX-License-Identifier: GPL-3.0-or-later
//! What is in the way: vines and their roots, jaws, the bird on its perch.

use super::Theme;
use super::devices::WARNS;
use super::things::DARK;
use crate::colors::{palette, shot_color};
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Jaws, Vane};
use sim::structure::Structure;
use std::f32::consts::{FRAC_PI_2, TAU};

const STEM: [u8; 4] = [20, 44, 92, 255];
const LEAF: [u8; 4] = [120, 168, 255, 255];
const BONE: [u8; 4] = [211, 214, 224, 255];

/// All of it, but the bird, that is drawn with the vanes.
pub(super) fn hazards(arena: &Arena, theme: Theme, view: View, parts: &mut Vec<Part>) {
    for (v, bare) in arena.vines() {
        let (body, root) = (&arena.structures()[v.body], &arena.structures()[v.root]);
        if !body.is_broken() && is_near(view, body.center()) {
            vine(body, arena.tick(), parts);
        }
        if is_near(view, root.center()) {
            bare_root(root, bare, arena.tick(), parts);
        }
    }
    for (j, near) in arena.jaws() {
        let Some((near, blinks)) = near.filter(|_| is_near(view, j.out)) else { continue };
        jaws(arena, &j, near, blinks, theme, parts);
    }
}

/// Two stems twisted along it, thorns and leaves.
fn vine(s: &Structure, tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds();
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let flat = x1 - x0 >= y1 - y0;
    let (long, thick) = if flat { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
    let at = |along: f32, off: f32| {
        if flat { (x0 + along, (y0 + y1) / 2.0 + off) } else { ((x0 + x1) / 2.0 + off, y0 + along) }
    };
    let breath = (tick as f32 * 0.02).sin() * 0.4;
    for side in [0.0f32, TAU / 2.0] {
        let bend = |a: f32| (0.26 * thick + breath) * (a * 0.16 + side).sin();
        let steps = (long / 4.0) as usize;
        for k in 0..steps {
            let (a, b) = (k as f32 * long / steps as f32, (k + 1) as f32 * long / steps as f32);
            parts.push(stroke(at(a, bend(a)), at(b, bend(b)), 1.5, STEM));
        }
    }
    for k in 0..(long / 9.0) as usize {
        let along = 5.0 + 9.0 * k as f32;
        let way = if k % 2 == 0 { 1.0 } else { -1.0 };
        let tip = 0.62 * thick * way;
        let leaf = vec![at(along - 2.0, 0.1 * tip), at(along + 1.0, tip), at(along + 2.6, 0.2 * tip)];
        parts.push(Part { shape: Shape::Fan(leaf), color: LEAF });
    }
}

/// While it is bare, a ring that closes round it, and beats faster as time goes; dull
/// before that.
fn bare_root(s: &Structure, bare: Option<f32>, tick: u64, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds();
    let radius = 0.6 * ((x1 - x0).max(y1 - y0)) as f32;
    if s.is_on() {
        return;
    }
    let Some(left) = bare else {
        let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|(x, y)| (x as f32, y as f32));
        parts.push(Part { shape: Shape::Fan(corners.into()), color: [10, 10, 16, 120] });
        return;
    };
    let Some(trigger) = s.as_trigger() else { return };
    let [r, g, b, _] = shot_color(trigger.color);
    let beat = 0.5 + 0.5 * (tick as f32 * (0.05 + 0.2 * (1.0 - left))).sin();
    let from = -FRAC_PI_2;
    arc(s.center(), radius + 4.0, (from, from + TAU), 0.4, [r, g, b, 70], parts);
    arc(s.center(), radius + 4.0, (from, from + TAU * left), 1.1, [255, 235, 225, 255], parts);
    arc(s.center(), radius + 7.5 + 1.5 * beat, (0.0, TAU), 0.6, [r, g, b, (90.0 + 140.0 * beat) as u8], parts);
}

/// Teeth along the slit; they lean in, then blink, as someone stays behind them.
fn jaws(arena: &Arena, j: &Jaws, near: f32, blinks: bool, theme: Theme, parts: &mut Vec<Part>) {
    let edge = theme.edge(palette()).map(|c| c as u8);
    let blinks = blinks && (arena.tick() / 12).is_multiple_of(2);
    let color = if blinks || near > 1.0 { [WARNS[0], WARNS[1], WARNS[2], 255] } else { BONE };
    let bounds = |i: usize| {
        let (x0, y0, x1, y1) = arena.structures()[i].bounds();
        (x0 as f32, y0 as f32, x1 as f32, y1 as f32)
    };
    let slit = bounds(j.tongue);
    let middle = ((slit.0 + slit.2) / 2.0, (slit.1 + slit.3) / 2.0);
    for leaf in j.leaves {
        let (x0, y0, x1, y1) = bounds(leaf);
        // Its gum, then a row of teeth on both faces, longer near the slit.
        let flat = x1 - x0 >= y1 - y0;
        let long = if flat { x1 - x0 } else { y1 - y0 };
        for k in 0..(long / 6.0) as usize {
            let along = 3.0 + 6.0 * k as f32;
            let at = if flat { (x0 + along, middle.1) } else { (middle.0, y0 + along) };
            let far = (at.0 - middle.0).hypot(at.1 - middle.1);
            let tall = 2.5 + 3.5 * (1.0 - far / (long + 8.0)).max(0.0) + 1.5 * near.min(1.0);
            let half = if flat { (y1 - y0) / 2.0 } else { (x1 - x0) / 2.0 };
            for side in [-1.0, 1.0] {
                let tooth = if flat {
                    vec![
                        (at.0 - 2.4, at.1 + side * half),
                        (at.0, at.1 + side * (half + tall)),
                        (at.0 + 2.4, at.1 + side * half),
                    ]
                } else {
                    vec![
                        (at.0 + side * half, at.1 - 2.4),
                        (at.0 + side * (half + tall), at.1),
                        (at.0 + side * half, at.1 + 2.4),
                    ]
                };
                parts.push(Part { shape: Shape::Fan(tooth), color });
            }
        }
        // The two that lean over the slit.
        let toward = ((x0 + x1) / 2.0 - middle.0, (y0 + y1) / 2.0 - middle.1);
        let lean = 1.0 + 3.0 * near.min(1.0);
        let (ux, uy) = if flat { (toward.0.signum(), 0.0) } else { (0.0, toward.1.signum()) };
        let half = if flat { (slit.2 - slit.0) / 2.0 } else { (slit.3 - slit.1) / 2.0 };
        let (deep_x, deep_y) = if flat { (0.0, (y1 - y0) / 2.0) } else { ((x1 - x0) / 2.0, 0.0) };
        for side in [-0.5, 0.5] {
            let root = (middle.0 + ux * half + 2.0 * side * deep_x, middle.1 + uy * half + 2.0 * side * deep_y);
            let base = |o: f32| (root.0 - o * uy, root.1 + o * ux);
            let tip = (root.0 - ux * lean, root.1 - uy * lean);
            parts.push(Part { shape: Shape::Fan(vec![base(-2.0), tip, base(2.0)]), color });
        }
    }
    if near > 1.0 {
        // Shut: what fills the slit is theirs too.
        let [r, g, b] = edge;
        parts.push(stroke((slit.0, middle.1), (slit.2, middle.1), 1.0, [r, g, b, 255]));
    }
}

/// Seen from above: a beak and an eye before its wings of bone, its feathers behind; once
/// its trigger is on, it bows its head.
pub(super) fn bird(v: Vane, is_still: bool, tick: u64, parts: &mut Vec<Part>) {
    let (sin, cos) = v.angle.sin_cos();
    let on = |ahead: f32, aside: f32| (v.at.0 + ahead * cos - aside * sin, v.at.1 + ahead * sin + aside * cos);
    let ahead = if is_still { 4.0 } else { 12.0 + 0.8 * (tick as f32 * 0.07).sin() };
    parts.push(stroke(on(-12.0, 0.0), on(ahead - 4.0, 0.0), 6.4, DARK));
    parts.push(stroke(on(-12.0, 0.0), on(ahead - 4.0, 0.0), 5.4, BONE));
    // Feathers of its wings, over the bone.
    for k in 0..5 {
        for side in [-1.0f32, 1.0] {
            let aside = side * (6.0 + 4.2 * k as f32);
            parts.push(stroke(
                on(-8.0, aside),
                on(-16.0 + 0.6 * k as f32, aside + 1.2 * side),
                0.9,
                [150, 154, 172, 255],
            ));
        }
    }
    parts.push(Part { shape: Shape::Disc(on(ahead, 0.0), 6.0), color: DARK });
    parts.push(Part { shape: Shape::Disc(on(ahead, 0.0), 5.0), color: BONE });
    let beak = vec![on(ahead + 3.5, -2.8), on(ahead + 13.0, 0.0), on(ahead + 3.5, 2.8)];
    parts.push(Part { shape: Shape::Fan(beak), color: if is_still { [107, 111, 128, 255] } else { PLAYER } });
    for side in [-2.4, 2.4] {
        let eye: Point = on(ahead + 1.6, side);
        parts.push(Part { shape: Shape::Disc(eye, 1.1), color: DARK });
    }
}
