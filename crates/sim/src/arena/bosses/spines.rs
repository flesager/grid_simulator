// SPDX-License-Identifier: GPL-3.0-or-later
//! What rolls, and the parts it shoots, that grow again.

use crate::arena::Arena;
use crate::arena::projectiles::Projectile;
use crate::boss::Part;
use crate::boss::drawing::POSES;
use crate::boss::kit::Play;
use crate::structure::middle;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{PI, TAU};

/// A spine in flight: how fast, how large, how long it hangs first, and how far apart the two
/// of a tuft are, in radians.
const FLIES: f32 = 0.8;
const LARGE: f32 = 3.0;
const HANGS: u32 = 60;
const APART: f32 = 0.13;

impl Arena {
    /// Settles where it will roll to: where the player will be in so many ticks, as far as its
    /// room lets it.
    pub(super) fn settle_its_way(&mut self, play: &mut Play, ahead: u64) {
        let to = self.player_soon_at(ahead);
        play.aimed = self.landing_near(play.body, to, self.reach_of(play.body) + 3.0);
    }

    /// Rolls straight there.
    pub(super) fn roll(&mut self, play: &mut Play, speed: f32, tick: u64) {
        let from = self.points(play.body).0;
        if tick == play.from {
            (play.left, play.way) = (from, self.boss.as_ref().expect("a boss").bodies[play.body].pose as i64);
        }
        let (dx, dy) = (play.aimed.0 - from.0, play.aimed.1 - from.1);
        let far = dx.hypot(dy);
        if far < 1.0 {
            return;
        }
        let by = speed.min(far);
        let at = (from.0 + by * dx / far, from.1 + by * dy / far);
        // Where a cell has gone by since it left, so has its rim.
        let gone = (at.0 - play.left.0).hypot(at.1 - play.left.1);
        let rim = TAU * self.reach_of(play.body);
        let way = if dx < 0.0 { -1.0 } else { 1.0 };
        let turned = (way * gone / rim * POSES as f32).round() as i64;
        let pose = (play.way.rem_euclid(POSES as i64) + turned).rem_euclid(POSES as i64) as u32;
        let (px, py) = (self.player.x - at.0, self.player.y - at.1);
        let off = px.hypot(py).max(1.0);
        let out = |by: f32| (by * px / off, by * py / off);
        self.place_bodies(&[(play.body, at, pose)], [(0.0, 0.0), out(2.0), out(4.0), out(8.0)]);
    }

    /// How far from the point it turns round it goes, at most, however it is turned.
    pub(super) fn reach_of(&self, body: usize) -> f32 {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let home = &lair.boss.bodies[body];
        let (cx, cy) = (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1);
        // Those that are gone too, while what they hang on stands: they come back. So does what is only away.
        let comes_back = |p: &Part| p.hangs_on.is_some_and(|limb| self.stands(limb));
        let parts = boss.parts.iter().zip(&lair.structures).filter(|(p, _)| p.body == body);
        let of_it = parts.filter(|(p, _)| !self.structures[p.number].is_destroyed() || comes_back(p));
        let corners = |(x, y): (usize, usize)| [(x, y), (x + 1, y), (x, y + 1), (x + 1, y + 1)];
        let far = |(x, y): (usize, usize)| (x as f32 - cx).hypot(y as f32 - cy);
        of_it.flat_map(|(_, s)| s.cells().flat_map(corners).map(far).collect::<Vec<_>>()).fold(8.0, f32::max)
    }

    /// Shoots its standing parts of this name, so many, those toward the player first: each is
    /// two white spines, and gone.
    pub(super) fn shed(&mut self, play: &Play, name: &'static str, count: usize) {
        let at = self.points(play.body).0;
        let toward = (self.player.y - at.1).atan2(self.player.x - at.0);
        let boss = self.boss.as_ref().expect("a boss");
        let mut tufts: Vec<(usize, f32, f32)> = boss
            .named(name)
            .filter(|&i| !self.structures[i].is_broken())
            .map(|i| {
                let (x, y) = middle(self.structures[i].bounds());
                let angle = (y - at.1).atan2(x - at.0);
                (i, angle, ((angle - toward + PI).rem_euclid(TAU) - PI).abs())
            })
            .collect();
        tufts.sort_by(|a, b| a.2.total_cmp(&b.2));
        let reach = self.reach_of(play.body);
        for &(i, angle, _) in tufts.iter().take(count) {
            for off in [-APART, APART] {
                let (sin, cos) = (angle + off).sin_cos();
                let from = (at.0 + (reach - 6.0) * cos, at.1 + (reach - 6.0) * sin);
                let spine = Projectile::new(from, (FLIES * cos, FLIES * sin), SHOT_LEVELS[2]);
                self.projectiles.push(spine.of_radius(LARGE).bouncing(1).waiting(HANGS).of_bone());
            }
            self.clear_cells(i);
            self.structures[i].fall();
        }
    }

    /// Its parts of this name that were gone are there again, as it is turned now; whoever is
    /// in the way is moved aside.
    pub(crate) fn regrow(&mut self, play: &Play, name: &'static str) {
        let (at, pose) = (self.points(play.body).0, self.boss.as_ref().expect("a boss").bodies[play.body].pose);
        for (i, part) in self.drawn_parts_at(play.body, at, pose) {
            let boss = self.boss.as_ref().expect("a boss");
            if self.structures[i].is_broken() && boss.named(name).any(|n| n == i) {
                self.structures[i] = part;
                self.fill_cells(i);
            }
        }
        self.find_room_for_the_player();
    }
}
