// SPDX-License-Identifier: GPL-3.0-or-later
//! What is on the ground, over the waves and under all else: dust, ditches, what waits to
//! be taken, the floor of the room before a boss. Lines and dots, nothing one could take
//! for a wall.

use super::things::DARK;
use super::{bosses, buffer, fair, field, frost, garden, hush, machines, sand, shore, storm, wood, works};
use crate::bomb;
use crate::colors::shot_color;
use crate::play::Play;
use crate::shapes::{Part, Point, Shape, View, arc, is_near, stroke};
use sim::arena::{Arena, Well};
use sim::path_gen::GiftKind;
use sim::structure::Structure;
use std::f32::consts::{FRAC_PI_2, TAU};

const DUST: [u8; 3] = [223, 226, 234];
/// One grain of dust in each square that wide, in cells.
const GRAINS: f32 = 50.0;
/// The wave that shakes a grain all it can.
const SHAKES: f32 = 0.3;
/// A ditch, and the hole of a well: darker than the ground, the waves show through.
pub(super) const DITCH: [u8; 4] = [4, 4, 8, 120];
pub(super) const WELL: [u8; 4] = [4, 4, 8, 200];
/// The pale grey of what is cut in the ground.
const CUT: [u8; 3] = [201, 204, 216];

/// All of it, first part first.
pub fn ground(play: &Play, view: View) -> Vec<Part> {
    let arena = play.arena();
    let mut parts = Vec::new();
    for s in arena.structures().iter().filter(|s| s.is_ditch() && !s.is_broken()) {
        ditch(s, view, &mut parts);
    }
    frost::ice(arena, view, &mut parts);
    sand::sand(arena, view, &mut parts);
    sand::panes(arena, &mut parts);
    storm::circuits(arena, view, &mut parts);
    if let Some(a) = play.adventure() {
        buffer::floor(a, view, &mut parts);
    }
    parts.extend(bosses::under_the_boss(arena));
    field::lamplight(play, view, &mut parts);
    shore::light(arena, view, &mut parts);
    shore::currents(arena, view, &mut parts);
    works::pads(arena, view, &mut parts);
    works::roosts(arena, view, &mut parts);
    machines::rails(arena, super::Theme::of(play), view, &mut parts);
    parts.extend(dust(arena, view));
    for (w, full) in arena.wells().filter(|(w, _)| is_near(view, w.at)) {
        well(w, full, arena.tick(), &mut parts);
    }
    storm::jars(arena, view, &mut parts);
    garden::leaves(arena, view, &mut parts);
    hush::hushes(arena, view, &mut parts);
    fair::floor(arena, view, &mut parts);
    wood::floor(arena, view, &mut parts);
    gifts(play, view, &mut parts);
    parts
}

/// What waits to be taken; once more over the night, where there is one.
pub(super) fn gifts(play: &Play, view: View, parts: &mut Vec<Part>) {
    let tick = play.arena().tick();
    for gift in play.adventure().into_iter().flat_map(|a| a.gifts()).filter(|g| is_near(view, g.at)) {
        match gift.kind {
            GiftKind::Hull => hull_point(gift.at, (tick as f32 * 0.035).sin(), parts),
            GiftKind::Bomb => waiting_bomb(gift.at, tick, parts),
        }
    }
}

/// A well: a dark round hole with a wave of its color in it, that rises as it fills and
/// beats when it is full; around, the double ring of what no cannon makes.
fn well(Well { at, color }: Well, full: f32, tick: u64, parts: &mut Vec<Part>) {
    let [r, g, b, _] = shot_color(color);
    let hue = |share: f32| [r, g, b, (255.0 * share) as u8];
    let beat = if full >= 1.0 { 0.5 + 0.5 * (tick as f32 * BEAT).sin() } else { 0.0 };
    parts.push(Part { shape: Shape::Disc(at, 13.0), color: WELL });
    parts.push(Part { shape: Shape::Disc(at, 11.0 * full), color: hue(0.35 + 0.35 * full + 0.3 * beat) });
    if full >= 1.0 {
        for k in 1..=2 {
            let radius = 11.0 * k as f32 / 3.0;
            arc(at, radius, (0.0, TAU), 0.5, [255, 255, 255, (110.0 * beat) as u8], parts);
        }
    }
    for radius in [13.0, 16.0 + 1.5 * beat] {
        arc(at, radius, (0.0, TAU), 0.55, if full >= 1.0 { hue(1.0) } else { cut(0.45) }, parts);
    }
}

