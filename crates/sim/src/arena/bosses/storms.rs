// SPDX-License-Identifier: GPL-3.0-or-later
//! What lightning runs through in the room of a boss: what a boss asks of it, and does to it.

use crate::arena::{Arena, Events, Wind, Zone};
use crate::boss::Role;
use crate::boss::drawing::{MIRRORED, pose_of};
use crate::boss::kit::{Besides, Shot};
use crate::structure::{Rect, middle, rects_overlap};
use crate::tuning::BOLT_WARNS;
use std::f32::consts::{PI, TAU};

use super::colossi::back_in;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// What one sees of a boss of the Storm besides its bodies, on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum StormSight {
    /// Roots that drink a gutter dry: the end of the first one, the way they go, and for how much of
    /// the time they do.
    Roots { at: Spot, way: f32, share: f32 },
    /// A glow in the cloud.
    Glow { at: Spot },
    /// A desk that taps: its key, the way its front is, whether the key is down; the line that is lit,
    /// if one is, from where to where; the messages on their way, and whether each burns back; the
    /// middle of each post.
    Line {
        key: Spot,
        way: f32,
        is_down: bool,
        lit: Option<(Spot, Spot)>,
        messages: Vec<(Spot, bool)>,
        posts: [Spot; 3],
    },
    /// The arc about to be from one ball to another, and how near it is, from 0 to 1.
    Arc { from: Spot, to: Spot, near: f32 },
    /// The road one is safe on, how near those who come are, from 0 to 1, or 2; how far along it, from
    /// its middle, the first of them are, and the last; how far their room goes on each side of it.
    Road { from: Spot, to: Spot, near: f32, herd: Option<(f32, f32)>, room: Rect },
    /// The links of a chain, from what drags it, and whether it is held up.
    Chain { links: Vec<Spot>, is_up: bool },
    /// A beam with someone at each end, seen from above: from a door to who is out of it, if one is; and
    /// the way a bird flies, along a wall, if it does.
    Beam { doors: [Spot; 2], out: [Option<Spot>; 2], bird: Option<(Spot, Spot)> },
    /// Three gates that hold the sea: the sill of each, the way its water runs, and how near it is to
    /// open, from 0 to 1, or 2.
    Tide { sills: [Spot; 3], way: f32, near: [f32; 3] },
    /// The clear eye in the dark of a room: how far one sees in it, and for how much of the time one
    /// may one has been out of it.
    Eye { at: Spot, clear: f32, out: f32, room: Rect },
}

/// A rod of the room of a boss.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RodOfALair {
    pub(crate) at: Spot,
    /// Whether lightning is about to fall there, and for how many ticks it has been.
    pub(crate) falls: bool,
    pub(crate) since: u64,
    /// Whether it just did.
    pub(crate) struck: bool,
}

impl Arena {
    /// A point told from the middle of the room, for a boss that faces down, on the map.
    pub(crate) fn in_its_frame(&self, spot: Spot) -> Spot {
        self.in_the_frame(spot)
    }

    /// The same, the other way.
    pub(crate) fn as_in_its_frame(&self, (x, y): Spot) -> Spot {
        let c = self.middle_of_the_lair();
        back_in((x - c.0, y - c.1), self.frame())
    }

    /// So many all round from there, one of them at the player.
    pub(crate) fn ring_from(&mut self, (x, y): Spot, count: usize, shot: Shot) {
        let toward = (self.player.y - y).atan2(self.player.x - x);
        for k in 0..count {
            let angle = toward + k as f32 * TAU / count as f32;
            let out = 10.0 + shot.radius;
            self.throw_from((x + out * angle.cos(), y + out * angle.sin()), angle, shot, 13.0);
        }
    }

    /// A body is there at once, its front that way, over the ground or on it; it comes back if it
    /// was gone.
    pub(crate) fn puts_a_body(&mut self, body: usize, at: Spot, way: f32, is_aloft: bool) {
        let pose = pose_of(way);
        if self.is_body_aloft(body) {
            self.fly_there(body, at, pose);
            if !is_aloft {
                self.come_down_there(body);
            }
        } else {
            self.put_there(&[(body, at, pose)], true);
            if is_aloft {
                self.leave_the_ground(body);
            } else {
                self.find_room_for_the_player();
            }
        }
    }

    /// The same, on the ground, drawn as in a mirror or not.
    pub(crate) fn puts_a_body_as(&mut self, body: usize, at: Spot, way: f32, mirrored: bool) {
        let pose = pose_of(way) + if mirrored { MIRRORED } else { 0 };
        self.put_there(&[(body, at, pose)], true);
        self.find_room_for_the_player();
    }

    /// Whether a point is inside its room.
    pub(crate) fn is_in_the_room(&self, (x, y): Spot) -> bool {
        let inside = |v: f32, low: usize, high: usize| (low as f32 + 2.0..high as f32 - 2.0).contains(&v);
        self.lair_room().is_some_and(|r| inside(x, r.0, r.2) && inside(y, r.1, r.3))
    }

