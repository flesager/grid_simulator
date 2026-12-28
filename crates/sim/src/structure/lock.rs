// SPDX-License-Identifier: GPL-3.0-or-later
//! Triggers and doors. A trigger hit long enough by waves of its color goes
//! on, for good. Once all the triggers of a lock are on, its doors open.
//! The arena, which knows them all, opens them (see `Arena::step`). A gauge is a trigger
//! that leaks: it goes off again as it empties, and its doors shut (`arena/gauges.rs`).

use super::{Kind, Rect, Structure, placed};
use crate::footprint::Footprint;
use crate::tuning::YELLOW;
use crate::tuning::{GAUGE_MARK, GAUGE_SHUTS, HALF_FORGETS, HALF_FORGETS_VIOLET, SHOT_LEVELS, VIOLET};
use crate::weapon::{LONGEST_WAVELENGTH, MIN_SHOT_WAVELENGTH};

/// What a trigger answers to and opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trigger {
    /// The wavelength that sets it off, in cells: its color on screen.
    pub color: f32,
    /// The number of the lock it belongs to: that of its doors.
    pub lock: usize,
    /// Whether it empties by itself, and goes off with that: a gauge.
    pub leaks: bool,
    /// Whether plain shots do not set it off from any distance: it wants several times as much at
    /// once, that ice has to gather. Right before it they would: a ditch keeps one away.
    pub thick: bool,
    /// Whether it only minds its color where there is much more of it than of all others: of a
    /// lock in rings, or yellow.
    pub pure: bool,
    /// Whether it goes off again a moment after the last wave that reached it: half a mask.
    pub half: bool,
    /// Whether half a mask no longer does: all those of its door were on at once.
    pub kept: bool,
}

impl Trigger {
    /// One that stays on, whatever comes with its color: but yellow, that has to be pure.
    fn plain(color: f32, lock: usize) -> Self {
        Self { color, lock, leaks: false, thick: false, pure: color == YELLOW, half: false, kept: false }
    }

    /// How much half a mask keeps of what set it off as it goes off.
    fn forgets_at(&self) -> f32 {
        if self.color == VIOLET { HALF_FORGETS_VIOLET } else { HALF_FORGETS }
    }
}

impl Structure {
    /// A rectangular trigger of lock number `lock`, set off by waves of
    /// this color. It never breaks.
    pub fn trigger(rect: Rect, color: f32, lock: usize) -> Self {
        let (at, shape) = placed(rect);
        Self::trigger_shaped(at, shape, color, lock)
    }

    /// The same, of any shape, its box starting at `at`.
    pub fn trigger_shaped(at: (usize, usize), shape: Footprint, color: f32, lock: usize) -> Self {
        assert!((MIN_SHOT_WAVELENGTH..=LONGEST_WAVELENGTH).contains(&color), "no wave has the color {color}");
        Self::new(at, shape, Kind::Trigger(Trigger::plain(color, lock)))
    }

    /// A rectangular trigger that only goes on under red carried or gathered by ice.
    pub fn thick_trigger(rect: Rect, lock: usize) -> Self {
        let (color, s) = (SHOT_LEVELS[2], Self::trigger(rect, SHOT_LEVELS[2], lock));
        Self { kind: Kind::Trigger(Trigger { thick: true, ..Trigger::plain(color, lock) }), ..s }
    }

    /// Whether it is a trigger that only goes on under waves carried or gathered by ice.
    pub fn is_thick(&self) -> bool {
        self.as_trigger().is_some_and(|t| t.thick)
    }

    /// Whether it is a trigger that only remembers for a moment, or was one before it was on for good.
    pub fn is_half_a_mask(&self) -> bool {
        self.as_trigger().is_some_and(|t| t.half)
    }

    /// A rectangular trigger that leaks: it is only on while waves fill it faster than it
    /// empties, and a little after.
    pub fn gauge(rect: Rect, color: f32, lock: usize) -> Self {
        let s = Self::trigger(rect, color, lock);
        Self { kind: Kind::Trigger(Trigger { leaks: true, pure: false, ..Trigger::plain(color, lock) }), ..s }
    }

    /// A rectangular trigger that only remembers for a moment.
    pub fn half_mask(rect: Rect, color: f32, lock: usize) -> Self {
        let s = Self::trigger(rect, color, lock);
        Self { kind: Kind::Trigger(Trigger { half: true, pure: false, ..Trigger::plain(color, lock) }), ..s }
    }