/// The charge the player carries: a double ring around the ship, that shrinks with the
/// time left.
pub fn charge(arena: &Arena) -> Vec<Part> {
    let Some((color, left)) = arena.charge() else { return Vec::new() };
    let mut parts = Vec::new();
    let at = (arena.player().x, arena.player().y);
    let [r, g, b, _] = shot_color(color);
    let beat = 0.5 + 0.5 * (arena.tick() as f32 * BEAT).sin();
    parts.push(Part { shape: Shape::Disc(at, 13.0), color: [r, g, b, (40.0 + 40.0 * beat) as u8] });
    let from = -FRAC_PI_2;
    for radius in [11.5, 14.5] {
        arc(at, radius, (from, from + TAU), 0.4, [r, g, b, 70], &mut parts);
        arc(at, radius, (from, from + TAU * left), 0.7, [r, g, b, 255], &mut parts);
    }
    parts
}

/// How fast a full well, a charge and what waits for it beat, all together.
pub(super) const BEAT: f32 = 0.06;

pub(super) fn cut(share: f32) -> [u8; 4] {
    [CUT[0], CUT[1], CUT[2], (255.0 * share) as u8]
}

/// A ditch: darker ground that waves cross, hatched, a thin line along its edge.
fn ditch(s: &Structure, view: View, parts: &mut Vec<Part>) {
    let (x0, y0, _, _) = s.bounds();
    let (left, top, right, bottom) = view;
    let seen =
        (left.max(0.0) as usize, top.max(0.0) as usize, right.max(0.0) as usize + 1, bottom.max(0.0) as usize + 1);
    for (y, a, b) in s.spans_in(seen) {
        // A stroke in four, as a slant.
        let (y, a, b) = (y as f32, a as f32, b as f32);
        parts.push(stroke((a, y + 0.5), (b, y + 0.5), 0.5, DITCH));
        let mut x = a + (-(a + y)).rem_euclid(9.0);
        while x < b {
            parts.push(stroke((x, y + 0.5), ((x + 1.3).min(b), y + 0.5), 0.5, cut(0.2)));
            x += 9.0;
        }
    }
    for edge in s.shape().outline() {
        let on = |p: (usize, usize)| ((x0 + p.0) as f32, (y0 + p.1) as f32);
        let (from, to) = (on(edge.from), on(edge.to));
        if is_near(view, from) || is_near(view, to) {
            parts.push(stroke(from, to, 0.4, cut(0.55)));
        }
    }
}

/// A hull point to take: a bead of the ship's tail, in a ring that breathes.
fn hull_point(at: Point, beat: f32, parts: &mut Vec<Part>) {
    dashes(at, 10.0 + beat, cut(0.6), parts);
    for (radius, color) in [(5.4, DARK), (4.6, [235, 235, 240, 255]), (2.2, [143, 147, 163, 255])] {
        parts.push(Part { shape: Shape::Disc(at, radius + 0.3 * beat), color });
    }
}

/// The bomb on its stand, as in the overlay, its sparks around it.
fn waiting_bomb(at: Point, tick: u64, parts: &mut Vec<Part>) {
    dashes(at, 11.5, cut(0.45), parts);
    for (share, color) in bomb::icon((tick / 60) as usize) {
        parts.push(Part { shape: Shape::Disc(at, 5.6 * share), color });
    }
    for k in 0..4 {
        let angle = 0.17 + FRAC_PI_2 * k as f32;
        // Another way every few ticks.
        let jump = |n: u64| ((tick / 9 + n * 7 + k as u64 * 3) as f32 * 0.618_034).fract() - 0.5;
        let on = |far: f32, off: f32| (at.0 + far * (angle + off).cos(), at.1 + far * (angle + off).sin());
        let points = [on(5.6, 0.0), on(7.0, 0.7 * jump(1)), on(8.4, 0.5 * jump(2)), on(9.8, 0.7 * jump(3))];
        let color = bomb::icon(k)[1].1;
        parts.extend(points.windows(2).map(|p| stroke(p[0], p[1], 0.4, color)));
    }
}

/// A ring of dashes.
pub(super) fn dashes(at: Point, radius: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    let count = (radius * TAU / 5.2).round();
    let step = TAU / count;
    for k in 0..count as usize {
        arc(at, radius, (k as f32 * step, (k as f32 + 0.58) * step), 0.4, color, parts);
    }
}

/// Dust that waves stir.
fn dust(arena: &Arena, view: View) -> Vec<Part> {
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
            let angle = TAU * toss(3);
            let (dx, dy) = (angle.cos() * (0.35 + 1.6 * shaken), angle.sin() * (0.35 + 1.6 * shaken));
            let light = (255.0 * (0.26 + 0.44 * shaken)) as u8;
            let [r, g, b] = DUST;
            grains.push(stroke((at.0 - dx, at.1 - dy), (at.0 + dx, at.1 + dy), 0.4, [r, g, b, light]));
        }
    }
    grains
}
