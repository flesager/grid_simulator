// SPDX-License-Identifier: GPL-3.0-or-later
//! A guard in one rank, that marches and wheels as one; mirrors that go round who they hide; and
//! who sits on the far side of a lake.

use super::middle;
use crate::arena::{Arena, Zone};
use crate::boss::drawing::pose_of;
use crate::boss::kit::Play;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::ops::Range;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far from one of them to the next.
const APART: f32 = 28.0;
/// How far one of them goes from its point, at most.
const REACH: f32 = 20.0;
/// How far from the wall it faces it halts, in cells: one still gets away along it. Its thrusts go
/// that far.
const FROM_THE_WALL: f32 = 40.0;
/// How far it marches at least before it wheels again: else who stands slantwise of it, once on a
/// side and once on the other, would have it wheel for ever.
const AT_LEAST: f32 = 45.0;

impl Arena {
    /// The bodies of a rank that stand, from its left to its right.
    pub(crate) fn rank(&self, bodies: Range<usize>) -> Vec<usize> {
        bodies.filter(|&b| self.body_box(b).is_some()).collect()
    }

    /// It marches on the player for a tick, that fast, its middle at `play.aimed`, looking at the
    /// angle in `play.swings`: across the room or along it, never slantwise, or a corner would be
    /// out of its reach. Once they are beside it or behind, it wheels, so much at most, in radians.
    /// It closes up as it loses some.
    pub(crate) fn march(&mut self, play: &mut Play, bodies: Range<usize>, speed: f32, wheels: f32) {
        // As often as one sees it.
        const EVERY: u64 = 3;
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let (rank, by) = (self.rank(bodies), EVERY as f32);
        let ((x, y), p) = (play.aimed, self.player);
        let (dx, dy) = (p.x - x, p.y - y);
        let quarter = (play.swings / FRAC_PI_2).round() * FRAC_PI_2;
        let is_straight = (play.swings - quarter).abs() < 0.03;
        // `runs[0].at.0` is how far it marched since it wheeled.
        let ahead = dx * quarter.cos() + dy * quarter.sin();
        // Halfway round, it goes through a straight angle too: it does not choose again there.
        let left = (play.left.0 - play.swings + PI).rem_euclid(TAU) - PI;
        let has_wheeled = left.abs() < 0.03;
        if is_straight && has_wheeled && ahead < 12.0 && (play.runs[0].at.0 > AT_LEAST || ahead < -12.0) {
            play.runs[0].at.0 = 0.0;
            // To the side they are the farther on.
            let across = dx.abs() > dy.abs();
            let to = if across { (dx.signum(), 0.0) } else { (0.0, dy.signum()) };
            play.left.0 = to.1.atan2(to.0);
        }
        let off = (play.left.0 - play.swings + PI).rem_euclid(TAU) - PI;
        let angle = play.swings + off.clamp(-wheels * by, wheels * by);
        let (sin, cos) = angle.sin_cos();
        // Forward once it has wheeled, and aside to have them before its middle.
        let goes = if off.abs() < 0.3 { speed * by } else { 0.0 };
        let aside = (dy * cos - dx * sin).clamp(-0.5 * speed * by, 0.5 * speed * by);
        let half = (rank.len().max(1) - 1) as f32 / 2.0 * APART;
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let hold = |v: f32, low: usize, high: usize, far: f32, faces: f32| {
            let far = far + REACH + (FROM_THE_WALL - REACH) * faces;
            let (low, high) = (low as f32 + far, high as f32 - far);
            if low < high { v.clamp(low, high) } else { (low + high) / 2.0 }
        };
        let middle = (
            hold(x + goes * cos - aside * sin, room.0, room.2, half * sin.abs(), cos.abs()),
            hold(y + goes * sin + aside * cos, room.1, room.3, half * cos.abs(), sin.abs()),
        );
        let place = |k: usize| {
            let aside = k as f32 * APART - half;
            (middle.0 - aside * sin, middle.1 + aside * cos)
        };
        let places: Vec<_> = rank.iter().enumerate().map(|(k, &b)| (b, place(k), pose_of(angle))).collect();
        let pushes = [1.0f32, 2.0, 3.0, 5.0, 8.0].map(|by| (by * speed * 3.0 * cos, by * speed * 3.0 * sin));
        if self.place_bodies(&places, pushes) {
            play.runs[0].at.0 += goes;
            (play.aimed, play.swings) = (middle, angle);
        }
    }

