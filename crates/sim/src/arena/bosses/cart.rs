// SPDX-License-Identifier: GPL-3.0-or-later
//! The cart of the Ankou: it comes out of the mist by a wall, follows its ruts through where the
//! player is, stops at the other wall and is gone, until it creaks again elsewhere. Then the man
//! himself, on foot.

use super::{Moving, middle};
use crate::arena::medium::Glow;
use crate::arena::{Arena, Events, Zone};
use crate::boss::drawing::POSES;
use crate::path_gen::BLOCK;
use crate::structure::Rect;
use crate::tuning::{GLOW_REACH, SHOT_LEVELS};
use std::f32::consts::{FRAC_PI_2, TAU};

/// Its bodies: the cart, the one who leads, the one who loads; and the man on foot.
const CART: [usize; 3] = [0, 1, 2];
const MAN: usize = 3;
/// How far from the walls its middle comes out, stops, with the way free before its horses, and
/// how far from the others it stays: nobody is out of its way there.
const COMES_OUT: f32 = 30.0;
const STOPS_AT: f32 = 78.0;
const FROM_WALLS: f32 = 44.0;
/// What of it wounds, ahead of its middle and on each side; what is beside that only shoves.
const NOSE: f32 = 62.0;
const TAIL: f32 = 58.0;
const WOUNDS: f32 = 41.0;
const SHOVES: f32 = 58.0;
/// How far from its lantern one sees red, in cells.
const LIGHTS: f32 = 84.0;
/// How far from the man's middle his head and his boots are, and his sides.
const MAN_HIGH: f32 = 50.0;
const MAN_WIDE: f32 = 34.0;

/// How it chooses its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Way {
    /// By any wall, or by the two ends of the room only.
    pub(crate) anywhere: bool,
    /// Its ruts bend through where the player will be, or go straight.
    pub(crate) bends: bool,
}

impl Arena {
    /// The ruts of the cart, a point every cell, and how far along them it is, if they show.
    pub fn ruts(&self) -> Option<(&[(f32, f32)], f32)> {
        match self.moving.as_ref()? {
            Moving::Cart(ruts, at) => Some((ruts, *at)),
            _ => None,
        }
    }

