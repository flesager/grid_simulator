// SPDX-License-Identifier: GPL-3.0-or-later
//! What flies on a line: the kite over everything, its line down to the reel, and the knots
//! that hang on it, on the ground.

use crate::arena::winds::to_the_wall;
use crate::arena::{Arena, Zone};
use crate::boss::drawing::{POSES, turned_further};
use crate::boss::kit::Play;
use crate::boss::kit::kite::REEL_BODY as REEL;
use std::f32::consts::{FRAC_PI_2, TAU};

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KiteAct {
    /// Goes round its reel, as far as its line lets it.
    Glides,
    /// Settles its lane, through where the player is going, and turns to it.
    Aims,
    /// Goes down it.
    Dives,
}

/// Its bodies.
const KITE: usize = 0;
const KNOTS: [usize; 3] = [1, 2, 3];
/// Where the knots hang along the line, from the kite, and how much it sags in its middle.
const HANG: [f32; 3] = [0.32, 0.54, 0.76];
const SAGS: f32 = 0.1;
/// Its nose, from the point it turns round, as it is drawn.
const NOSE: f32 = 33.0;
/// How far it goes from its reel, for so many knots left.
const REACH: [f32; 4] = [120.0, 130.0, 150.0, 175.0];
/// How fast it glides, and turns, a step of its drawing at a time; half as wide as its lane is.
const GLIDES: f32 = 1.1;
const TURNS: u32 = 4;
const HALF: f32 = 29.0;

impl Arena {
    /// The line of the kite, from its nose to its reel, if this is one: so many points along it.
    pub fn line(&self, points: usize) -> Vec<(f32, f32)> {
        let boss = self.boss.as_ref().filter(|b| b.kind.has_a_line() && b.is_awake());
        if boss.is_none() || self.body_box(REEL).is_none() {
            return Vec::new();
        }
        (0..points).map(|k| self.on_the_line(k as f32 / (points - 1) as f32)).collect()
    }

    /// Where its reel lies, if this is a kite.
    pub fn reel(&self) -> Option<(f32, f32)> {
        self.boss.as_ref().filter(|b| b.kind.has_a_line())?;
        Some(self.boss_body(REEL)?.0)
    }

    /// A point of the line, from 0 at its nose to 1 at the reel.
    fn on_the_line(&self, along: f32) -> (f32, f32) {
        let ((x, y), angle) = self.points(KITE);
        let (x0, y0) = (x + NOSE * angle.cos(), y + NOSE * angle.sin());
        let (x1, y1) = self.points(REEL).0;
        let sag = 4.0 * SAGS * along * (1.0 - along) * (x1 - x0).hypot(y1 - y0);
        (x0 + (x1 - x0) * along, y0 + (y1 - y0) * along + sag)
    }

    pub(super) fn fly_the_kite(&mut self, play: &mut Play, act: KiteAct, tick: u64) {
        if !self.is_body_aloft(KITE) {
            self.leave_the_ground(KITE);
        }
        let (at, reel, lasts) = (self.points(KITE).0, self.points(REEL).0, play.until - play.from);
        match act {
            KiteAct::Glides => {
                // Round its reel, on the far side of the player from it now and then.
                let turn = play.way as f32 * tick as f32 * 0.006;
                let far = 0.86 * self.line_reaches();
                let to = self.in_reach((reel.0 + far * turn.cos(), reel.1 + 0.8 * far * turn.sin()));
                let (dx, dy) = (to.0 - at.0, to.1 - at.1);
                let away = dx.hypot(dy);
                let by = GLIDES.min(away) / away.max(1e-3);
                self.fly_there(KITE, (at.0 + by * dx, at.1 + by * dy), self.toward(self.player.x, self.player.y));
            }
            KiteAct::Aims => {
                if tick == play.from {
                    let (x, y) = self.player_soon_at(lasts / 2);
                    let (dx, dy) = (x - at.0, y - at.1);
                    let away = dx.hypot(dy).max(1.0);
                    let (ux, uy) = (dx / away, dy / away);
                    // From where it is to the wall, or to the end of its line.
                    let room = self.lair.as_ref().expect("a boss has a lair").room;
                    let far = to_the_wall(room, at, (ux, uy)) - HALF * 0.5;
                    let far = (1..far.max(2.0) as u32).rev().map(|d| d as f32);
                    let ends = |d: &f32| {
                        let (x, y) = (at.0 + d * ux, at.1 + d * uy);
                        (x - reel.0).hypot(y - reel.1) <= self.line_reaches() + 40.0
                    };
                    let far = far.into_iter().find(ends).unwrap_or(60.0).max(away.min(60.0));
                    (play.left, play.aimed) = (at, (at.0 + far * ux, at.1 + far * uy));
                    self.call_strike(Zone::Lane { from: at, to: play.aimed, half: HALF }, lasts);
                }
                self.fly_there(KITE, at, self.toward(play.aimed.0, play.aimed.1));
            }
            KiteAct::Dives => {
                let share = ((tick - play.from) as f32 / 60.0).min(1.0);
                let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
                let to = (x0 + (x1 - x0) * share, y0 + (y1 - y0) * share);
                // Half of it over the rock, at most: past that is the end of the map.
                let room = self.lair.as_ref().expect("a boss has a lair").room;
                let within = |v: f32, low: usize, high: usize| v.clamp(low as f32 + 14.0, high as f32 - 14.0);
                let to = (within(to.0, room.0, room.2), within(to.1, room.1, room.3));
                let pose = self.boss.as_ref().expect("a boss").bodies[KITE].pose;
                self.fly_there(KITE, to, pose);
                if share >= 1.0 && tick.is_multiple_of(7) {
                    // The other way round, next time.
                    play.way = if self.rng_of(tick) { 1 } else { -1 };
                }
            }
        }
        // Slower for the eye than for the ground: one tick in two.
        if tick.is_multiple_of(2) {
            self.hang_the_knots();
        }
    }

