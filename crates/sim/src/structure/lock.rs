// SPDX-License-Identifier: GPL-3.0-or-later
//! Triggers and doors. A trigger hit long enough by waves of its color goes
//! on, for good. Once all the triggers of a lock are on, its doors open.
//! The arena, which knows them all, opens them (see `Arena::step`).

use super::{Kind, Rect, Structure, placed};
use crate::weapon::{LONGEST_WAVELENGTH, MIN_SHOT_WAVELENGTH};

/// What a trigger answers to and opens.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trigger {
    /// The wavelength that sets it off, in cells: its color on screen.
    pub color: f32,
    /// The number of the lock it belongs to: that of its doors.
    pub lock: usize,
}

impl Structure {
    /// A rectangular trigger of lock number `lock`, set off by waves of
    /// this color. It never breaks.
    pub fn trigger(rect: Rect, color: f32, lock: usize) -> Self {
        assert!((MIN_SHOT_WAVELENGTH..=LONGEST_WAVELENGTH).contains(&color), "no wave has the color {color}");
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Trigger(Trigger { color, lock }))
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
        let now = (self.as_trigger().is_some() || self.is_gong()) && self.on.is_none() && self.charge.level >= 1.0;
        if now {
            self.on = Some(tick);
        }
        now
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
}
