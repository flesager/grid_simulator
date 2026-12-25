// SPDX-License-Identifier: GPL-3.0-or-later
//! What comes down on the ground: whoever is under it is shoved out, never wounded, and
//! enemies are crushed.

use super::{Arena, Events, UNIT_RADIUS};
use crate::structure::{Rect, Structure};
use std::f32::consts::{PI, TAU};

/// How far the ship is put aside at most, in cells.
const FARTHEST: usize = 90;
/// How hard it is shoved, in cells per tick.
const SHOVE: f32 = 2.4;

impl Arena {
    /// Structure `i`, that was not there, comes down with its box there. Whoever is under it
    /// goes that way rather than another. False, and nothing happens, if something else
    /// stands there or if there is no room beside it for the ship.
    pub(super) fn comes_down(
        &mut self,
        i: usize,
        corner: (usize, usize),
        way: (f32, f32),
        events: &mut Events,
    ) -> bool {
        if !self.could_stand(i, corner) {
            return false;
        }
        if self.structures[i].covers_any_at(corner, self.player_cells()) {
            let Some(((x, y), (ux, uy))) = self.out_from_under(i, corner, way) else { return false };
            (self.player.x, self.player.y) = (x, y);
            self.player.velocity = (SHOVE * ux, SHOVE * uy);
        }
        let under = |s: &Structure| s.is_enemy() && !s.is_broken() && self.structures[i].overlaps_at(corner, s);
        let crushed: Vec<usize> = (0..self.structures.len()).filter(|&j| under(&self.structures[j])).collect();
        for j in crushed {
            self.structures[j].fall();
            self.break_structure(j, events);
        }
        self.structures[i].move_to(corner);
        self.structures[i].shows_up();
        self.fill_cells(i);
        events.landed.push(i);
        true
    }

    /// Structure `i` is gone up again, or in pieces.
    pub(super) fn goes_up(&mut self, i: usize) {
        if !self.structures[i].is_broken() {
            self.clear_cells(i);
            self.structures[i].fall();
        }
    }

    /// Whether structure `i` could stand there, enemies and the ship aside.
    pub(super) fn could_stand(&self, i: usize, corner: (usize, usize)) -> bool {
        let stands_there = |s: &Structure| !s.is_broken() && !s.is_enemy();
        !self.structures.iter().any(|s| stands_there(s) && self.structures[i].overlaps_at(corner, s))
    }

    /// The place beside structure `i`, once it is there, that is the nearest to the ship,
    /// and the way to it: farther ones that way are as good.
    fn out_from_under(&self, i: usize, corner: (usize, usize), way: (f32, f32)) -> Option<((f32, f32), (f32, f32))> {
        let (px, py) = (self.player.x, self.player.y);
        let ways = (0..16).map(|n| {
            let turn = (n as f32 * TAU / 16.0 + PI).rem_euclid(TAU) - PI;
            let (sin, cos) = (way.1.atan2(way.0) + turn).sin_cos();
            (1.0 + turn.abs() / PI, (cos, sin))
        });
        let beside = ways.filter_map(|(worth, (ux, uy))| {
            let on = |far: usize| (px + far as f32 * ux, py + far as f32 * uy);
            let clear = |&far: &usize| {
                let (x, y) = on(far);
                let low = |v: f32| (v - UNIT_RADIUS).floor().max(0.0) as usize;
                let high = |v: f32| (v + UNIT_RADIUS).floor() as usize + 1;
                let body: Rect = (low(x), low(y), high(x), high(y));
                !self.structures[i].covers_any_at(corner, body)
            };
            // Not through a wall: the first free place out of it, or none that way.
            let far = (1..FARTHEST).find(clear).filter(|&far| self.fits(on(far).0, on(far).1))?;
            Some((worth * far as f32, on(far), (ux, uy)))
        });
        beside.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, at, way)| (at, way))
    }
}
