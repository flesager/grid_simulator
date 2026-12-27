// SPDX-License-Identifier: GPL-3.0-or-later
//! Who pushes a ball before it, going backward: where both are, what waves do to the ball, how it
//! rolls by itself.

use super::middle;
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events, Run};
use crate::boss::drawing::pose_of;
use crate::boss::kit::{Besides, Play, Shot};
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{PI, TAU};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far the point of who pushes is from the rim of its ball.
const BEHIND: f32 = 27.0;

impl Arena {
    /// The cold and the heat of the waves right round a body, as for a block of sand.
    pub(crate) fn cold_and_heat_round(&self, body: usize) -> (f32, f32) {
        let Some(b) = self.body_box(body) else { return (0.0, 0.0) };
        let ((x, y), far) = (middle(b), ((b.2 - b.0).max(b.3 - b.1)) as f32 / 2.0 + 5.0);
        let place = |k: usize| {
            let (sin, cos) = (k as f32 * TAU / 8.0).sin_cos();
            ((x + far * cos - 3.0).max(0.0) as usize, (y + far * sin - 3.0).max(0.0) as usize)
        };
        let all = (0..8).map(place).map(|(x, y)| self.cold_and_heat_over((x, y, x + 6, y + 6)));
        // It comes from one side: the strongest three count.
        let most = |k: fn(&(f32, f32)) -> f32, all: &[(f32, f32)]| {
            let mut v: Vec<f32> = all.iter().map(k).collect();
            v.sort_by(|a, b| b.total_cmp(a));
            v.iter().take(3).sum::<f32>() / 3.0
        };
        let all: Vec<_> = all.collect();
        (most(|c| c.0, &all), most(|c| c.1, &all))
    }

    /// The ball of who pushes one: its middle, how far it goes from it, and for one of glass how much
    /// it glows, from 0 to 1.
    pub fn ball(&self) -> Option<(Spot, f32, Option<f32>)> {
        let b = self.body_box(1)?;
        let Besides::Ball { glass } = self.boss.as_ref()?.besides(self.tick)? else { return None };
        Some((middle(b), (b.2 - b.0).max(b.3 - b.1) as f32 / 2.0, glass))
    }

    /// Puts the second body, a ball that large, there, and the first behind it as it pushes that
    /// way, in radians: false if there is no room for both.
    pub(crate) fn push_a_ball(&mut self, ball: Spot, radius: f32, way: f32) -> bool {
        let (sin, cos) = way.sin_cos();
        let far = BEHIND + radius;
        let by = (ball.0 - far * cos, ball.1 - far * sin);
        // Its head behind, its hind legs on the ball.
        let places = [(0, by, pose_of(way + PI)), (1, ball, pose_of(way))];
        self.place_bodies(&places, self.away_from(ball))
    }

    /// The ways to push the player off a point: against a wall, far aside.
    fn away_from(&self, (x, y): Spot) -> [Spot; 15] {
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / far, dy / far);
        let out = |by: f32, aside: f32| (by * ux - aside * uy, by * uy + aside * ux);
        [
            out(2.0, 0.0),
            out(4.0, 0.0),
            out(7.0, 0.0),
            out(2.0, 5.0),
            out(2.0, -5.0),
            out(0.0, 12.0),
            out(0.0, -12.0),
            out(12.0, 0.0),
            out(20.0, 0.0),
            out(0.0, 26.0),
            out(0.0, -26.0),
            out(0.0, 44.0),
            out(0.0, -44.0),
            out(0.0, 64.0),
            out(0.0, -64.0),
        ]
    }

    /// Where a ball that large gets to, rolling from there through there: its rim at the wall.
    pub(crate) fn end_of_a_roll(&self, from: Spot, through: Spot, radius: f32) -> Spot {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (dx, dy) = (through.0 - from.0, through.1 - from.1);
        let far = dx.hypot(dy).max(0.01);
        let (ux, uy) = (dx / far, dy / far);
        let left = |v: f32, d: f32, low: usize, high: usize| match d {
            d if d > 0.001 => (high as f32 - radius - 2.0 - v) / d,
            d if d < -0.001 => (low as f32 + radius + 2.0 - v) / d,
            _ => f32::MAX,
        };
        let long = left(from.0, ux, room.0, room.2).min(left(from.1, uy, room.1, room.3)).max(0.0);
        (from.0 + long * ux, from.1 + long * uy)
    }

    /// The ball rolls on by itself, from its mark, at the speed in `play.left`, and bounces off the walls: how many
    /// bounces are left after this tick.
    pub(crate) fn roll_a_ball(&mut self, play: &mut Play, radius: f32, bounces: i32) -> i32 {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let at = play.runs[1].at;
        let mut to = (at.0 + play.left.0, at.1 + play.left.1);
        let mut left = bounces;
        for (v, d, low, high) in [
            (&mut to.0, &mut play.left.0, room.0 as f32 + radius + 1.0, room.2 as f32 - radius - 1.0),
            (&mut to.1, &mut play.left.1, room.1 as f32 + radius + 1.0, room.3 as f32 - radius - 1.0),
        ] {
            if *v < low || *v > high {
                *v = v.clamp(low, high);
                *d = -*d;
                left -= 1;
            }
        }
        let turned = pose_of(0.04 * self.tick as f32);
        if self.place_bodies(&[(1, to, turned)], self.away_from(at)) {
            play.runs[1].at = to;
        }
        left
    }

    /// A body goes from its mark to a point, its front ahead, that fast: how far it still is.
    pub(crate) fn hurry_to(&mut self, play: &mut Play, body: usize, to: Spot, speed: f32) -> f32 {
        play.runs[body].to = to;
        let Run { at, .. } = play.runs[body];
        let (next, far) = play.runs[body].on_by(speed);
        let next = self.spot_for(body, next);
        if self.place_bodies(&[(body, next, pose_of((to.1 - at.1).atan2(to.0 - at.0)))], self.away_from(at)) {
            play.runs[body].at = next;
        }
        far
    }

    /// So many splinters fly all round from there.
    pub(crate) fn splinters_from(&mut self, (x, y): Spot, count: usize, shot: Shot, events: &mut Events) {
        events.shattered += 1;
        for k in 0..count {
            let (sin, cos) = (k as f32 * TAU / count as f32 + 0.2).sin_cos();
            let from = (x + 10.0 * cos, y + 10.0 * sin);
            let ball = Projectile::new(from, (shot.speed * cos, shot.speed * sin), SHOT_LEVELS[shot.color]);
            if self.has_room_for(from, shot.radius) {
                self.projectiles.push(ball.of_radius(shot.radius).waiting(shot.waits));
            }
        }
    }
}