    /// Bodies go there at once, each with its front that way.
    pub(crate) fn put_all(&mut self, places: &[(usize, Spot, f32)]) {
        let places: Vec<_> = places.iter().map(|&(body, at, way)| (body, at, pose_of(way))).collect();
        self.put_there(&places, false);
        self.find_room_for_the_player();
    }

    /// Two bodies that turn as one, the second one so far before the point of the first: that way.
    pub(crate) fn turn_together(&mut self, bodies: &[usize; 2], way: f32, at: Spot, before: f32) {
        let (pose, (sin, cos)) = (pose_of(way), way.sin_cos());
        self.put_there(&[(bodies[0], at, pose), (bodies[1], (at.0 + before * cos, at.1 + before * sin), pose)], false);
        self.find_room_for_the_player();
    }

    /// Whether a part of that body is still to break, on the map or not.
    pub(crate) fn is_a_body_left(&self, body: usize) -> bool {
        let parts = self.boss.as_ref().into_iter().flat_map(|b| b.parts.iter()).filter(|p| p.body == body);
        parts.filter(|p| matches!(p.role, Role::Core | Role::Limb)).any(|p| !self.structures[p.number].is_destroyed())
    }

    /// The player is hit, and thrown that way.
    pub(crate) fn strike_the_player_down(&mut self, way: Spot, events: &mut Events) {
        self.hit_player(way, events);
    }

    /// Whether lightning just went through some ground that near a point.
    pub(crate) fn lightning_near(&self, (x, y): Spot, far: f32) -> bool {
        self.struck_ground().map(middle).any(|c| (c.0 - x).hypot(c.1 - y) < far)
    }

    /// Whether it went through one of its bodies: under some part of it that stands there.
    pub(crate) fn lightning_through(&self, body: usize) -> bool {
        let parts = self.numbers_of(body);
        let on = |bounds: Rect| {
            let of = |&i: &usize| !self.structures[i].is_aloft() && self.structures[i].covers_any(bounds);
            parts.iter().any(of)
        };
        self.struck_ground().any(on)
    }

    /// Wets the hollow ground of its room there, or dries it: how many blocks changed.
    pub(crate) fn wet_the_ground(&mut self, wet: bool, there: impl Fn(Spot) -> bool) -> usize {
        let Some(room) = self.lair_room() else { return 0 };
        self.turn_gutters(room, wet, there)
    }

    /// The same, told from the middle of the room, for a boss that faces down.
    pub(crate) fn wet_its_floor(&mut self, wet: bool, there: impl Fn(Spot) -> bool) -> usize {
        let (c, frame) = (self.middle_of_the_lair(), self.frame());
        self.wet_the_ground(wet, |(x, y)| there(back_in((x - c.0, y - c.1), frame)))
    }

    /// Whether two points are over the same water: wet ground that goes from one to the other.
    pub(crate) fn are_in_one_water(&self, a: Spot, b: Spot) -> bool {
        !self.water_between(a, b).is_empty()
    }

    /// Lightning goes from one point to another through the water they are both in.
    pub(crate) fn discharge_through_the_water(&mut self, a: Spot, b: Spot) {
        let way = self.water_between(a, b);
        self.shows_struck(way);
    }

    /// A wind down a lane, from its start to its end, or out of a disc all round, at once.
    pub(crate) fn blow_there(&mut self, zone: Zone, strong: f32, lasts: u64) {
        let Some(room) = self.lair_room() else { return };
        let push = match zone {
            Zone::Lane { from, to, .. } => {
                let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
                (strong * (to.0 - from.0) / long, strong * (to.1 - from.1) / long)
            }
            Zone::Disc { .. } => (strong, 0.0),
            Zone::Ring { .. } => unreachable!("no wind blows over a ring"),
        };
        self.winds.push(Wind { zone, push, from: self.tick, until: self.tick + lasts, room });
    }

    /// The same, in so many ticks, for so many.
    pub(crate) fn blow_later(&mut self, zone: Zone, strong: f32, (after, lasts): (u64, u64)) {
        self.blow_there(zone, strong, lasts);
        if let Some(wind) = self.winds.last_mut() {
            (wind.from, wind.until) = (wind.from + after, wind.until + after);
        }
    }

    /// Where red dried the ground of its room, if that is so many ticks ago or less.
    pub(crate) fn steam_of_the_lair(&self, ago: u64) -> Option<Spot> {
        self.steam_in(self.lair_room()?, ago)
    }

    /// No wind blows in its room any more.
    pub(crate) fn calm_the_lair(&mut self) {
        if let Some(room) = self.lair_room() {
            self.calm_the_winds_of(room);
        }
    }

    /// Throws one from there, toward there.
    pub(crate) fn throw_there(&mut self, from: Spot, to: Spot, shot: Shot) {
        self.throw_from(from, (to.1 - from.1).atan2(to.0 - from.0), shot, 13.0);
    }