    /// It thrusts: the ground right before it, all along it, in so many ticks.
    pub(crate) fn thrust(&mut self, play: &Play, bodies: Range<usize>, reach: f32, after: u64) {
        let half = self.rank(bodies).len() as f32 / 2.0 * APART;
        let (sin, cos) = play.swings.sin_cos();
        let (x, y) = (play.aimed.0 + (14.0 + reach / 2.0) * cos, play.aimed.1 + (14.0 + reach / 2.0) * sin);
        let (from, to) = ((x + half * sin, y - half * cos), (x - half * sin, y + half * cos));
        self.call_strike(Zone::Lane { from, to, half: reach / 2.0 + 4.0 }, after);
    }

    /// These bodies go round another one, each across the way to it, so far from it.
    pub(crate) fn go_round_a_body(&mut self, bodies: Range<usize>, by: usize, far: f32, angle: f32) {
        let ((x, y), count) = (self.points(by).0, bodies.len() as f32);
        let place = |(k, b): (usize, usize)| {
            let a = angle + k as f32 * TAU / count;
            (b, (x + far * a.cos(), y + far * a.sin()), pose_of(a))
        };
        let places: Vec<_> = bodies.enumerate().map(place).filter(|p| self.is_body_in_the_room(p.1)).collect();
        let (px, py) = (self.player.x - x, self.player.y - y);
        let off = px.hypot(py).max(1.0);
        let out = |by: f32| (by * px / off, by * py / off);
        self.place_bodies(&places, [out(2.0), out(5.0), out(10.0), out(18.0)]);
    }

    fn is_body_in_the_room(&self, (x, y): Spot) -> bool {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let holds = |v: f32, low: usize, high: usize| v > low as f32 + REACH && v < high as f32 - REACH;
        holds(x, room.0, room.2) && holds(y, room.1, room.3)
    }

    /// Goes to the other side of the middle of the room from the player, so far from it, that fast,
    /// in radians a tick, and looks at them: `play.swings` is where it is.
    pub(crate) fn sit_across(&mut self, play: &mut Play, body: usize, far: f32, speed: f32) {
        const EVERY: u64 = 3;
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        // Right in the middle, there is no other side.
        if dx.hypot(dy) > 12.0 {
            let off = (dy.atan2(dx) + PI - play.swings + PI).rem_euclid(TAU) - PI;
            let most = speed * EVERY as f32;
            play.swings += off.clamp(-most, most);
        }
        let at = (cx + far * play.swings.cos(), cy + far * play.swings.sin());
        let looks = (self.player.y - at.1).atan2(self.player.x - at.0);
        let (px, py) = (self.player.x - at.0, self.player.y - at.1);
        let off = px.hypot(py).max(1.0);
        let out = |by: f32| (by * px / off, by * py / off);
        self.place_bodies(&[(body, at, pose_of(looks))], [out(2.0), out(5.0), out(10.0), out(18.0), out(30.0)]);
    }

    /// A part of it closes, each tick, by a share of its strength: `worn` while waves wear it, so
    /// that only strong ones get anywhere, and `at_rest` else, much less: what they did stays.
    pub(crate) fn close_again(&mut self, name: &'static str, worn: f32, at_rest: f32) {
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        for i in parts {
            let share = if self.structures[i].stress() > 0.02 { worn } else { at_rest };
            self.structures[i].mend(share);
        }
    }
}
