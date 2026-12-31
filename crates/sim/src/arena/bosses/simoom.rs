// SPDX-License-Identifier: GPL-3.0-or-later
//! A whirl of sand with things in it, and the wall of wind it sends across its room: only glass
//! shelters from that, or the gap between two of its folds.

use crate::arena::projectiles::Projectile;
use crate::arena::sand::SandState;
use crate::arena::{Arena, Events, Whirl};
use crate::boss::kit::{Besides, Shot};
use crate::structure::{Rect, middle};
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::TAU;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far behind glass one is sheltered, how far aside from its middle, and how wide the gap in
/// the wall is, in cells.
const LEE: f32 = 54.0;
const ASIDE: f32 = 7.0;
pub(crate) const GAP: f32 = 44.0;

/// The wall of wind, as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gust {
    /// 1 if it goes to the right, -1 to the left.
    pub way: f32,
    /// How far across the map it is by now; none if it only gathers.
    pub front: Option<f32>,
    /// The middle of its gap, down the map, and how wide that is.
    pub gap: (f32, f32),
    /// How near it is to come, from 0 to 1.
    pub gathers: f32,
}

/// A whirl, as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WhirlOfSand {
    pub at: Spot,
    /// Heated, or spent: thin, what it holds is bare.
    pub thin: bool,
    /// How hot it is, from 0 to 1, before it gives way.
    pub heat: f32,
}

impl Arena {
    /// The things it holds go round its middle, upright, so far from it.
    pub(crate) fn carry_things_round(&mut self, at: Spot, count: usize, far: f32, angle: f32) {
        const EVERY: u64 = 3;
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let place = |k: usize| {
            let (sin, cos) = (angle + k as f32 * TAU / count as f32).sin_cos();
            (k, (at.0 + far * cos, at.1 + far * sin), 0)
        };
        let places: Vec<_> = (0..count).map(place).filter(|p| self.has_a_body(p.0)).collect();
        for (body, to, pose) in places {
            let to = self.spot_for(body, to);
            let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
            let off = dx.hypot(dy).max(1.0);
            let (ux, uy) = (dx / off, dy / off);
            let pushes = [3.0, 6.0, 12.0, 20.0, 32.0].into_iter();
            let pushes = pushes.flat_map(|by| [(by * ux, by * uy), (-by * uy, by * ux), (by * uy, -by * ux)]);
            self.place_bodies(&[(body, to, pose)], pushes);
        }
    }

    /// Whoever is within that far of a point is drawn to it, that hard at most, for a tick.
    pub(crate) fn draws_in(&mut self, at: Spot, hard: f32, reaches: f32) {
        self.whirl = Some(Whirl { at, inward: hard, round: 0.0, reaches });
    }

    /// The floor turns under whoever is within that far of its middle, and carries them along, for a tick: by so
    /// many radians.
    pub(crate) fn turns_round(&mut self, at: Spot, by: f32, reaches: f32) {
        let far = (self.player.x - at.0).hypot(self.player.y - at.1);
        self.whirl = (far < reaches).then_some(Whirl { at, inward: 0.0, round: by * far, reaches });
    }

    /// Whoever is there is blown away from a point, to the walls, that hard, for a tick.
    pub(crate) fn pushes_out(&mut self, at: Spot, hard: f32) {
        self.whirl = Some(Whirl { at, inward: -hard, round: 0.0, reaches: 1000.0 });
    }

    /// Throws one at the player from so far before a point.
    pub(crate) fn throw_from_a_point(&mut self, (x, y): Spot, before: f32, shot: Shot) {
        let (sin, cos) = (self.player.y - y).atan2(self.player.x - x).sin_cos();
        let from = (x + before * cos, y + before * sin);
        if self.has_room_for(from, shot.radius) {
            let ball = Projectile::new(from, (shot.speed * cos, shot.speed * sin), SHOT_LEVELS[shot.color]);
            self.projectiles.push(ball.of_radius(shot.radius).waiting(shot.waits).bouncing(shot.bounces));
        }
    }

    /// The room of the boss.
    pub fn room_of_the_boss(&self) -> Option<Rect> {
        self.lair.as_ref().map(|l| l.room)
    }

    /// The heat of the waves on a circle, as for a block of sand: that of the side it comes from.
    pub(crate) fn heat_on_a_circle(&self, (x, y): Spot, far: f32) -> f32 {
        let place = |k: usize| {
            let (sin, cos) = (k as f32 * TAU / 12.0).sin_cos();
            ((x + far * cos - 3.0).max(0.0) as usize, (y + far * sin - 3.0).max(0.0) as usize)
        };
        let mut all: Vec<f32> =
            (0..12).map(place).map(|(x, y)| self.cold_and_heat_over((x, y, x + 6, y + 6)).1).collect();
        all.sort_by(|a, b| b.total_cmp(a));
        all.iter().take(4).sum::<f32>() / 4.0
    }

    /// The wall of wind is there now, `by` cells further than a tick ago: heaps are blown off, and
    /// who is in the open is thrown before it.
    pub(crate) fn blow_across(&mut self, way: f32, front: f32, by: f32, gap: f32, events: &mut Events) {
        let passed = |x: f32| (0.0..by).contains(&((front - x) * way));
        // Glass holds.
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return };
        let loose = self.sand_in(room).filter(|s| matches!(s.state, SandState::Heap | SandState::Litter));
        let loose: Vec<Spot> = loose.map(|s| middle(s.bounds)).filter(|p| passed(p.0)).collect();
        if !loose.is_empty() {
            self.turn_the_sand(SandState::Bare, |p| loose.contains(&p));
        }
        let (x, y) = (self.player.x, self.player.y);
        // Whoever runs at it crosses more than it does in a tick.
        let meets = (-0.5..by + 1.5).contains(&((front - x) * way));
        if meets && (y - gap).abs() > GAP / 2.0 && !self.is_in_the_lee(way) {
            self.hit_player((way, 0.0), events);
        }
    }

    /// Whether glass stands between the ship and the wind.
    fn is_in_the_lee(&self, way: f32) -> bool {
        let (x, y) = (self.player.x, self.player.y);
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return false };
        self.sand_in(room).filter(|s| s.state == SandState::Glass).map(|s| middle(s.bounds)).any(|(gx, gy)| {
            let before = (x - gx) * way;
            (0.0..LEE).contains(&before) && (y - gy).abs() < ASIDE
        })
    }

    /// The whirl, for a boss that is one.
    pub fn whirl_of_sand(&self) -> Option<WhirlOfSand> {
        match self.boss.as_ref()?.besides(self.tick)? {
            Besides::Whirl { whirl, .. } => Some(whirl),
            _ => None,
        }
    }

    /// The wall of wind that gathers, or goes across.
    pub fn wall_of_wind(&self) -> Option<Gust> {
        match self.boss.as_ref()?.besides(self.tick)? {
            Besides::Whirl { gust, .. } => gust,
            _ => None,
        }
    }
}