    /// Heads or tails, the same for the same tick.
    fn rng_of(&self, tick: u64) -> bool {
        (tick as f32 * 0.618_034).fract() < 0.5
    }

    /// How far from its reel its line lets it go.
    fn line_reaches(&self) -> f32 {
        REACH[KNOTS.iter().filter(|&&k| self.body_box(k).is_some()).count()]
    }

    /// The nearest point to this one in reach, and over the room.
    fn in_reach(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (rx, ry) = self.points(REEL).0;
        let (dx, dy) = (x - rx, y - ry);
        let by = (self.line_reaches() / dx.hypot(dy).max(1.0)).min(1.0);
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let within = |v: f32, low: usize, high: usize| v.clamp(low as f32 + 38.0, high as f32 - 38.0);
        (within(rx + by * dx, room.0, room.2), within(ry + by * dy, room.1, room.3))
    }

    /// The next step of its turn toward that point.
    fn toward(&self, x: f32, y: f32) -> u32 {
        let (at, _) = self.points(KITE);
        let pose = self.boss.as_ref().expect("a boss").bodies[KITE].pose;
        let aims = ((y - at.1).atan2(x - at.0) - FRAC_PI_2).rem_euclid(TAU) * POSES as f32 / TAU;
        let off = (aims as i64 - pose as i64).rem_euclid(POSES as i64) as u32;
        let steps = off.min(POSES - off).min(TURNS);
        turned_further(pose, if off <= POSES / 2 { steps as i64 } else { -(steps as i64) })
    }

    /// The knots left go where the line is: along it, and the player in their way aside.
    fn hang_the_knots(&mut self) {
        for (k, along) in KNOTS.into_iter().zip(HANG) {
            if self.body_box(k).is_none() {
                continue;
            }
            let (from, to) = (self.points(k).0, self.on_the_line(along));
            let (dx, dy) = (to.0 - from.0, to.1 - from.1);
            let far = dx.hypot(dy);
            // A line has no weight, but a knot has: it lags behind.
            let by = (0.12 * far).min(2.6) / far.max(1e-3);
            if far < 1.0 {
                continue;
            }
            let at = (from.0 + by * dx, from.1 + by * dy);
            let (a, b) = (self.on_the_line(along - 0.04), self.on_the_line(along + 0.04));
            let slope = ((b.1 - a.1).atan2(b.0 - a.0) * POSES as f32 / TAU / 6.0).round() * 6.0;
            // Lying along it either way: the shorter turn.
            let pose = (slope.rem_euclid(POSES as f32 / 2.0)) as u32;
            let (px, py) = (self.player.x - at.0, self.player.y - at.1);
            let off = px.hypot(py).max(1.0);
            let out = |by: f32| (by * px / off, by * py / off);
            let pushes = [(0.0, 0.0), (2.0 * by * dx, 2.0 * by * dy), out(2.0), out(4.0), out(8.0)];
            self.place_bodies(&[(k, at, pose)], pushes);
        }
    }
}
