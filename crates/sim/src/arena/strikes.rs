// SPDX-License-Identifier: GPL-3.0-or-later
//! Strikes on the ground: a place shows for a while, then whoever is there is
//! hit. Walls do not stop them.

use super::{Arena, Events, UNIT_RADIUS};
use crate::tuning::{STRIKE_LINGERS, STRIKE_RADIUS};

/// A place about to be struck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    /// Its middle, in map cells.
    pub at: (f32, f32),
    /// The ticks it was called and lands at.
    called: u64,
    lands: u64,
}

impl Strike {
    /// How near it is to landing at `tick`, from 0 to 1; above 1, it has, and
    /// fades until 2.
    pub fn progress(&self, tick: u64) -> f32 {
        if tick < self.lands {
            (tick - self.called) as f32 / (self.lands - self.called) as f32
        } else {
            1.0 + (tick - self.lands) as f32 / STRIKE_LINGERS as f32
        }
    }
}

impl Arena {
    /// The places struck, or about to be.
    pub fn strikes(&self) -> &[Strike] {
        &self.strikes
    }

    /// Calls a strike there, in so many ticks.
    pub(super) fn call_strike(&mut self, at: (f32, f32), after: u64) {
        let called = self.tick;
        self.strikes.push(Strike { at, called, lands: called + after });
    }

    pub(super) fn run_strikes(&mut self, events: &mut Events) {
        let tick = self.tick;
        for k in 0..self.strikes.len() {
            let Strike { at: (x, y), lands, .. } = self.strikes[k];
            let (dx, dy) = (self.player.x - x, self.player.y - y);
            let far = dx.hypot(dy);
            if tick == lands && far < STRIKE_RADIUS + UNIT_RADIUS {
                let way = if far > 1.0 { (dx / far, dy / far) } else { (0.0, 1.0) };
                self.hit_player(way, events);
            }
        }
        self.strikes.retain(|s| tick < s.lands + STRIKE_LINGERS);
    }
}
