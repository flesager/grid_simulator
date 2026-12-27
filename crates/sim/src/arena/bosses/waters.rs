// SPDX-License-Identifier: GPL-3.0-or-later
//! The water in the room of a boss, that freezes: what a boss asks of it, and does to it.

use crate::arena::ice::Water;
use crate::arena::{Arena, Wind, Zone};
use crate::boss::kit::Pool;
use crate::path_gen::BLOCK;
use crate::structure::{Rect, middle};
use std::f32::consts::TAU;

/// A point of the map, in cells.
type Spot = (f32, f32);

impl Arena {
    /// Puts water in the room of a boss, once all that stands there does.
    pub(crate) fn fill_the_pools(&mut self, room: Rect, pools: &[Pool]) {
        let (cx, cy) = middle(room);
        let from = |v: usize, middle: f32| (v as f32 + 0.5) - middle / BLOCK as f32;
        let all = (room.1 / BLOCK..room.3 / BLOCK).flat_map(|y| (room.0 / BLOCK..room.2 / BLOCK).map(move |x| (x, y)));
        let blocks = all.filter_map(|(x, y)| {
            let frozen = pools.iter().find_map(|p| p.holds((from(x, cx), from(y, cy))))?;
            Some(((x, y), frozen))
        });
        let blocks: Vec<_> = blocks.collect();
        if !blocks.is_empty() {
            self.pour(&Water { room, blocks });
        }
    }

    /// Whether there is water at this point of the room of the boss, and whether it is ice.
    pub(crate) fn ice_at(&self, (x, y): (f32, f32)) -> Option<bool> {
        let at = (x.max(0.0) as usize, y.max(0.0) as usize);
        self.water_block(at).map(|b| b.frozen)
    }

    /// Whether it is open water all round there: one that only skirts it does not fall in.
    pub fn is_in_open_water(&self, (x, y): Spot) -> bool {
        const AROUND: f32 = 6.0;
        let around = [(0.0, 0.0), (AROUND, 0.0), (-AROUND, 0.0), (0.0, AROUND), (0.0, -AROUND)];
        around.into_iter().all(|(dx, dy)| self.ice_at((x + dx, y + dy)) == Some(false))
    }

    /// Freezes, or melts, the water of its room whose blocks have their middle there: how many
    /// changed. Never what bears the ship.
    pub(crate) fn turn_the_waters(&mut self, frozen: bool, there: impl Fn((f32, f32)) -> bool) -> usize {
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return 0 };
        self.turn_blocks(room, frozen, there)
    }

    /// The same along a way, that far on each side of it, and as far past both ends.
    pub(crate) fn turn_the_waters_along(&mut self, frozen: bool, from: Spot, to: Spot, half: f32) -> usize {
        self.turn_the_waters(frozen, |p| off_a_way(p, from, to) < half)
    }

    /// Freezes the water before it, so far on each side of the way to the player, in radians, and
    /// pushes who is there back, that hard.
    pub(crate) fn breathe_on_the_waters(&mut self, half: f32, push: f32) {
        let ((x, y), p) = (self.points(0).0, self.player);
        let toward = (p.y - y).atan2(p.x - x);
        self.turn_the_waters(true, |at| {
            let off = (at.1 - y).atan2(at.0 - x) - toward;
            off.cos() > half.cos()
        });
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (from, to) = ((x, y), (x + 200.0 * toward.cos(), y + 200.0 * toward.sin()));
        let (zone, push) = (Zone::Lane { from, to, half: 60.0 }, (push * toward.cos(), push * toward.sin()));
        self.winds.push(Wind { zone, push, from: self.tick, until: self.tick + 90, room });
    }

    /// How far one gets from there to there before open water, in cells: all the way if there is
    /// none.
    pub(crate) fn dry_way(&self, from: Spot, to: Spot) -> f32 {
        let long = (to.0 - from.0).hypot(to.1 - from.1);
        let on = |far: f32| {
            let share = far / long.max(0.01);
            (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1))
        };
        let steps = (0..=long as usize).map(|far| far as f32);
        steps.take_while(|&far| self.ice_at(on(far)) != Some(false)).last().unwrap_or(0.0)
    }

    /// The nearest place to there where a body stands out of the water.
    pub(crate) fn nearest_bank(&self, body: usize, (x, y): Spot) -> Spot {
        let around = (0..60).flat_map(|far| (0..24).map(move |k| (4.0 * far as f32, k as f32 * TAU / 24.0)));
        let places = around.map(|(far, angle)| (x + far * angle.cos(), y + far * angle.sin()));
        let reach = self.reach_of(body);
        let dry = |p: &Spot| self.spot_with(reach, *p) == *p && self.ice_at(*p).is_none();
        places.into_iter().find(dry).unwrap_or_else(|| self.spot_for(body, (x, y)))
    }

    /// How much of the water of its room is open, from 0, all frozen, to 1.
    pub(crate) fn share_of_open_water(&self) -> f32 {
        let Some(lair) = &self.lair else { return 0.0 };
        let (open, all) = self.are_frozen_in(lair.room).fold((0, 0), |(o, n), is| (o + !is as usize, n + 1));
        open as f32 / all.max(1) as f32
    }

    /// The water of its room as it was at first.
    pub(super) fn let_the_waters_be(&mut self) {
        if let Some(room) = self.lair.as_ref().map(|l| l.room) {
            self.thaw_to_the_first(room);
        }
    }
}

/// How far a point is from a way, or from its nearer end.
fn off_a_way((x, y): Spot, from: Spot, to: Spot) -> f32 {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let share = (((x - from.0) * dx + (y - from.1) * dy) / (dx * dx + dy * dy).max(0.01)).clamp(0.0, 1.0);
    (x - from.0 - share * dx).hypot(y - from.1 - share * dy)
}
