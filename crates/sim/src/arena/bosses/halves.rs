// SPDX-License-Identifier: GPL-3.0-or-later
//! Two halves that draw each other: they line up on both sides of the player, rush at each other,
//! and stick. Both are drawn as they stick, the second under the first.

use crate::arena::{Arena, Events, Whirl};
use crate::boss::drawing::{POSES, turned_further};
use crate::boss::kit::Play;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// How far apart the points they turn round are once they stick, in cells.
pub(crate) const STUCK: f32 = 42.0;
/// How far from the player each stands as they line up.
const FROM_THE_PLAYER: f32 = 92.0;
/// How fast both draw the ship in, in cells per tick.
const DRAWS: f32 = 0.2;

impl Arena {
    /// The way from the first half to the second, in radians, and how far.
    fn way_between_the_halves(&self) -> (f32, f32) {
        let [(x0, y0), (x1, y1)] = [0, 1].map(|b| self.points(b).0);
        ((y1 - y0).atan2(x1 - x0), (x1 - x0).hypot(y1 - y0))
    }

    /// Both get ready to line up: along the line through the player that has room for both and is
    /// the nearest to the one they are on, or the farthest from it.
    pub(super) fn choose_a_line(&self, play: &mut Play, across: bool) {
        (0..2).for_each(|b| self.takes_its_mark(play, b));
        let (now, _) = self.way_between_the_halves();
        // How far off its place each would be kept by the walls, then how far they turn.
        let costs = |angle: &f32| {
            let kept = self.sides_of_the_player(*angle).into_iter().enumerate().map(|(b, at)| {
                let to = self.spot_for(b, at);
                (to.0 - at.0).hypot(to.1 - at.1)
            });
            let turns = (angle - now).sin().abs();
            kept.sum::<f32>() + 40.0 * if across { 1.0 - turns } else { turns }
        };
        let lines = (-6..6).map(|k| now + k as f32 * PI / 12.0);
        play.swings = lines.min_by(|a, b| costs(a).total_cmp(&costs(b))).unwrap_or(now);
    }

    /// Where each half would be, on both sides of the player along that line.
    fn sides_of_the_player(&self, angle: f32) -> [(f32, f32); 2] {
        let ((sin, cos), p) = (angle.sin_cos(), self.player);
        [-FROM_THE_PLAYER, FROM_THE_PLAYER].map(|side| (p.x + side * cos, p.y + side * sin))
    }

    /// Glides, one on each side of the player, along that line; whoever is near is drawn in.
    pub(super) fn line_up(&mut self, play: &mut Play, speed: f32) {
        for (b, at) in self.sides_of_the_player(play.swings).into_iter().enumerate() {
            play.runs[b].to = self.spot_for(b, at);
        }
        let places = [0, 1].map(|b| {
            let (at, to) = (play.runs[b].at, play.runs[b].to);
            let far = (to.0 - at.0).hypot(to.1 - at.1);
            let by = speed.min(far) / far.max(0.01);
            (b, (at.0 + by * (to.0 - at.0), at.1 + by * (to.1 - at.1)), self.pose_of_a_half(b, 2))
        });
        // Never one in the other.
        let apart = (places[0].1.0 - places[1].1.0).hypot(places[0].1.1 - places[1].1.1);
        if apart > (STUCK + 24.0).min(self.way_between_the_halves().1) && self.put_the_halves(&places, 0.0) {
            places.iter().for_each(|&(b, at, _)| play.runs[b].at = at);
        }
        self.draw_the_ship(DRAWS);
    }

    /// The step of its turn that has it look at the other one, so many further than now at most.
    fn pose_of_a_half(&self, b: usize, most: i64) -> u32 {
        let pose = self.boss.as_ref().expect("a boss").bodies[b].pose;
        let wanted = self.way_between_the_halves().0 - FRAC_PI_2 - pose as f32 * TAU / POSES as f32;
        let off = (wanted + PI).rem_euclid(TAU) - PI;
        turned_further(pose, ((off * POSES as f32 / TAU).round() as i64).clamp(-most, most))
    }

