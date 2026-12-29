// SPDX-License-Identifier: GPL-3.0-or-later
//! The lantern of a room of the wood: the action key takes it off its hook, and puts it down where
//! one is. What nobody calls is there all the same in its light, for as long as it burns there.
//! Whoever leaves the room, or falls, leaves it on its hook.

use super::{Arena, Events};
use crate::structure::{Rect, far_from};
use crate::tuning::{WELL_RADIUS, WOOD_LIGHT};

/// A lantern of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandLamp {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its hook, in map cells.
    pub hook: (f32, f32),
}

/// One, in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Carried {
    lamp: HandLamp,
    /// Where it stands, unless it is in hand.
    at: (f32, f32),
    in_hand: bool,
    /// Whether somebody else holds it: nobody takes it then.
    is_held: bool,
    /// Whether a boss dropped it in its fight; whether one swallowed it, for now.
    was_dropped: bool,
    is_swallowed: bool,
}

/// One, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandLampLook {
    pub at: (f32, f32),
    pub hook: (f32, f32),
    pub in_hand: bool,
}

impl Carried {
    pub(super) fn new(lamp: HandLamp) -> Self {
        Self { lamp, at: lamp.hook, in_hand: false, is_held: false, was_dropped: false, is_swallowed: false }
    }
}

