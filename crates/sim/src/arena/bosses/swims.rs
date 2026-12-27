// SPDX-License-Identifier: GPL-3.0-or-later
//! A chain that swims under the ice: its head goes round, each link follows where it went; one, or
//! all of them, come up through it, and break it there.

use super::{Moving, middle};
use crate::arena::{Arena, Zone};
use crate::boss::drawing::pose_of;
use crate::structure::Structure;
use std::f32::consts::{FRAC_PI_2, TAU};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How fast a link goes under the ice to where it has to be, in cells per tick, at most.
const HURRIES: f32 = 3.5;
/// It is drawn no more often: turning so many links costs a lot.
const EVERY: u64 = 3;
/// How far round where one comes up the ice breaks, in cells.
const HOLE: f32 = 19.0;
/// How far from the walls of the room it swims.
const FROM_THE_WALLS: f32 = 46.0;

/// How it swims.
#[derive(Clone, Debug)]
pub(crate) struct Swim {
    /// Where its head went, a point every cell, the last one now.
    trail: Vec<Spot>,
    angle: f32,
    /// The links that are about to come up: where.
    called: Vec<(usize, Spot)>,
}

impl Arena {
    fn swim(&self) -> Option<&Swim> {
        match &self.moving {
            Some(Moving::Swim(swim)) => Some(swim),
            _ => None,
        }
    }

    /// All of it goes under, its head first: `chain`, in order, is there from then on.
    pub(crate) fn dive(&mut self, chain: &[usize]) {
        let at = self.points(0).0;
        for &b in chain {
            if self.body_box(b).is_none() {
                self.put_there(&[(b, at, 0)], true);
            }
            self.leave_the_ground(b);
        }
        self.find_room_for_the_player();
        let trail = (0..400).rev().map(|k| (at.0, at.1 - k as f32 * 0.02)).collect();
        self.moving = Some(Moving::Swim(Swim { trail, angle: FRAC_PI_2, called: Vec::new() }));
    }

    pub(crate) fn is_swimming(&self) -> bool {
        self.swim().is_some()
    }

    /// It swims on, that fast, round its room; each link that is under follows its head, `apart`
    /// from one to the next.
    pub(crate) fn swim_on(&mut self, chain: &[usize], apart: f32, speed: f32, way: f32) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (cx, cy) = middle(room);
        let wide = (room.2 - room.0) as f32 / 2.0 - FROM_THE_WALLS;
        let high = (room.3 - room.1) as f32 / 2.0 - FROM_THE_WALLS;
        let (tick, up) = (self.tick, !self.is_body_aloft(chain[0]));
        let Some(Moving::Swim(swim)) = self.moving.as_mut() else { return };
        let head = *swim.trail.last().expect("where it is");
        if !up && swim.called.iter().all(|c| c.0 != chain[0]) {
            let ahead = ((head.1 - cy) / high).atan2((head.0 - cx) / wide) + 0.45 * way;
            // It winds as it goes.
            let sway = 1.0 + 0.28 * (tick as f32 * 0.022).sin();
            let to = (cx + sway * wide * ahead.cos(), cy + sway * high * ahead.sin());
            let toward = (to.1 - head.1).atan2(to.0 - head.0);
            let off = (toward - swim.angle + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0;
            swim.angle += off.clamp(-0.035, 0.035);
            let next = (head.0 + speed * swim.angle.cos(), head.1 + speed * swim.angle.sin());
            swim.trail.push(next);
            let most = 600;
            if swim.trail.len() > 2 * most {
                swim.trail.drain(..most);
            }
        }
        let swim = swim.clone();
        for (k, &b) in chain.iter().enumerate() {
            // A third of them each tick: as often as one sees them move.
            if !(tick + k as u64).is_multiple_of(EVERY) || !self.is_body_aloft(b) || self.body_box(b).is_none() {
                continue;
            }
            let back = (k as f32 * apart / speed.max(0.1)) as usize;
            let of = |back: usize| swim.trail[swim.trail.len().saturating_sub(1 + back)];
            let (slot, before) = (of(back), of(back + 6));
            let called = swim.called.iter().find(|c| c.0 == b).map(|c| c.1);
            let to = called.unwrap_or(slot);
            let at = self.points(b).0;
            let (dx, dy) = (to.0 - at.0, to.1 - at.1);
            let far = dx.hypot(dy);
            let by = (HURRIES * EVERY as f32).min(far) / far.max(0.01);
            let next = (at.0 + by * dx, at.1 + by * dy);
            let angle = if called.is_some() {
                (self.player.y - next.1).atan2(self.player.x - next.0)
            } else if far > 8.0 {
                dy.atan2(dx)
            } else {
                (slot.1 - before.1).atan2(slot.0 - before.0)
            };
            self.fly_there(b, next, pose_of(angle));
        }
    }

