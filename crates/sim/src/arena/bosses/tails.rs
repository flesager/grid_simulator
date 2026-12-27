// SPDX-License-Identifier: GPL-3.0-or-later
//! Heads that each drag a tail of glass: nothing meets its links, that are only drawn, but its end
//! can be hurt. Once that is gone a crack runs up the links to the head, that bursts.

use super::Moving;
use crate::arena::projectiles::Projectile;
use crate::arena::{Arena, Events};
use crate::boss::drawing::pose_of;
use crate::boss::kit::{Besides, Play, Shot};
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::TAU;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How many heads there may be: the end of the tail of each is so many bodies after it.
pub(crate) const HEADS: usize = 6;
/// The links of a tail, how far the first one is from the point of its head, how far apart they
/// are, and how far the end is.
const LINKS: usize = 7;
const FIRST: f32 = 30.0;
const APART: f32 = 12.0;
const END: f32 = 120.0;
/// They are moved no more often: turning a body costs a lot.
const EVERY: u64 = 3;

/// Where each head went, a point every cell, the last one now.
pub(super) type Trails = [Vec<Spot>; HEADS];

/// A tail, as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct TailLook {
    /// Each link from the head: where it is, and the way to the one before, in radians.
    pub links: Vec<(Spot, f32)>,
    /// Those, from the end, that a crack got to.
    pub cracked: usize,
}

/// The point so far back along a trail, and the way it goes there.
fn back_along(trail: &[Spot], far: f32) -> (Spot, f32) {
    let of = |back: f32| trail[trail.len().saturating_sub(1 + back as usize)];
    let (at, before, after) = (of(far), of(far + 5.0), of((far - 5.0).max(0.0)));
    (at, (after.1 - before.1).atan2(after.0 - before.0))
}

impl Arena {
    fn trails(&self) -> Option<&Trails> {
        if let Some(Moving::Tails(trails)) = &self.moving { Some(trails) } else { None }
    }

    /// A head is there, its tail straight behind it, away from the middle of its room.
    pub(crate) fn bring_a_head(&mut self, play: &mut Play, head: usize, at: Spot) {
        let c = self.middle_of_the_lair();
        let far = (c.0 - at.0).hypot(c.1 - at.1).max(1.0);
        let (ux, uy) = ((c.0 - at.0) / far, (c.1 - at.1) / far);
        let at = self.spot_for(head, at);
        self.put_there(&[(head, at, pose_of(uy.atan2(ux)))], true);
        // Coiled behind it: there may be a wall.
        let trail = (0..160).rev().map(|k| {
            let k = k as f32;
            let turn = uy.atan2(ux) + TAU / 2.0 + 0.045 * k;
            (at.0 + 22.0 * (turn.cos() + ux), at.1 + 22.0 * (turn.sin() + uy))
        });
        let trail: Vec<Spot> = trail.collect();
        let end = back_along(&trail, END);
        self.put_there(&[(HEADS + head, end.0, pose_of(end.1))], true);
        self.find_room_for_the_player();
        self.takes_its_mark(play, head);
        let mut trails = self.trails().cloned().unwrap_or_default();
        trails[head] = trail;
        self.moving = Some(Moving::Tails(trails));
    }

    /// Whether a body of that number is there.
    pub(crate) fn has_a_body(&self, body: usize) -> bool {
        self.body_box(body).is_some()
    }

    /// Whether a part of the boss of this name is still to come.
    pub(crate) fn waits_to_come(&self, name: &'static str) -> bool {
        let parts = self.boss.as_ref().expect("a boss");
        parts.named(name).any(|i| self.structures[i].is_away())
    }

    /// Whether a wave breaks on that body now: glass slides on.
    pub(crate) fn is_pushed_by_waves(&self, body: usize) -> bool {
        const PUSHES: f32 = 0.25;
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return false };
        let (cx, cy) = ((x0 + x1) / 2, (y0 + y1) / 2);
        let round = [(x0.saturating_sub(3), cy), (x1 + 3, cy), (cx, y0.saturating_sub(3)), (cx, y1 + 3)];
        round.iter().any(|&(x, y)| self.medium.value(x, y).abs() > PUSHES)
    }

    /// Whether that head is there, its tail whole.
    pub(crate) fn is_a_whole_tear(&self, head: usize) -> bool {
        self.body_box(head).is_some() && self.body_box(HEADS + head).is_some()
    }

    /// Each tail follows its head.
    pub(crate) fn drag_the_tails(&mut self) {
        for head in 0..HEADS {
            if self.body_box(head).is_none() {
                continue;
            }
            let at = self.points(head).0;
            let Some(Moving::Tails(trails)) = self.moving.as_mut() else { return };
            let trail = &mut trails[head];
            let Some(&last) = trail.last() else { continue };
            let far = (at.0 - last.0).hypot(at.1 - last.1);
            for k in 1..=far as usize {
                let share = k as f32 / far;
                trail.push((last.0 + share * (at.0 - last.0), last.1 + share * (at.1 - last.1)));
            }
            if trail.len() > 800 {
                trail.drain(..400);
            }
            let (end, angle) = back_along(trail, END);
            let moves = far >= 1.0 && (self.tick + head as u64).is_multiple_of(EVERY);
            if moves && self.body_box(HEADS + head).is_some() {
                let pushes = [2.0, 4.0, 8.0, 14.0].into_iter().flat_map(|by| {
                    (0..8).map(move |k| {
                        let (sin, cos) = (k as f32 * TAU / 8.0).sin_cos();
                        (by * cos, by * sin)
                    })
                });
                self.place_bodies(&[(HEADS + head, end, pose_of(angle))], pushes);
            }
        }
    }

    /// The tails, drawn; `cracks` tells since when a crack runs up each, and how fast.
    pub fn glass_tails(&self) -> Vec<TailLook> {
        let Some(trails) = self.trails() else { return Vec::new() };
        let cracks = match self.boss.as_ref().and_then(|b| b.besides(self.tick)) {
            Some(Besides::Cracks(all)) => all,
            _ => [None; HEADS],
        };
        let there = (0..HEADS).filter(|&h| self.body_box(h).is_some() && !trails[h].is_empty());
        there
            .map(|h| {
                let links = (0..LINKS).map(|k| back_along(&trails[h], FIRST + APART * k as f32)).collect();
                let since = cracks[h];
                TailLook { links, cracked: since.map_or(0, |t| (t / CRACK_CLIMBS) as usize).min(LINKS) }
            })
            .collect()
    }

    /// A head bursts: it is gone, its splinters fly.
    pub(crate) fn burst_a_head(&mut self, head: usize, count: usize, shot: Shot, events: &mut Events) {
        let (x, y) = self.points(head).0;
        events.shattered += 1;
        self.send_away(head);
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

/// How many ticks a crack takes from one link to the next.
pub(crate) const CRACK_CLIMBS: u64 = 21;
