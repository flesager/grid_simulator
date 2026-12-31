// SPDX-License-Identifier: GPL-3.0-or-later
//! What the bosses of the country of the Silence need besides the kit: what the ship did lately in their room;
//! and what one sees of them besides their bodies.

use crate::arena::{Arena, Voice};
use crate::boss::kit::Besides;
use std::collections::VecDeque;

/// A point of the map, in cells.
type Spot = (f32, f32);

/// What the ship did in one tick, in the room of the boss.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Done {
    pub(crate) at: Spot,
    /// Unit vector it aimed at.
    pub(crate) aim: Spot,
    /// The keys that were down, and the cannons that fired.
    pub(crate) keys: [bool; 2],
    pub(crate) fired: [bool; 2],
}

/// How far back a boss may look, in ticks.
const KEPT: usize = 700;

/// What the ship did in the room of the boss, the oldest first.
pub(in crate::arena) type Past = VecDeque<Done>;

/// What one sees of a boss of that land besides its bodies, on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum SilenceSight {
    /// Where it is about to go, a dot now and then: what one did, the other way round.
    Track(Vec<Spot>),
    /// The Silence: the middle of its dark; the four hearts; from which quarters it drew back; how much of the time
    /// is left once the first is lit; the small thing in the middle, once nothing hides it, and how much it heard, from
    /// 0 to 1; how far it is between the two voices, as it parts them.
    Dark {
        middle: Spot,
        hearts: [HeartLook; 4],
        clear: [bool; 4],
        clock: Option<f32>,
        small: Option<f32>,
        /// To which hearts the halves are shown the way: to who did not find out for long.
        leads: [bool; 4],
        parts: Option<f32>,
    },
    /// The Ship of Theseus: where the two keels are and the way the front of each is; the planks; whether none is left.
    Ships { ships: [(Spot, f32); 2], planks: Vec<Plank>, are_bare: bool },
    /// What the Sphinx asks: where her slate is and the way her front is; the three answers, where they lie on the
    /// ground; how much of the time is left, from 1 to 0.
    Riddle { slate: Spot, front: f32, question: Question, answers: [(Spot, Answer); 3], left: f32 },
    /// The Candle: its flames; the way of the thin place of its rim, how soft that is, from 0 to 1, and whether the wax
    /// runs; hot wax on the ice; which way the wind leans the flame, 0 if there is none.
    Candle { flames: [Option<Flame>; 2], notch: Option<f32>, melts: f32, runs: bool, pools: Vec<Spot>, wind: f32 },
    /// The wrecks that turn round it; and those that go by one of their own color now, joined by a line.
    Debris { wrecks: Vec<Wreck>, ties: Vec<(Spot, Spot)> },
    /// The Mosquito, or she: where, the way its front is, what it does; whether it had its supper; the shadow of a leaf
    /// that goes about as it does.
    Mosquito { at: Spot, front: f32, look: GnatLook, is_she: bool, is_full: bool, leaf: Option<Spot> },
    /// The Chord: how much each of them still has to ring, from 1 to 0, none if it does not; a tongue, from where to
    /// where; which of them wait to be sung to.
    Frogs { sacs: [Option<f32>; 4], rests: [bool; 4], tongue: Option<(Spot, Spot)> },
    /// The Washing Machine: the middle of its floor, how far that turned; its three heaps, and how dry each is,
    /// from 0 to 1; how near it is to spin.
    Washing { at: Spot, turned: f32, heaps: [(Spot, f32); 3], spins: f32 },
    /// The Door: the way its front is; its lamps, none for one that is out of sight; the bar that comes down, from
    /// wall to wall, and how near it is, 1 once it is there.
    Door { front: f32, lamps: [Option<DoorLamp>; 4], bar: Option<(Spot, Spot, f32)> },
}

/// A plank, on a hull or in the air: where, the way its front is; how many times it was nailed on again, and how
/// near it is to come off, or to go to pieces, from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plank {
    pub at: Spot,
    pub way: f32,
    pub color: f32,
    pub times: usize,
    pub hurt: f32,
    pub flies: bool,
}

/// A heart of the Silence: how much it heard so far, from 0 to 1; whether it hears anybody now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeartLook {
    pub at: Spot,
    pub color: f32,
    pub is_lit: bool,
    pub hears: f32,
    pub gapes: bool,
}

/// What is on her slate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// A piece of that beast: whose is it?
    Piece(usize),
    /// Two pictures, before and after: what did that?
    Pair(usize),
    /// A small one, a big one, one of both: who comes there?
    Who,
}

/// What lies on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The crab, the moth or the eagle.
    Beast { which: usize, is_cut: bool },
    /// A wave: fine, middle or broad.
    Wave(usize),
    /// Hollow, with its heads the wrong way round, or as one is.
    Echo(usize),
}

/// A flame of the Candle: its wick, and the way it leans if somebody blows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    pub at: Spot,
    pub leans: Option<f32>,
    pub look: FlameLook,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlameLook {
    Burns,
    Tall,
    Low,
}

/// A wreck of the Debris Ring: where, the way its bow is, its color.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wreck {
    pub at: Spot,
    pub way: f32,
    pub color: f32,
    pub state: WreckState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WreckState {
    Whole,
    /// About to fly off.
    Shakes,
    /// Three scraps, that nothing breaks.
    Scraps,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GnatLook {
    Flies,
    Sits,
    /// On its back.
    Kicks,
}

/// A lamp of the Door.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorLamp {
    pub at: Spot,
    pub color: f32,
    pub state: LampState,
    /// The scrap of the Silence over it, if there is one: whom it lets by, and how much of its time is left.
    pub scrap: Option<Option<(Voice, f32)>>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LampState {
    /// Nobody asks for it yet.
    Boarded,
    /// Lit: how much of what it wants it got, from 0 to 1.
    Lit(f32),
    Set,
}

impl Arena {
    /// Writes down what the ship did this tick, as long as it is in the room of the boss.
    pub(in crate::arena) fn keep_the_past(&mut self, fired: [bool; 2]) {
        if !self.in_the_lair() || self.boss.is_none() {
            self.past.clear();
            return;
        }
        let ship = &self.player;
        self.past.push_back(Done { at: (ship.x, ship.y), aim: ship.aim, keys: self.keys, fired });
        if self.past.len() > KEPT {
            self.past.pop_front();
        }
    }

    /// Whether both keys that fire are down.
    pub(crate) fn are_both_held(&self) -> bool {
        self.keys == [true; 2]
    }

    /// What the ship did so many ticks ago, if it was there.
    pub(crate) fn done_ago(&self, ticks: usize) -> Option<&Done> {
        self.past.len().checked_sub(ticks + 1).and_then(|k| self.past.get(k))
    }

    /// For how long both keys stayed down from so many ticks ago on, if they went down just then.
    pub(crate) fn sang_with_both_from(&self, ago: usize) -> usize {
        let both = |ago: usize| self.done_ago(ago).is_some_and(|d| d.keys == [true; 2]);
        if both(ago + 1) { 0 } else { (0..=ago).rev().take_while(|&k| both(k)).count() }
    }

    /// What one sees of the boss besides its bodies, if it is one of that land.
    pub fn silence_sight(&self) -> Option<SilenceSight> {
        match self.boss.as_ref()?.besides(self.tick)? {
            Besides::Silence(sight) => sight,
            _ => None,
        }
    }
}
