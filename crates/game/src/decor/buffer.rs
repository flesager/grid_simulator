// SPDX-License-Identifier: GPL-3.0-or-later
//! The room before a boss: of a few shapes, but one knows it at once by its floor, the nest
//! where the hull comes back, and the medal of who waits behind.

use super::Theme;
use super::ground::{cut, dashes};
use super::things::DARK;
use crate::hud::PLAYER;
use crate::shapes::{Part, Point, Shape, View, along, arc, is_near, stroke};
use sim::adventure::{self, Adventure};
use sim::structure::middle;

/// The largest of the rings of the floor, in cells.
const FLOOR: f32 = 46.0;
const NEST: f32 = 15.0;
const MEDAL: f32 = 15.0;
/// The medal: what no wave hurts, and the rest.
pub(super) const DULL: [u8; 4] = [143, 147, 163, 255];
pub(super) const LIGHT: [u8; 4] = [211, 214, 224, 255];

/// Waves cut in the floor, that meet where one comes back, arrows to the door, the nest.
pub(super) fn floor(a: &Adventure, view: View, parts: &mut Vec<Part>) {
    let Some(buffer) = a.path().buffer else { return };
    let at = a.path().rooms[buffer.room].center;
    if !is_near(view, at) {
        return;
    }
    let all = (0.0, std::f32::consts::TAU);
    arc(at, FLOOR, all, 0.8, cut(0.2), parts);
    dashes(at, FLOOR - 7.0, cut(0.13), parts);
    arc(at, FLOOR - 14.0, all, 0.8, cut(0.1), parts);
    dashes(at, FLOOR - 21.0, cut(0.07), parts);
    for k in 0..24 {
        let (sin, cos) = (k as f32 * std::f32::consts::TAU / 24.0).sin_cos();
        let on = |far: f32| (at.0 + far * cos, at.1 + far * sin);
        parts.push(stroke(on(FLOOR + 2.4), on(FLOOR + if k % 6 == 0 { 5.6 } else { 4.0 }), 0.45, cut(0.16)));
    }
    if let Some(gate) = a.path().passages.iter().find(|p| p.from == buffer.room).map(|p| middle(p.gate)) {
        let far = (gate.0 - at.0).hypot(gate.1 - at.1);
        let mut ahead = FLOOR + 9.0;
        while ahead < far - 14.0 {
            for side in [-1.0, 1.0] {
                let mut arrow = along(at, gate, (ahead - 3.6, ahead, -0.55, 0.55), cut(0.25));
                if let Shape::Fan(corners) = &mut arrow.shape {
                    // Slanted back from its point.
                    let (dx, dy) = ((gate.1 - at.1) / far * 4.0 * side, -(gate.0 - at.0) / far * 4.0 * side);
                    corners[0] = (corners[0].0 + dx, corners[0].1 + dy);
                    corners[3] = (corners[3].0 + dx, corners[3].1 + dy);
                }
                parts.push(arrow);
            }
            ahead += 11.0;
        }
    }
    nest(buffer.nest, a.arena().player().hull(), parts);
}

/// Five petals, one for each hull point, that light up one after the other.
fn nest(at: Point, hull: u32, parts: &mut Vec<Part>) {
    dashes(at, NEST + 2.0, cut(0.45), parts);
    arc(at, NEST * 0.3, (0.0, std::f32::consts::TAU), 0.45, cut(0.8), parts);
    for k in 0..5 {
        let (sin, cos) = (std::f32::consts::TAU * k as f32 / 5.0 - std::f32::consts::FRAC_PI_2).sin_cos();
        let on = |(far, off): Point| (at.0 + far * cos - off * sin, at.1 + far * sin + off * cos);
        let petal = |r: f32| {
            let points = [
                (0.36, 0.0),
                (0.52, 0.15),
                (0.7, 0.2),
                (0.88, 0.13),
                (1.06, 0.0),
                (0.88, -0.13),
                (0.7, -0.2),
                (0.52, -0.15),
            ];
            let middle = 0.71;
            let points = points.map(|(far, off)| on((NEST * (middle + (far - middle) * r), NEST * off * r)));
            Shape::Fan(points.to_vec())
        };
        if hull > k {
            parts.push(Part { shape: petal(1.0), color: PLAYER });
            parts.push(stroke(on((NEST * 0.5, 0.0)), on((NEST * 0.82, 0.0)), 0.35, DULL));
        } else {
            parts.push(Part { shape: petal(1.0), color: cut(0.6) });
            parts.push(Part { shape: petal(0.78), color: [35, 36, 47, 255] });
        }
    }
}

/// The box a medal fills in the rock.
pub(super) fn medal_box(path: &sim::path_gen::PathMap) -> Option<(f32, f32, f32, f32)> {
    let ((x, y), half) = (path.buffer.as_ref()?.medal, MEDAL + 4.0);
    Some((x - half, y - half, x + half, y + half))
}

/// Who waits behind the door, cut from its own shape, set in the rock beside it.
pub(super) fn medal(a: &Adventure, theme: Theme, view: View, parts: &mut Vec<Part>) {
    let Some(buffer) = a.path().buffer.filter(|b| is_near(view, b.medal)) else { return };
    medal_of(a.level(), buffer.medal, theme, parts);
}

/// The medal of the boss of a level, there.
pub(super) fn medal_of(level: u32, (x, y): Point, theme: Theme, parts: &mut Vec<Part>) {
    let Some(boss) = adventure::boss_of(level) else { return };
    let bytes = |c: [f32; 3], by: f32| [(c[0] * by) as u8, (c[1] * by) as u8, (c[2] * by) as u8, 255];
    let (face, edge) = (bytes(theme.face(), 1.05), bytes(theme.edge(crate::colors::palette()), 1.0));
    for (radius, color) in [(1.4, DARK), (0.0, edge), (-1.4, face), (-3.0, [20, 21, 30, 255])] {
        parts.push(Part { shape: Shape::Disc((x, y), MEDAL + radius), color });
    }
    let runs = boss.silhouette();
    let (low, high) = runs.iter().fold(((usize::MAX, usize::MAX), (0, 0)), |(low, high), r| {
        ((low.0.min(r.1), low.1.min(r.0)), (high.0.max(r.2), high.1.max(r.0 + 1)))
    });
    let (w, h) = ((high.0 - low.0) as f32, (high.1 - low.1) as f32);
    let scale = 1.55 * (MEDAL - 3.0) / w.max(h);
    for (row, from, to, weak) in runs {
        let px = |c: usize| x + ((c - low.0) as f32 - w / 2.0) * scale;
        let top = y + ((row - low.1) as f32 - h / 2.0) * scale;
        let (left, right, bottom) = (px(from), px(to), top + 1.06 * scale);
        let shape = Shape::Fan(vec![(left, top), (right, top), (right, bottom), (left, bottom)]);
        parts.push(Part { shape, color: if weak { LIGHT } else { DULL } });
    }
}