    /// That link will come up there: the ground is struck then, in so many ticks.
    pub(crate) fn call_a_link(&mut self, link: usize, at: Spot, after: u64) {
        // Right where they are, in a corner too: it comes up as near as it holds.
        self.strike_there(at, 24.0, after);
        let at = self.spot_for(link, at);
        if let Some(Moving::Swim(swim)) = self.moving.as_mut() {
            swim.called.retain(|c| c.0 != link);
            swim.called.push((link, at));
        }
    }

    /// It does: through the ice, that breaks round it.
    pub(crate) fn come_up(&mut self, link: usize) {
        let at = self.swim().and_then(|s| s.called.iter().find(|c| c.0 == link)).map(|c| c.1);
        if let Some(at) = at.filter(|_| self.body_box(link).is_some() && self.is_body_aloft(link)) {
            let pose = self.boss.as_ref().expect("a boss").bodies[link].pose;
            self.fly_there(link, at, pose);
            self.land(link);
            self.turn_the_waters(false, |p| (p.0 - at.0).hypot(p.1 - at.1) < HOLE);
        }
    }

    /// It goes under again.
    pub(crate) fn go_under(&mut self, link: usize) {
        self.leave_the_ground(link);
        if let Some(Moving::Swim(swim)) = self.moving.as_mut() {
            swim.called.retain(|c| c.0 != link);
            // Its head goes on from where it came up.
            if link == 0 {
                let at = self.boss.as_ref().map(|b| b.bodies[0]);
                if let Some(b) = at {
                    swim.trail.push((b.corner.0 as f32 + b.pivot.0, b.corner.1 as f32 + b.pivot.1));
                }
            }
        }
    }

    /// Whether this is a part that swims where the ice is gone: nobody sees it there.
    pub fn is_under_dark_water(&self, s: &Structure) -> bool {
        let under = self.is_swimming() && s.is_of_a_boss() && s.is_aloft();
        under && self.ice_at(s.center()) == Some(false)
    }

    /// The ring it makes, its tail in its mouth: struck in so many ticks.
    pub(crate) fn call_a_ring(&mut self, at: Spot, radius: f32, half: f32, after: u64) {
        self.call_strike(Zone::Ring { at, inner: radius - half, outer: radius + half }, after);
    }

    /// All of it on a circle, its head at that angle, each link behind the one before: up, or still
    /// under.
    pub(crate) fn lie_in_a_ring(&mut self, chain: &[usize], at: Spot, radius: f32, angle: f32, apart: f32) {
        if !self.tick.is_multiple_of(EVERY) {
            return;
        }
        let step = apart / radius;
        let there: Vec<usize> = chain.iter().copied().filter(|&b| self.body_box(b).is_some()).collect();
        let place = |k: usize| {
            let a = angle - k as f32 * step;
            // Its head looks in a little: its mouth is within reach.
            let looks = a + FRAC_PI_2 + if k == 0 { 0.7 } else { 0.0 };
            ((at.0 + radius * a.cos(), at.1 + radius * a.sin()), pose_of(looks))
        };
        // A third of them turn at a time: the others only go on.
        let (turn, up) = ((self.tick / EVERY) as usize % 3, !there.iter().any(|&b| self.is_body_aloft(b)));
        let pose = |k: usize, b: usize, pose: u32| {
            if up && k % 3 != turn { self.boss.as_ref().expect("a boss").bodies[b].pose } else { pose }
        };
        let places: Vec<_> = there.iter().enumerate().map(|(k, &b)| (b, place(k).0, pose(k, b, place(k).1))).collect();
        if there.iter().any(|&b| self.is_body_aloft(b)) {
            places.iter().for_each(|&(b, at, pose)| self.fly_there(b, at, pose));
            return;
        }
        let (px, py) = (self.player.x - at.0, self.player.y - at.1);
        let off = px.hypot(py).max(1.0);
        // In, or out, whichever is the nearer.
        let way = if off < radius { -1.0 } else { 1.0 };
        let out = |by: f32| (way * by * px / off, way * by * py / off);
        self.place_bodies(&places, [out(2.0), out(4.0), out(8.0), out(16.0), out(-8.0), out(-24.0)]);
    }

    /// All of it comes up where it is, and the ice breaks along it.
    pub(crate) fn come_up_in_a_ring(&mut self, chain: &[usize], at: Spot, radius: f32) {
        for &b in chain {
            if self.body_box(b).is_some() && self.is_body_aloft(b) {
                self.come_down_there(b);
            }
        }
        self.turn_the_waters(false, |p| ((p.0 - at.0).hypot(p.1 - at.1) - radius).abs() < 14.0);
    }
}
