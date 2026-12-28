// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn from its side: it runs to the left or to the right, mirrored, its head up or
//! down a little.

use super::middle;
use crate::arena::{Arena, Events};
use crate::boss::drawing::{MIRRORED, POSES};
use crate::boss::kit::{Goal, Move, Play};
use crate::boss::{Act, BossKind, Mood};
use crate::structure::Rect;
use std::f32::consts::TAU;

/// A point of the map, or how far from one, in cells.
type Spot = (f32, f32);

/// How far its middle stays from the walls of its room, in cells: from those at its ends, from
/// that over it, where its rider just has room, and from that under its hooves. Nobody has room
/// to stand between it and a wall.
const APART: f32 = 64.0;
const OVER: f32 = 57.0;
const UNDER: f32 = 45.0;
/// Half as tall as it is, its hooves and ears included.
const HALF: f32 = 48.0;
/// The most its head goes up or down, as a slope.
const SLOPE: f32 = 0.36;
/// How wide its pools are around their middle, across and down.
const POOL: (f32, f32) = (40.0, 18.0);

/// The pools of a room, one at each end, where the feet of what stops there are.
fn pools(room: Rect) -> [(f32, f32); 2] {
    let y = middle(room).1;
    [room.0 as f32 + APART, room.2 as f32 - APART].map(|x| (x, y))
}

impl Arena {
    /// The pools of the boss's room, and how wide each is, for one that carries people off.
    pub fn pools(&self) -> Option<([Spot; 2], Spot)> {
        let boss = self.boss.as_ref()?;
        boss.kind.has_pools().then(|| (pools(self.lair.as_ref().expect("a boss has a lair").room), POOL))
    }

    /// Goes there from where it was as the step began, and makes the step last as long as that
    /// takes.
    pub(super) fn gallop(&mut self, play: &mut Play, to: Goal, speed: f32, tick: u64) {
        if tick == play.from {
            play.left = self.points(play.body).0;
            if to != Goal::Through {
                play.aimed = self.goal(play.left, to);
            }
            let far = (play.aimed.0 - play.left.0).hypot(play.aimed.1 - play.left.1);
            // Two ticks at least, there already or not: who follows it sees it arrive.
            play.until = tick + ((far / speed).ceil() as u64).max(1) + 1;
        }
        let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
        let share = ((tick - play.from) as f32 / (play.until - play.from - 1).max(1) as f32).min(1.0);
        let at = (x0 + (x1 - x0) * share, y0 + (y1 - y0) * share);
        self.run_to(play.body, at, (x1 - x0, y1 - y0));
    }

    /// Faces the player where it stands; where it will run to is settled by then.
    pub(super) fn rear(&mut self, play: &mut Play, tick: u64) {
        let at = self.points(play.body).0;
        if tick == play.from {
            (play.left, play.aimed) = (at, self.goal(at, Goal::Through));
        }
        self.run_to(play.body, at, (play.aimed.0 - at.0, 0.0));
    }

    /// Where what is about to run through the room, or does, comes from and goes to: all that is
    /// that near to its line is in its way.
    pub fn runs(&self) -> Option<(Spot, Spot, f32)> {
        let boss = self.boss.as_ref()?;
        let (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) = (boss.kind, boss.mood) else { return None };
        let half = match recipe.step(play)?.moves {
            Move::Rear | Move::Gallop { to: Goal::Through, .. } => HALF,
            Move::Crouch | Move::LeapToTheMast => Self::leaps_as_wide_as(),
            Move::Hum { half } | Move::Meet { half, .. } => return Some(self.line_of_the_halves(half)),
            Move::Eye { half, .. } | Move::Dash { half, .. } | Move::Own { half } => {
                return Some(self.way_of_a_run(&play, play.body, half));
            }
            Move::Settle { .. } | Move::Roll { .. } => self.reach_of(play.body),
            _ => return None,
        };
        Some((self.points(play.body).0, play.aimed, half))
    }

    /// The same for all of its bodies that do.
    pub fn all_runs(&self) -> Vec<(Spot, Spot, f32)> {
        let play = self.boss.as_ref().and_then(|b| match (b.kind, b.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) => Some((recipe.step(play)?.moves, play)),
            _ => None,
        });
        let Some((Move::Pack { half }, play)) = play else { return self.runs().into_iter().collect() };
        let those = (0..play.runs.len()).filter(|b| play.warns & (1 << b) != 0);
        those.map(|b| self.way_of_a_run(&play, b, half)).collect()
    }

    fn goal(&self, (x, y): (f32, f32), to: Goal) -> (f32, f32) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (low, high) = (room.0 as f32 + APART, room.2 as f32 - APART);
        let near = if x - low < high - x { 0 } else { 1 };
        let pool = |k: usize| pools(room)[k];
        match to {
            Goal::NearEnd => pool(near),
            Goal::FarPool => pool(1 - near),
            Goal::Through => {
                let (dx, dy) = (self.player.x - x, self.player.y - y);
                // From too near to an end, to the other one.
                let end = if dx > 0.0 { high } else { low };
                let end = if (end - x).abs() < 40.0 { low + high - end } else { end };
                let slope = if (end - x) * dx > 0.0 { dy / dx.abs().max(1.0) } else { 0.0 };
                let to = y + slope.clamp(-SLOPE, SLOPE) * (end - x).abs();
                (end, to.clamp(room.1 as f32 + OVER, room.3 as f32 - UNDER))
            }
        }
    }

    /// Puts it there, as it looks going that way.
    fn run_to(&mut self, body: usize, at: (f32, f32), (dx, dy): (f32, f32)) {
        let was = self.boss.as_ref().expect("a boss").bodies[body].pose;
        let right = if dx == 0.0 { was >= MIRRORED } else { dx > 0.0 };
        let lean = (dy / dx.abs().max(1.0)).clamp(-SLOPE, SLOPE).atan() * POSES as f32 / TAU;
        // Its nose down is clockwise for one that goes right.
        let steps = if right { lean } else { -lean }.round().rem_euclid(POSES as f32) as u32 % POSES;
        let pose = steps + if right { MIRRORED } else { 0 };
        let (from, p) = (self.points(body).0, (self.player.x, self.player.y));
        let along = (at.0 - from.0, at.1 - from.1);
        let (ox, oy) = (p.0 - at.0, p.1 - at.1);
        let far = ox.hypot(oy).max(1.0);
        let out = |by: f32| (by * ox / far, by * oy / far);
        let pushes = [along, (2.0 * along.0, 2.0 * along.1), out(3.0), out(6.0), out(10.0)];
        self.place_bodies(&[(body, at, pose)], pushes);
    }

    /// It lets them go in the water: a point of the hull.
    pub(crate) fn drown_the_player(&mut self, events: &mut Events) {
        let toward = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let (dx, dy) = (toward.0 - self.player.x, toward.1 - self.player.y);
        let far = dx.hypot(dy).max(1.0);
        self.hit_player((dx / far, dy / far), events);
    }

    /// It runs over them.
    pub(crate) fn trample_the_player(&mut self, events: &mut Events) {
        let (x, y) = self.points(0).0;
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(1.0);
        self.hit_player((dx / far, dy / far), events);
    }
}