    /// A trigger that only minds pure waves of its color: a ring of a lock in rings.
    pub fn ring(rect: Rect, color: f32, lock: usize) -> Self {
        let s = Self::trigger(rect, color, lock);
        Self { kind: Kind::Trigger(Trigger { pure: true, ..Trigger::plain(color, lock) }), ..s }
    }

    /// A rectangular door, closed until all the triggers of lock number
    /// `lock` are on. It reflects waves like a wall.
    pub fn door(rect: Rect, lock: usize) -> Self {
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Door { lock })
    }

    /// A rectangular door that waves of any color open: it has no trigger but itself.
    pub fn gong(rect: Rect) -> Self {
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Gong)
    }

    /// Whether it is a door that waves of any color open.
    pub fn is_gong(&self) -> bool {
        self.kind == Kind::Gong
    }

    /// Whether it is a door, of either kind.
    pub fn is_door(&self) -> bool {
        self.door_lock().is_some() || self.is_gong()
    }

    /// What sets it off and what it opens, if it is a trigger.
    pub fn as_trigger(&self) -> Option<Trigger> {
        match self.kind {
            Kind::Trigger(t) => Some(t),
            _ => None,
        }
    }

    /// The number of its lock, if it is a door.
    pub fn door_lock(&self) -> Option<usize> {
        match self.kind {
            Kind::Door { lock } => Some(lock),
            _ => None,
        }
    }

    /// Whether it is a trigger that leaks.
    pub fn is_gauge(&self) -> bool {
        self.as_trigger().is_some_and(|t| t.leaks)
    }

    /// Whether it is a trigger that was set off.
    pub fn is_on(&self) -> bool {
        self.on.is_some()
    }

    /// The tick it was set off at, if it was.
    pub fn on_since(&self) -> Option<u64> {
        self.on
    }

    /// For a trigger or a gong: goes on if it took in enough. True when it does now.
    pub(crate) fn switch_on(&mut self, tick: u64) -> bool {
        let full = if self.is_gauge() { GAUGE_MARK } else { 1.0 };
        let now = (self.as_trigger().is_some() || self.is_gong()) && self.on.is_none() && self.charge.level >= full;
        if now {
            self.on = Some(tick);
        }
        now
    }

    /// For a gauge: what it lost this tick is there again.
    pub(crate) fn does_not_leak(&mut self) {
        if self.is_gauge() && self.charge.level > 0.0 {
            self.charge.level = (self.charge.level + crate::tuning::GAUGE_FALLS).min(1.0);
        }
    }

    /// For a gauge: goes off if it is too low by now, its level kept.
    pub(crate) fn slip_off(&mut self) {
        if self.is_gauge() && self.charge.level < GAUGE_SHUTS {
            self.on = None;
        }
    }

    /// For half a mask: for how much of the time it remembers it still does, from 1 to 0.
    pub fn still_laughs(&self) -> f32 {
        self.as_trigger().map_or(0.0, |t| {
            let least = t.forgets_at();
            ((self.charge.level - least) / (1.0 - least)).clamp(0.0, 1.0)
        })
    }

    /// For half a mask that is on: it goes off once it has lost enough of what set it off.
    pub(crate) fn forgets(&mut self) {
        self.charge.level = self.charge.level.min(1.0);
        if self.is_on() && self.still_laughs() == 0.0 {
            self.switch_off();
        }
    }

    /// For a gauge, or half a mask: it leaks no more, it is on for good.
    pub(crate) fn seal(&mut self, tick: u64) {
        if let Kind::Trigger(t) = &mut self.kind {
            t.leaks = false;
            t.kept = true;
            self.on.get_or_insert(tick);
        }
    }

    /// For a trigger, a stone or a sparrow: whether it takes waves in, for now.
    pub(crate) fn listens(&mut self, listens: bool) {
        self.deaf = !listens;
    }

    /// Whether it is a trigger, a stone or a sparrow that takes nothing in for now.
    pub fn is_deaf(&self) -> bool {
        self.deaf
    }

    /// Goes out: it can be set off again.
    pub(crate) fn switch_off(&mut self) {
        self.on = None;
        self.charge.level = 0.0;
    }

    /// Opens a door: it is gone, like a structure that broke.
    pub(crate) fn open(&mut self) {
        debug_assert!(self.is_door(), "only a door opens");
        self.broken = true;
    }

    /// Whether it is a door that is open.
    pub fn is_open(&self) -> bool {
        self.is_door() && self.broken
    }

    /// Shuts a door that was open.
    pub(crate) fn shut(&mut self) {
        debug_assert!(self.is_door(), "only a door shuts");
        self.broken = false;
    }
}