    /// Lays its ruts: from the wall the farthest from the player, of those it may come by.
    pub(crate) fn lay_the_ruts(&mut self, way: Way, seed: u64) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (left, top, right, bottom) = (room.0 as f32, room.1 as f32, room.2 as f32, room.3 as f32);
        let p = self.player_soon_at(150);
        let across = right - left >= bottom - top;
        let both = [(across, 0u64), (!across, 1)];
        // The long way of the room, or now and then the other one.
        let (sideways, _) = both[usize::from(way.anywhere && seed.is_multiple_of(3))];
        let within = |v: f32, low: f32, high: f32| v.clamp(low + FROM_WALLS, high - FROM_WALLS);
        let (from, to, through) = if sideways {
            let y = within(p.1, top, bottom);
            // Bent, it comes and goes on the other side of the room from where it passes.
            let other = if way.bends { within(top + bottom - y, top, bottom) } else { y };
            ((left + COMES_OUT, other), (right - COMES_OUT, other), (within(p.0, left, right), y))
        } else {
            let x = within(p.0, left, right);
            let other = if way.bends { within(left + right - x, left, right) } else { x };
            ((other, top + COMES_OUT), (other, bottom - COMES_OUT), (x, within(p.1, top, bottom)))
        };
        let far = |q: (f32, f32)| (q.0 - p.0).hypot(q.1 - p.1);
        let (from, to) = if far(from) >= far(to) { (from, to) } else { (to, from) };
        // A curve through that point, half way.
        let pull = |a: f32, m: f32, b: f32| 2.0 * m - (a + b) / 2.0;
        let bend = (pull(from.0, through.0, to.0), pull(from.1, through.1, to.1));
        let at = |t: f32| {
            let on = |a: f32, m: f32, b: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * t * (1.0 - t) * m + t * t * b;
            // Never past where it comes out: pulled, it may go back toward the wall first.
            let within = |v: f32, low: f32, high: f32| v.clamp(low + COMES_OUT, high - COMES_OUT);
            (within(on(from.0, bend.0, to.0), left, right), within(on(from.1, bend.1, to.1), top, bottom))
        };
        // A point every cell, up to where it stops.
        let ends = far_from(to);
        let mut ruts = vec![from];
        for k in 1..=4000 {
            let (q, last) = (at(k as f32 / 4000.0), *ruts.last().expect("the first"));
            if ends(q) < STOPS_AT - COMES_OUT && k > 2000 {
                break;
            }
            if (q.0 - last.0).hypot(q.1 - last.1) >= 1.0 {
                ruts.push(q);
            }
        }
        self.moving = Some(Moving::Cart(ruts, 0.0));
    }

    /// How long its ruts are, in cells.
    pub(crate) fn ruts_are_long(&self) -> f32 {
        self.ruts().map_or(0.0, |r| r.0.len() as f32)
    }

    /// The cart is there, so far along its ruts, wherever that is: whoever is before it is hit,
    /// whoever is beside it is shoved.
    pub(crate) fn drive_the_cart(&mut self, along: f32, events: &mut Events) {
        let Some((ruts, _)) = self.ruts() else { return };
        let k = |v: f32| (v.max(0.0) as usize).min(ruts.len() - 1);
        let (at, (a, b)) = (ruts[k(along)], (ruts[k(along - 12.0)], ruts[k(along + 12.0)]));
        let way = (b.1 - a.1).atan2(b.0 - a.0);
        if let Some(Moving::Cart(_, there)) = self.moving.as_mut() {
            *there = along;
        }
        // It is drawn with its front down.
        let pose = ((way - FRAC_PI_2).rem_euclid(TAU) * POSES as f32 / TAU).round() as u32 % POSES;
        let (sin, cos) = way.sin_cos();
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        let (ahead, aside) = (dx * cos + dy * sin, dy * cos - dx * sin);
        if (-TAIL..NOSE).contains(&ahead) && aside.abs() < SHOVES {
            let out = if aside < 0.0 { -1.0 } else { 1.0 };
            let push = (-sin * out, cos * out);
            if aside.abs() < WOUNDS {
                self.hit_player(push, events);
            } else {
                self.player.velocity = (1.2 * push.0, 1.2 * push.1);
            }
        }
        let places = CART.map(|body| (body, at, pose));
        self.put_there(&places, false);
        // To the side of it first: ahead, they would be shut in between it and the wall.
        if !self.fits(self.player.x, self.player.y) {
            let out = if aside < 0.0 { -1.0 } else { 1.0 };
            let beside = [out, -out].into_iter().flat_map(|side| {
                [0.0f32, 20.0, -20.0, 40.0, -40.0].map(|more| {
                    let (along, off) = (ahead + more, side * (SHOVES + 6.0));
                    (at.0 + along * cos - off * sin, at.1 + along * sin + off * cos)
                })
            });
            let free = beside.into_iter().find(|&(x, y)| self.fits(x, y) && self.is_in_the_lair(x, y));
            if let Some((x, y)) = free {
                (self.player.x, self.player.y) = (x, y);
            }
        }
        self.find_room_for_the_player();
    }

    /// Bodies go there at once, over everything but on the ground: also those that were gone, if
    /// they come back.
    fn put_there(&mut self, places: &[(usize, (f32, f32), u32)], comes_back: bool) {
        let mut moved = Vec::new();
        for &(body, at, pose) in places {
            let there = |i: usize| {
                let s = &self.structures[i];
                !s.is_broken() || (comes_back && s.is_away())
            };
            moved.extend(self.drawn_parts_at(body, at, pose).into_iter().filter(|(i, _)| there(*i)));
            let now = &mut self.boss.as_mut().expect("a boss").bodies[body];
            let to = |v: f32, pivot: f32| (v - pivot).round() as i64;
            (now.corner, now.pose) = ((to(at.0, now.pivot.0), to(at.1, now.pivot.1)), pose);
        }
        let before: Vec<(usize, Rect)> = moved.iter().map(|(i, _)| (*i, self.structures[*i].bounds())).collect();
        for &(i, _) in &before {
            if !self.structures[i].is_broken() {
                self.clear_cells(i);
            }
        }
        for (i, s) in moved {
            self.structures[i].turn_into(s);
            self.structures[i].shows_up();
        }
        for (i, was) in before {
            self.fill_cells(i);
            self.fill_those_under(i, was);
        }
        // Walls that move pump the waves between them.
        places.iter().for_each(|&(body, ..)| self.calm_hollows_of(body));
    }

    /// The cart, with those who walk by it, is gone in the mist.
    pub(crate) fn send_the_cart_away(&mut self) {
        CART.into_iter().for_each(|body| self.send_away(body));
    }

    fn send_away(&mut self, body: usize) {
        for i in self.numbers_of(body) {
            self.give_cells_back(i);
            self.structures[i].goes_away();
        }
    }

    /// It comes out of the mist where its ruts begin.
    pub(crate) fn bring_the_cart(&mut self) {
        let Some((ruts, _)) = self.ruts() else { return };
        let at = ruts[0];
        let places = CART.map(|body| (body, at, 0));
        self.put_there(&places, true);
    }

    pub(crate) fn is_the_cart_gone(&self) -> bool {
        CART.into_iter().all(|body| self.body_box(body).is_none())
    }

    /// He steps down from it, there or as near as his room lets him.
    pub(crate) fn bring_the_man(&mut self) {
        let at = self.where_the_man_can_be(self.points(0).0);
        self.moving = None;
        self.put_there(&[(MAN, at, 0)], true);
        self.find_room_for_the_player();
    }

    pub(crate) fn is_the_man_there(&self) -> bool {
        self.body_box(MAN).is_some()
    }

    fn where_the_man_can_be(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        // Room before him for who comes to the light behind his ribs.
        let (low, high) = (room.1 as f32 + MAN_HIGH, room.3 as f32 - MAN_HIGH - 44.0);
        (x.clamp(room.0 as f32 + MAN_WIDE, room.2 as f32 - MAN_WIDE), y.clamp(low, high.max(low)))
    }

    /// He walks to the player, always facing who looks at him, this fast; not over them.
    pub(super) fn walk_the_man(&mut self, speed: f32, events: &mut Events) {
        let from = self.points(MAN).0;
        let to = self.where_the_man_can_be((self.player.x, self.player.y - 66.0));
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let far = dx.hypot(dy);
        // A cell at a time.
        let steps = |tick: u64| (tick as f32 * speed) as u64;
        if far > 2.0 && steps(self.tick) != steps(self.tick - 1) {
            let step = (dx / far, dy / far);
            let (px, py) = (self.player.x - from.0, self.player.y - from.1);
            let off = px.hypot(py).max(1.0);
            let out = |v: f32| (v * px / off, v * py / off);
            let at = (from.0 + step.0.round(), from.1 + step.1.round());
            self.place_bodies(&[(MAN, at, 0)], [step, out(2.0), out(4.0)]);
        }
        if self.is_touched(1.0) {
            self.trample_by(MAN, events);
        }
    }

    fn trample_by(&mut self, body: usize, events: &mut Events) {
        let (x, y) = self.body_middle(body);
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(1.0);
        self.hit_player((dx / far, dy / far), events);
    }

    /// His scythe goes all round him, its edge outward: whoever is close to him is safe.
    pub(crate) fn swing_the_scythe(&mut self, inner: f32, outer: f32, after: u64) {
        let at = if self.is_the_man_there() { self.body_middle(MAN) } else { self.points(0).0 };
        self.call_strike(Zone::Ring { at, inner, outer }, after);
    }

    /// The red light of his lantern goes where the cart, or the man, is: over everything.
    pub(in crate::arena) fn carry_the_light(&mut self) {
        let is_his = self.boss.as_ref().is_some_and(|b| b.kind.has_a_light() && b.is_awake());
        if !is_his {
            self.his_light = None;
            return;
        }
        let at = if self.is_the_cart_gone() { self.body_box(MAN).map(middle) } else { Some(self.points(0).0) };
        let Some(at) = at else {
            self.his_light = None;
            return;
        };
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        if self.his_light.is_none() {
            let (across, down) = ((room.2 - room.0).div_ceil(BLOCK), (room.3 - room.1).div_ceil(BLOCK));
            // No wall stops it, but it goes less far than those that float.
            let detours = vec![GLOW_REACH - LIGHTS; across * down].into();
            self.his_light = Some(Glow { at, color: SHOT_LEVELS[2], from: (room.0, room.1), across, detours });
        }
        self.his_light.as_mut().expect("just made").at = at;
    }

    /// The color most fired by who fell here last, among those of the cannons.
    pub fn who_fell_here(&self) -> Option<usize> {
        self.fell_here
    }

    /// The player fell before the boss: it is known what they fired most.
    pub(crate) fn remember_who_fell(&mut self) {
        if self.in_the_lair() {
            self.fell_here = (0..2).max_by_key(|&k| self.fired_here[k]).map(|k| 2 * k);
        }
        self.fired_here = [0; 2];
    }
}

fn far_from(p: (f32, f32)) -> impl Fn((f32, f32)) -> f32 {
    move |q| (q.0 - p.0).hypot(q.1 - p.1)
}
