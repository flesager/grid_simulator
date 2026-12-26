// SPDX-License-Identifier: GPL-3.0-or-later
//! The net of Arachne: a faint mesh over her room, the ropes from knot to knot, cut where one is
//! gone.

use crate::shapes::{Part, Point, stroke};
use sim::arena::{Arena, Knot};

const ROPE: [u8; 4] = [168, 170, 184, 255];
const STRANDS: [u8; 4] = [74, 76, 92, 255];
const MESH: [u8; 4] = [120, 128, 156, 34];
/// How far the ropes of the rim go, past the last knots, toward the walls, in cells.
const RIM: f32 = 40.0;

pub(super) fn net(arena: &Arena) -> Vec<Part> {
    let (knots, (columns, rows)) = arena.net();
    let (Some(first), Some(last)) = (knots.first(), knots.last()) else { return Vec::new() };
    let mut parts = mesh(first.at, last.at);
    let at = |(c, r): (usize, usize)| &knots[r * columns + c];
    for k in knots {
        let (c, r) = k.place;
        for next in [(c + 1, r), (c, r + 1)].into_iter().filter(|n| n.0 < columns && n.1 < rows) {
            rope(k, at(next), arena.tick(), &mut parts);
        }
        // Those that hold the rim, to the walls.
        let out = |on: usize, count: usize| {
            if on == 0 {
                -RIM
            } else if on + 1 == count {
                RIM
            } else {
                0.0
            }
        };
        for (dx, dy) in [(out(c, columns), 0.0), (0.0, out(r, rows))] {
            if (dx, dy) != (0.0, 0.0) && k.broke_at.is_none() {
                strand(k.at, (k.at.0 + dx, k.at.1 + dy), 1.0, &mut parts);
            }
        }
    }
    parts
}

/// The fine meshes behind, over all of it.
fn mesh((x0, y0): Point, (x1, y1): Point) -> Vec<Part> {
    const STEP: f32 = 16.0;
    let (left, top, right, bottom) = (x0 - RIM, y0 - RIM, x1 + RIM, y1 + RIM);
    let high = bottom - top;
    let mut parts = Vec::new();
    let count = ((right - left + high) / STEP) as usize;
    for k in 1..count {
        // Two families of slanting threads, cut to the box.
        let from = left + k as f32 * STEP;
        let (a, b) = ((from - high).max(left), from.min(right));
        parts.push(stroke((a, top + from - a), (b, top + from - b), 0.35, MESH));
        let mirrored = |x: f32| left + right - x;
        parts.push(stroke((mirrored(a), top + from - a), (mirrored(b), top + from - b), 0.35, MESH));
    }
    parts
}

/// A rope between two knots: whole, or two loose ends that hang and sway.
fn rope(a: &Knot, b: &Knot, tick: u64, parts: &mut Vec<Part>) {
    if a.broke_at.is_none() && b.broke_at.is_none() {
        strand(a.at, b.at, 5.0, parts);
        return;
    }
    let sway = 4.0 * (tick as f32 * 0.04 + a.at.0).sin();
    for (k, other) in [(a, b), (b, a)] {
        if k.broke_at.is_none() {
            let to = |v: f32, o: f32| v + 0.38 * (o - v);
            strand(k.at, (to(k.at.0, other.at.0) + sway, to(k.at.1, other.at.1) + 0.5 * sway), 9.0, parts);
        }
    }
}

/// A twisted rope that sags a little to one side.
fn strand(from: Point, to: Point, sags: f32, parts: &mut Vec<Part>) {
    const PIECES: usize = 14;
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(1.0);
    let at = |k: usize| {
        let share = k as f32 / PIECES as f32;
        let bow = sags * (share * std::f32::consts::PI).sin();
        (from.0 + dx * share - bow * dy / long, from.1 + dy * share + bow * dx / long)
    };
    for (half, color) in [(1.7, STRANDS), (1.1, ROPE)] {
        parts.extend((0..PIECES).map(|k| stroke(at(k), at(k + 1), half, color)));
    }
    parts.extend((0..PIECES).map(|k| {
        let (a, b) = (at(k), at(k + 1));
        let middle = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let (ux, uy) = ((b.0 - a.0) / long * PIECES as f32, (b.1 - a.1) / long * PIECES as f32);
        stroke((middle.0 - uy - ux, middle.1 + ux - uy), (middle.0 + uy + ux, middle.1 - ux + uy), 0.3, STRANDS)
    }));
}