    fn put_the_halves(&mut self, places: &[(usize, (f32, f32), u32)], hard: f32) -> bool {
        let (angle, far) = self.way_between_the_halves();
        let (from, p) = (self.points(0).0, (self.player.x, self.player.y));
        // Aside from their line, on the side one is on.
        let (ux, uy) = (-angle.sin(), angle.cos());
        let side = if (p.0 - from.0) * ux + (p.1 - from.1) * uy < 0.0 { -1.0 } else { 1.0 };
        let out = |by: f32| (side * by * ux, side * by * uy);
        // Against a wall there is no room aside: along it, away from the other half rather than to it,
        // and never as far as past a half.
        let (dx, dy) = (angle.cos(), angle.sin());
        let back = if (p.0 - from.0) * dx + (p.1 - from.1) * dy < far / 2.0 { -1.0 } else { 1.0 };
        let along = |by: f32| (back * by * dx, back * by * dy);
        let aside = [2.0, 4.0, 8.0, 14.0, 24.0, 40.0].map(|by| out(by + hard));
        let by_the_wall = [4.0, 10.0, 18.0, 28.0].into_iter().flat_map(|by| [along(by), along(-by)]);
        self.place_bodies(places, aside.into_iter().chain(by_the_wall))
    }

    /// The ship is drawn to the middle between them, for a tick.
    fn draw_the_ship(&mut self, inward: f32) {
        let [(x0, y0), (x1, y1)] = [0, 1].map(|b| self.points(b).0);
        let at = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
        self.whirl = Some(Whirl { at, inward, round: 0.0, reaches: 400.0 });
    }

    /// They rush at each other, that fast: whether they stick now. Whoever is between is crushed,
    /// and thrown aside.
    pub(super) fn rush_together(&mut self, play: &mut Play, speed: f32, events: &mut Events) -> bool {
        (0..2).for_each(|b| self.takes_its_mark(play, b));
        let (angle, far) = self.way_between_the_halves();
        let (sin, cos) = angle.sin_cos();
        let by = speed.min((far - STUCK) / 2.0).max(0.0);
        let near = |b: usize, side: f32| {
            let at = play.runs[b].at;
            (b, (at.0 + side * by * cos, at.1 + side * by * sin), self.pose_of_a_half(b, 4))
        };
        let places = [near(0, 1.0), near(1, -1.0)];
        if self.is_touched(3.0) && self.is_between_the_halves() {
            let (x, y) = self.points(0).0;
            let side = if (self.player.y - y) * cos - (self.player.x - x) * sin < 0.0 { -1.0 } else { 1.0 };
            self.hit_player((-sin * side, cos * side), events);
        }
        self.put_the_halves(&places, 4.0);
        far - 2.0 * by <= STUCK + 1.0
    }

    fn is_between_the_halves(&self) -> bool {
        let ((angle, far), (x, y)) = (self.way_between_the_halves(), self.points(0).0);
        let along = (self.player.x - x) * angle.cos() + (self.player.y - y) * angle.sin();
        (0.0..far).contains(&along)
    }

    /// They let go of each other, one on each side, that fast.
    pub(super) fn part(&mut self, play: &mut Play, speed: f32) {
        (0..2).for_each(|b| self.takes_its_mark(play, b));
        let (sin, cos) = self.way_between_the_halves().0.sin_cos();
        let near = |b: usize, side: f32| {
            let at = play.runs[b].at;
            let pose = self.boss.as_ref().expect("a boss").bodies[b].pose;
            (b, self.spot_for(b, (at.0 + side * speed * cos, at.1 + side * speed * sin)), pose)
        };
        let places = [near(0, -1.0), near(1, 1.0)];
        self.put_the_halves(&places, 0.0);
    }

    /// The line they rush along, for who has to get out of the way.
    pub(super) fn line_of_the_halves(&self, half: f32) -> ((f32, f32), (f32, f32), f32) {
        (self.points(0).0, self.points(1).0, half)
    }
}