    /// Throws something out from round a point, that way: from so far from it on.
    pub(crate) fn throw_out(&mut self, (x, y): Spot, way: f32, from: f32, shot: Shot) {
        let on = |far: f32| (x + far * way.cos(), y + far * way.sin());
        self.throw_there(on(from), on(from + 60.0), shot);
    }

    /// The hollow ground of its room, block by block, and whether it is wet.
    pub(crate) fn hollow_ground(&self) -> impl Iterator<Item = (Spot, bool)> + '_ {
        self.lair_room().into_iter().flat_map(|room| self.gutters_in(room))
    }

    /// The rods of its room, as they are now.
    pub(crate) fn rods_of_the_lair(&self) -> Vec<RodOfALair> {
        let Some(room) = self.lair_room() else { return Vec::new() };
        let here = |i: usize| rects_overlap(self.structures[i].bounds(), room);
        let all = self.rods().filter(|r| here(r.0)).map(|(i, near, struck)| RodOfALair {
            at: self.structures[i].center(),
            falls: near.is_some(),
            since: near.map_or(0, |near| (near * BOLT_WARNS as f32).round() as u64),
            struck: struck.is_some_and(|ago| ago <= 1),
        });
        all.collect()
    }

    /// What one sees of the boss besides its bodies, if it is one of the Storm.
    pub fn storm_sight(&self) -> Option<StormSight> {
        if let Some(at) = self.glows_at() {
            return Some(StormSight::Glow { at });
        }
        let boss = self.boss.as_ref()?;
        let room = self.lair_room()?;
        Some(match boss.besides(self.tick)? {
            Besides::Roots(roots) => {
                let (side, share) = roots?;
                let at = self.in_its_frame((57.0 * side, 6.0));
                StormSight::Roots { at, way: if side > 0.0 { 0.0 } else { PI }, share }
            }
            Besides::Line { messages, lit, key_down } => {
                let way = self.frame();
                let (x, y) = self.points(0).0;
                let on = |p: Spot| self.in_its_frame(p);
                StormSight::Line {
                    key: (x - 15.0 * way.cos(), y - 15.0 * way.sin()),
                    way,
                    is_down: key_down,
                    lit: lit.map(|x| (on((x, -54.0)), on((x, 72.0)))),
                    posts: [-54.0, 6.0, 54.0].map(|x| on((x, 78.0))),
                    messages: messages.into_iter().flatten().map(|(p, back)| (on(p), back)).collect(),
                }
            }
            Besides::Arc(arc) => {
                let (a, b, near) = arc?;
                StormSight::Arc { from: self.points(a).0, to: self.points(b).0, near }
            }
            Besides::Road(road) => {
                let (from, to, near, herd) = road?;
                StormSight::Road { from: self.in_its_frame(from), to: self.in_its_frame(to), near, herd, room }
            }
            Besides::Chain { end, is_up } => {
                let ((x, y), angle) = self.points(0);
                let ring = (x - 50.0 * angle.cos(), y - 50.0 * angle.sin());
                let end = if end == (0.0, 0.0) { (x - 106.0 * angle.cos(), y - 106.0 * angle.sin()) } else { end };
                let links = (0..=6).map(|k| k as f32 / 6.0);
                let links = links.map(|s| (ring.0 + s * (end.0 - ring.0), ring.1 + s * (end.1 - ring.1)));
                StormSight::Chain { links: links.collect(), is_up }
            }
            Besides::Beam(share, bird) => {
                let y = self.as_in_its_frame(self.points(0).0).1 + 14.0;
                let doors = [(-60.0, y), (60.0, y)];
                let slid =
                    |share: f32, k: usize| (share > 0.02).then(|| self.in_its_frame((doors[k].0, y + 26.0 * share)));
                let bird = bird.map(|(side, off)| {
                    let (x, y) = ((room.2 - room.0) as f32 / 2.0 - off, (room.3 - room.1) as f32 / 2.0);
                    (self.in_its_frame((side * x, -y)), self.in_its_frame((side * x, y)))
                });
                StormSight::Beam {
                    doors: doors.map(|d| self.in_its_frame(d)),
                    out: [slid(share, 0), slid(-share, 1)],
                    bird,
                }
            }
            Besides::Tide(near) => {
                let y = self.as_in_its_frame(self.points(0).0).1 + 24.0;
                let sills = [-80.0, 0.0, 80.0].map(|x| self.in_its_frame((x, y)));
                StormSight::Tide { sills, way: self.frame(), near }
            }
            Besides::Eye(eye) => {
                let (at, clear, out) = eye?;
                StormSight::Eye { at, clear, out, room }
            }
            _ => return None,
        })
    }

    /// All of it as it was at first.
    pub(super) fn let_the_storm_be(&mut self) {
        if let Some(room) = self.lair_room() {
            self.gutters_as_at_first(room);
        }
    }
}
