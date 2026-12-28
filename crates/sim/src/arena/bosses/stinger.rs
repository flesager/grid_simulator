// SPDX-License-Identifier: GPL-3.0-or-later
//! A tail over the back of who walks: its joints and its sting go with the body, or the body turns
//! round the sting, once that is caught.

use crate::arena::Arena;
use crate::boss::drawing::pose_of;
use crate::boss::kit::Besides;
use std::f32::consts::{FRAC_PI_2, PI};

/// A point of the map, in cells, or of a drawing whose front is downward.
type Spot = (f32, f32);

/// A tail held some way: where its two joints and its sting are from the point of the body, front
/// downward, and how much the sting is turned from there, in radians.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tail {
    joints: [Spot; 2],
    sting: Spot,
    turned: f32,
}

pub(crate) const UP: Tail = Tail { joints: [(-3.0, -39.0), (8.0, -59.0)], sting: (25.0, -45.0), turned: -0.42 };
pub(crate) const STRUCK: Tail = Tail { joints: [(7.0, -12.0), (11.0, 12.0)], sting: (8.0, 38.0), turned: 0.0 };
const HELD: Tail = Tail { joints: [(-1.0, -42.0), (-1.0, -68.0)], sting: (0.0, -93.0), turned: PI };
/// Where it grows from.
const ROOT: Spot = (0.0, -24.0);

impl Tail {
    /// On its way from one to the other, from 0 to 1.
    pub(crate) fn between(self, other: Tail, share: f32) -> Tail {
        let mix = |a: Spot, b: Spot| (a.0 + share * (b.0 - a.0), a.1 + share * (b.1 - a.1));
        Tail {
            joints: [mix(self.joints[0], other.joints[0]), mix(self.joints[1], other.joints[1])],
            sting: mix(self.sting, other.sting),
            turned: self.turned + share * (other.turned - self.turned),
        }
    }
}

/// From a drawing whose front is downward to the map, its front that way.
pub(super) fn turned((x, y): Spot, angle: f32) -> Spot {
    let (sin, cos) = (angle - FRAC_PI_2).sin_cos();
    (x * cos - y * sin, x * sin + y * cos)
}

impl Arena {
    /// The ways to push the player off a body.
    fn off_a_body(&self, (x, y): Spot) -> impl Iterator<Item = Spot> + use<> {
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / far, dy / far);
        [2.0, 4.0, 8.0, 14.0, 22.0, 34.0]
            .into_iter()
            .flat_map(move |by| [(by * ux, by * uy), (-by * uy, by * ux), (by * uy, -by * ux)])
    }

    /// The body goes there, its front that way, in radians, and its tail with it.
    pub(crate) fn walk_with_a_tail(&mut self, at: Spot, angle: f32, tail: Tail) -> bool {
        let there = |spot: Spot| {
            let (dx, dy) = turned(spot, angle);
            (at.0 + dx, at.1 + dy)
        };
        let places = [
            (0, at, pose_of(angle)),
            (1, there(tail.joints[0]), pose_of(angle)),
            (2, there(tail.joints[1]), pose_of(angle)),
            (3, there(tail.sting), pose_of(angle + tail.turned)),
        ];
        let places: Vec<_> = places.into_iter().filter(|p| self.has_a_body(p.0)).collect();
        self.place_bodies(&places, self.off_a_body(at))
    }

    /// A body alone goes there, its front that way, in radians.
    pub(crate) fn walk_to_there(&mut self, body: usize, at: Spot, angle: f32) -> bool {
        self.place_bodies(&[(body, at, pose_of(angle))], self.off_a_body(at))
    }

    /// The same, wherever its body is by now.
    pub(crate) fn bring_the_tail(&mut self, tail: Tail) {
        let (at, angle) = self.points(0);
        self.walk_with_a_tail(at, angle, tail);
    }

    /// The front of a body that has it as drawn, in radians on the map.
    pub fn boss_front(&self, body: usize) -> f32 {
        self.front_of(body)
    }

    /// The same, for its rules.
    pub(crate) fn front_of(&self, body: usize) -> f32 {
        self.points(body).1
    }

    /// Where a body has to be for its sting to come down there, from that side.
    pub(crate) fn stands_to_sting(&self, target: Spot, angle: f32) -> Spot {
        let (dx, dy) = turned(STRUCK.sting, angle);
        (target.0 - dx, target.1 - dy)
    }

    /// Held by its sting, that stays there: it pulls, its back to it, and has turned round it to
    /// that angle.
    pub(crate) fn pull_at_the_sting(&mut self, sting: Spot, angle: f32) -> bool {
        let (dx, dy) = turned(HELD.sting, angle);
        self.walk_with_a_tail((sting.0 - dx, sting.1 - dy), angle, HELD)
    }

    /// The heap round the sting, for one that is stuck: where it is, how near it is to melt, from 0 to
    /// 1, and whether it is glass.
    pub fn heap_round_the_sting(&self) -> Option<(Spot, f32, bool)> {
        let Besides::Heap(Some((took, glass))) = self.boss.as_ref()?.besides(self.tick)? else { return None };
        Some((self.points(3).0, took, glass))
    }

    /// The links between the body, its joints and its sting, for one that has such a tail: from the
    /// root to the sting.
    pub fn tail_with_a_sting(&self) -> Option<Vec<Spot>> {
        self.boss.as_ref().filter(|b| !b.is_beaten())?;
        let (at, angle) = self.points(0);
        let (dx, dy) = turned(ROOT, angle);
        let rest = (1..4).filter_map(|b| self.boss_body(b)).map(|b| b.0);
        Some(std::iter::once((at.0 + dx, at.1 + dy)).chain(rest).collect())
    }
}