impl Arena {
    /// The lanterns one can take.
    pub fn hand_lamps(&self) -> impl Iterator<Item = HandLampLook> + '_ {
        self.hand_lamps.iter().filter(|l| !l.is_swallowed).map(|l| HandLampLook {
            at: self.place_of_lamp(l),
            hook: l.lamp.hook,
            in_hand: l.in_hand,
        })
    }

    /// One more, in the room of a boss.
    pub(super) fn hang_a_new_lamp(&mut self, room: Rect, hook: (f32, f32)) {
        self.hand_lamps.push(Carried::new(HandLamp { room, hook }));
    }

    /// The lantern of its room is in the hand of a boss, there.
    pub(crate) fn keep_a_lamp(&mut self, at: (f32, f32)) {
        if let Some(l) = self.lamp_of_the_lair() {
            (l.at, l.in_hand, l.is_held) = (at, false, true);
        }
    }

    /// It stands there by itself, unless the ship has it.
    pub(crate) fn set_a_lamp_down(&mut self, at: (f32, f32)) {
        if let Some(l) = self.lamp_of_the_lair().filter(|l| !l.in_hand) {
            (l.at, l.is_held) = (at, false);
        }
    }

    /// Where a lantern of its room stands on the ground, off its hook, if one does.
    pub(crate) fn lamp_on_the_ground(&self) -> Option<(f32, f32)> {
        self.lamps_of_the_lair().next().filter(|l| !l.in_hand && !l.is_held && l.at != l.lamp.hook).map(|l| l.at)
    }

    /// One more, on the ground there: as others it hangs, once the fight is over, where it fell.
    pub(crate) fn drop_a_lamp(&mut self, at: (f32, f32)) {
        if let Some(room) = self.lair_room() {
            self.hang_a_new_lamp(room, at);
            self.hand_lamps.last_mut().expect("just hung").was_dropped = true;
        }
    }

    /// The nearest that stands on the ground.
    pub(crate) fn nearest_lamp(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        let far = |l: &&Carried| (l.at.0 - x).hypot(l.at.1 - y);
        self.lamps_of_the_lair().filter(|l| !l.in_hand).min_by(|a, b| far(a).total_cmp(&far(b))).map(|l| l.at)
    }

    /// Swallows the one that stands so near there: whether there was one. It is only gone for a while.
    pub(crate) fn swallow_a_lamp(&mut self, (x, y): (f32, f32), far: f32) -> bool {
        let near = |l: &&mut Carried| !l.in_hand && !l.is_swallowed && (l.at.0 - x).hypot(l.at.1 - y) < far;
        let found = self.hand_lamps.iter_mut().find(near);
        found.map(|l| l.is_swallowed = true).is_some()
    }

    /// Those it swallowed are there again, where they were.
    pub(crate) fn cough_the_lamps_up(&mut self) {
        self.hand_lamps.iter_mut().for_each(|l| l.is_swallowed = false);
    }

    /// The lanterns of the room of the boss that are there.
    fn lamps_of_the_lair(&self) -> impl Iterator<Item = &Carried> + '_ {
        let lair = self.lair_room();
        self.hand_lamps.iter().filter(move |l| Some(l.lamp.room) == lair && !l.is_swallowed)
    }

    /// The first of them, for a boss that has one.
    fn lamp_of_the_lair(&mut self) -> Option<&mut Carried> {
        let lair = self.lair_room();
        self.hand_lamps.iter_mut().find(|l| Some(l.lamp.room) == lair)
    }

    /// Whether the ship has it.
    pub(crate) fn lamp_in_hand(&self) -> bool {
        self.lamps_of_the_lair().any(|l| l.in_hand)
    }

    /// Whether it is farther than that from a point, whoever has it.
    pub(crate) fn lamp_is_far_from(&self, (x, y): (f32, f32), far: f32) -> bool {
        self.lamps_of_the_lair().next().is_some_and(|l| {
            let at = self.place_of_lamp(l);
            (at.0 - x).hypot(at.1 - y) > far
        })
    }

    /// Whether the player could take a lantern now.
    pub fn lamp_in_reach(&self) -> bool {
        self.lamp_to_take().is_some()
    }

    fn place_of_lamp(&self, lamp: &Carried) -> (f32, f32) {
        if lamp.in_hand { (self.player.x, self.player.y) } else { lamp.at }
    }

    /// The nearest one could take.
    fn lamp_to_take(&self) -> Option<usize> {
        let far = |l: &Carried| (l.at.0 - self.player.x).hypot(l.at.1 - self.player.y);
        let is_free = |l: &Carried| !l.in_hand && !l.is_held && !l.is_swallowed && self.is_in(l.lamp.room);
        let there = self.hand_lamps.iter().enumerate().filter(|(_, l)| is_free(l) && far(l) < WELL_RADIUS);
        there.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(k, _)| k)
    }

    /// The action key: puts down the lantern in hand, or takes the one that is there. Whether it was
    /// for one.
    pub(super) fn act_on_a_lamp(&mut self, events: &mut Events) -> bool {
        if let Some(k) = self.hand_lamps.iter().position(|l| l.in_hand) {
            (self.hand_lamps[k].at, self.hand_lamps[k].in_hand) = ((self.player.x, self.player.y), false);
            events.let_go = true;
            return true;
        }
        let Some(k) = self.lamp_to_take() else { return false };
        self.hand_lamps[k].in_hand = true;
        events.taken = true;
        true
    }

    /// Whether some of these cells are in the light of a lantern.
    pub(super) fn is_by_a_lamp(&self, at: Rect) -> bool {
        let lit = |l: &Carried| !l.is_swallowed && self.is_in(l.lamp.room);
        self.hand_lamps.iter().any(|l| lit(l) && far_from(at, self.place_of_lamp(l)) < WOOD_LIGHT)
    }

    /// Those of a room one left hang on their hooks again.
    pub(super) fn run_hand_lamps(&mut self) {
        for k in 0..self.hand_lamps.len() {
            if !self.is_in(self.hand_lamps[k].lamp.room) {
                self.hang_a_lamp(k);
            }
        }
    }

    pub(crate) fn hang_the_lamps(&mut self) {
        // Those a boss gave back are its own again.
        self.hand_lamps.retain(|l| !l.was_dropped);
        (0..self.hand_lamps.len()).for_each(|k| self.hang_a_lamp(k));
    }

    fn hang_a_lamp(&mut self, k: usize) {
        let l = self.hand_lamps[k];
        self.hand_lamps[k] = Carried { was_dropped: l.was_dropped, ..Carried::new(l.lamp) };
    }
}
