// SPDX-License-Identifier: GPL-3.0-or-later
//! What is not there: bodies of a boss that waves and ships go through, drawn as the true one, worn
//! as it is, that go where it goes. Only the true one has a shade.

use crate::arena::Arena;
use crate::arena::projectiles::Projectile;
use crate::boss::kit::Shot;
use crate::structure::Structure;
use crate::tuning::SHOT_LEVELS;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How near the player they come, and how near one another, in cells.
const NEAR: f32 = 74.0;
const APART: f32 = 84.0;

impl Arena {
    /// A false one stands there, in the air as far as waves can tell.
    pub(crate) fn show_a_false_one(&mut self, body: usize, at: Spot) {
        self.put_there(&[(body, at, 0)], true);
        self.leave_the_ground(body);
        self.wear_as_the_true_one(body);
    }

    /// What is worn, or gone, of the true one is so of a false one.
    pub(crate) fn wear_as_the_true_one(&mut self, body: usize) {
        let parts = &self.boss.as_ref().expect("a boss").parts;
        let of = |b: usize| parts.iter().filter(move |p| p.body == b).map(|p| p.number);
        let pairs: Vec<(usize, usize)> = of(0).zip(of(body)).collect();
        for (true_one, false_one) in pairs {
            let like = self.structures[true_one].clone();
            self.structures[false_one].wears_as(&like);
        }
    }

    /// The true one is off to there, over everything: nothing meets it on the way.
    pub(crate) fn vanish_to(&mut self, at: Spot) {
        self.leave_the_ground(0);
        self.fly_there(0, at, 0);
    }

    /// It is there now, and stops waves again.
    pub(crate) fn is_there_again(&mut self) {
        if self.is_body_aloft(0) {
            self.land(0);
        }
    }

    /// The true one and so many false ones go to the player, that fast, as far from one another as
    /// they can.
    pub(crate) fn walk_them_all(&mut self, false_ones: usize, speed: f32) {
        const EVERY: u64 = 3;
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let at: Vec<Spot> = (0..=false_ones).map(|b| self.points(b).0).collect();
        for (b, &(x, y)) in at.iter().enumerate() {
            let (dx, dy) = (self.player.x - x, self.player.y - y);
            let far = dx.hypot(dy).max(1.0);
            let on = if far > NEAR { 1.0 } else { 0.0 };
            let mut way = (on * dx / far, on * dy / far);
            for (_, o) in at.iter().enumerate().filter(|(o, _)| *o != b) {
                let (ox, oy) = (x - o.0, y - o.1);
                let off = ox.hypot(oy).max(1.0);
                if off < APART {
                    way = (way.0 + 1.5 * ox / off, way.1 + 1.5 * oy / off);
                }
            }
            let long = way.0.hypot(way.1);
            if long < 0.1 {
                continue;
            }
            let by = speed * EVERY as f32 / long;
            let to = self.spot_for(b, (x + by * way.0, y + by * way.1));
            if b > 0 {
                self.fly_there(b, to, 0);
            } else {
                // The player in its way is only pushed.
                let push = (4.0 * way.0 / long, 4.0 * way.1 / long);
                self.place_bodies(&[(0, to, 0)], [push, (2.0 * push.0, 2.0 * push.1), (-push.1, push.0)]);
            }
        }
    }

    /// So many side by side at the player from each of them: those of the false ones are air.
    pub(crate) fn throw_from_them_all(&mut self, false_ones: usize, (count, spread): (usize, f32), shot: Shot) {
        for b in 0..=false_ones {
            let (x, y) = self.points(b).0;
            let toward = (self.player.y - y).atan2(self.player.x - x);
            for k in 0..count {
                let angle = toward + (k as f32 - (count as f32 - 1.0) / 2.0) * spread;
                // From the crowns of its palms: over all of it.
                let from = (x + 46.0 * angle.cos(), y + 46.0 * angle.sin());
                let velocity = (shot.speed * angle.cos(), shot.speed * angle.sin());
                let ball = Projectile::new(from, velocity, SHOT_LEVELS[shot.color]);
                let ball = ball.of_radius(shot.radius).waiting(shot.waits);
                if self.has_room_for(from, shot.radius) {
                    self.projectiles.push(if b > 0 { ball.of_air() } else { ball });
                }
            }
        }
    }

    /// Whether this is a part of a false one.
    pub fn is_a_mirage(&self, s: &Structure) -> bool {
        let Some(boss) = self.boss.as_ref().filter(|b| b.has_false_ones()) else { return false };
        s.is_of_a_boss()
            && s.is_aloft()
            && boss.parts.iter().any(|p| p.body > 0 && std::ptr::eq(&self.structures[p.number], s))
    }

    /// Where the true one is, and each of the false ones that show.
    pub fn where_they_are(&self) -> Vec<Spot> {
        (0..self.body_count()).filter(|&b| self.body_box(b).is_some()).map(|b| self.points(b).0).collect()
    }

    /// The bodies of a boss that has false ones, as they show: how much, from 0 to 1.
    pub fn how_much_it_shows(&self) -> f32 {
        self.boss.as_ref().map_or(1.0, |b| b.shows(self.tick))
    }
}
