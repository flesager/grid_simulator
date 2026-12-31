// SPDX-License-Identifier: GPL-3.0-or-later
//! Night in the wood: what is far from Echo is dark, but what a wave touched lately, and what a lantern
//! lights. A veil over the rock and the ground only: doors, buttons and whoever can hurt are drawn
//! over it, and what one does not see is not there (`sim::arena::forgotten`). A setting keeps the
//! outline of the rock everywhere: it changes no puzzle.

use crate::play::Play;
use sim::arena::Arena;
use sim::structure::{Rect, far_from};
use sim::tuning::{WOOD_HEARS, WOOD_LIGHT, WOOD_STAYS};
use std::sync::atomic::{AtomicBool, Ordering};

/// Side of a square of the veil, in cells.
pub const GRAIN: usize = 2;
/// Its color.
pub const VEIL: [u8; 4] = [5, 6, 10, 255];
/// How dark it is, from 0 to 1, where nothing lights; and over the edge of the rock with outlines on.
const DARK: f32 = 0.94;
const OUTLINED: f32 = 0.62;
/// How far from Echo all shows as by day, and nothing does any more, in cells.
const NEAR: (f32, f32) = (64.0, 96.0);
/// How far into a room by day the night of the next one reaches.
const DUSK: f32 = 10.0;

/// Whether the outline of the rock shows everywhere (a setting).
static OUTLINES: AtomicBool = AtomicBool::new(false);

/// Shows the outline of the rock by night from now on, or not.
pub fn set_outlines(on: bool) {
    OUTLINES.store(on, Ordering::Relaxed);
}

/// Whether it shows.
pub fn outlines() -> bool {
    OUTLINES.load(Ordering::Relaxed)
}

/// The night of a level, square by square.
pub struct Night {
    /// Its size, in squares.
    size: (usize, usize),
    /// The tick a wave last touched each square, plus one: zero if none ever did.
    touched: Vec<u32>,
    /// Whether the edge of the rock is there.
    edge: Vec<bool>,
    /// How much of the moon there is on each, from 0 to 1: it does not move.
    moon: Vec<f32>,
}

/// The middle of a square, in cells.
fn middle_of((x, y): (usize, usize)) -> (f32, f32) {
    let half = GRAIN as f32 / 2.0;
    ((x * GRAIN) as f32 + half, (y * GRAIN) as f32 + half)
}

impl Night {
    /// That of the level under way: none where it is day everywhere.
    pub fn of(play: &Play) -> Option<Self> {
        let arena = play.arena();
        if arena.nights().is_empty() {
            return None;
        }
        let size = (arena.width().div_ceil(GRAIN), arena.height().div_ceil(GRAIN));
        let mut rock = vec![false; size.0 * size.1];
        for s in arena.structures().iter().filter(|s| s.is_bedrock()) {
            for (y, x0, x1) in s.spans_in((0, 0, arena.width(), arena.height())) {
                rock[y / GRAIN * size.0..][x0 / GRAIN..=(x1 - 1) / GRAIN].fill(true);
            }
        }
        let at = |x: usize, y: usize| rock[y * size.0 + x];
        let is_edge = |x: usize, y: usize| {
            let (x0, y0, x1, y1) = (x.saturating_sub(1), y.saturating_sub(1), x + 2, y + 2);
            at(x, y) && (y0..y1.min(size.1)).any(|y| (x0..x1.min(size.0)).any(|x| !at(x, y)))
        };
        let edge = (0..size.1).flat_map(|y| (0..size.0).map(move |x| (x, y))).map(|(x, y)| is_edge(x, y)).collect();
        let rooms = play.adventure().into_iter().flat_map(|a| &a.path().rooms);
        let rooms = rooms.map(|r| r.bounds).filter(|r| !arena.nights().contains(r));
        let mut moon = vec![0.0f32; size.0 * size.1];
        for room in rooms {
            let by = DUSK as usize + GRAIN;
            let (x0, y0) = (room.0.saturating_sub(by) / GRAIN, room.1.saturating_sub(by) / GRAIN);
            let (x1, y1) = (((room.2 + by) / GRAIN).min(size.0), ((room.3 + by) / GRAIN).min(size.1));
            for (x, y) in (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))) {
                let shines = 1.0 - (far_from(room, middle_of((x, y))) / DUSK).min(1.0);
                let there = &mut moon[y * size.0 + x];
                *there = there.max(shines);
            }
        }
        Some(Self { size, touched: vec![0; size.0 * size.1], edge, moon })
    }

    /// Sees which waves pass in this box of the map, in cells.
    pub fn watch(&mut self, arena: &Arena, (x0, y0, x1, y1): Rect) {
        let now = arena.tick() as u32 + 1;
        for y in y0 / GRAIN..y1.div_ceil(GRAIN).min(self.size.1) {
            for x in x0 / GRAIN..x1.div_ceil(GRAIN).min(self.size.0) {
                if arena.value(x * GRAIN, y * GRAIN).abs() > WOOD_HEARS {
                    self.touched[y * self.size.0 + x] = now;
                }
            }
        }
    }

    /// How dark it is on a square, from 0 to 1.
    pub fn veil(&self, arena: &Arena, (x, y): (usize, usize)) -> f32 {
        if x >= self.size.0 || y >= self.size.1 {
            return 0.0;
        }
        let k = y * self.size.0 + x;
        let at = middle_of((x, y));
        let player = arena.player();
        let far = |(x, y): (f32, f32)| (x - at.0).hypot(y - at.1);
        let near = 1.0 - ((far((player.x, player.y)) - NEAR.0) / (NEAR.1 - NEAR.0)).clamp(0.0, 1.0);
        let age = (arena.tick() as u32 + 1).saturating_sub(self.touched[k]);
        let called = if self.touched[k] == 0 { 0.0 } else { 1.0 - (age as f32 / WOOD_STAYS as f32).min(1.0) };
        let lamp = arena.hand_lamps().any(|l| far(l.at) < WOOD_LIGHT);
        // What was called stays bright, then goes: the same clock as the rule.
        let light = near.max((2.0 * called).min(1.0)).max(if lamp { 1.0 } else { 0.0 }).max(self.moon[k]);
        (1.0 - light) * if outlines() && self.edge[k] { OUTLINED } else { DARK }
    }
}
