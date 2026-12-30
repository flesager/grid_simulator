// SPDX-License-Identifier: GPL-3.0-or-later
//! Strikes on the ground: a zone shows for a while, then whoever is in it is
//! hit. Walls only stop the looks of eyes.

use super::{Arena, Events, UNIT_RADIUS};
use crate::tuning::STRIKE_LINGERS;

/// How hard a strike that does not wound shoves, in cells per tick.
const SHOVES: f32 = 2.4;

/// The ground a strike takes, in map cells.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Zone {
    Disc {
        at: (f32, f32),
        radius: f32,
    },
    /// From one end to the other, that far on each side; its ends are square.
    Lane {
        from: (f32, f32),
        to: (f32, f32),
        half: f32,
    },
    /// Between two circles: who stands in the middle is safe.
    Ring {
        at: (f32, f32),
        inner: f32,
        outer: f32,
    },
}

impl Zone {
    /// Its middle.
    pub fn center(&self) -> (f32, f32) {
        match *self {
            Zone::Disc { at, .. } | Zone::Ring { at, .. } => at,
            Zone::Lane { from, to, .. } => ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0),
        }
    }

    /// How deep a point is in it, in cells: below 0, out of it, by that far or
    /// more.
    pub fn depth(&self, (x, y): (f32, f32)) -> f32 {
        match *self {
            Zone::Disc { at, radius } => radius - (x - at.0).hypot(y - at.1),
            Zone::Ring { at, inner, outer } => {
                let far = (x - at.0).hypot(y - at.1);
                (outer - far).min(far - inner)
            }
            Zone::Lane { from, to, half } => {
                let ((ux, uy), long) = way(from, to);
                let (dx, dy) = (x - from.0, y - from.1);
                let (along, across) = (dx * ux + dy * uy, dx * -uy + dy * ux);
                along.min(long - along).min(half - across.abs())
            }
        }
    }

    /// The shortest way out of it from a point.
    pub(crate) fn way_out(&self, (x, y): (f32, f32)) -> (f32, f32) {
        match *self {
            Zone::Disc { at, .. } => way(at, (x, y)).0,
            Zone::Ring { at, inner, outer } => {
                let ((ux, uy), far) = way(at, (x, y));
                if far - inner < outer - far { (-ux, -uy) } else { (ux, uy) }
            }
            Zone::Lane { from, to, .. } => {
                let ((ux, uy), _) = way(from, to);
                let across = (x - from.0) * -uy + (y - from.1) * ux;
                if across < 0.0 { (uy, -ux) } else { (-uy, ux) }
            }
        }
    }
}

/// The way from a point to another, one cell long, and how far it is; downward if
/// they are one cell apart or less.
fn way(from: (f32, f32), to: (f32, f32)) -> ((f32, f32), f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let far = dx.hypot(dy);
    if far > 1.0 { ((dx / far, dy / far), far) } else { ((0.0, 1.0), far) }
}

/// A zone about to be struck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strike {
    pub zone: Zone,
    /// The ticks it was called and lands at.
    called: u64,
    lands: u64,
    /// Whether walls stop it: the look of an eye.
    is_a_look: bool,
    /// Whether it only shoves.
    is_a_shove: bool,
}

impl Strike {
    /// Whether it only shoves.
    #[cfg(test)]
    pub(crate) fn is_a_shove(&self) -> bool {
        self.is_a_shove
    }

    /// How long the player has seen it coming, in ticks.
    #[cfg(test)]
    pub(crate) fn seen_for(&self, tick: u64) -> u64 {
        tick - self.called
    }

    /// Whether walls stop it (see `Arena::lit_by`).
    pub fn is_a_look(&self) -> bool {
        self.is_a_look
    }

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
    /// The zones struck, or about to be.
    pub fn strikes(&self) -> &[Strike] {
        &self.strikes
    }

    /// Calls a strike on this zone, in so many ticks.
    pub(crate) fn call_strike(&mut self, zone: Zone, after: u64) {
        let called = self.tick;
        self.strikes.push(Strike { zone, called, lands: called + after, is_a_look: false, is_a_shove: false });
    }

    /// The same, that throws whoever is there out of it and does not wound.
    pub(crate) fn call_a_shove(&mut self, zone: Zone, after: u64) {
        self.call_strike(zone, after);
        if let Some(shove) = self.strikes.last_mut() {
            shove.is_a_shove = true;
        }
    }

    /// The same, for the look of an eye: a wall shelters from it.
    pub(super) fn call_a_look(&mut self, zone: Zone, after: u64) {
        self.call_strike(zone, after);
        if let Some(look) = self.strikes.last_mut() {
            look.is_a_look = true;
        }
    }

    /// The last one called is on another zone now, unless it landed: what stops it moved.
    pub(crate) fn aim_the_last_strike(&mut self, zone: Zone) {
        let tick = self.tick;
        if let Some(last) = self.strikes.last_mut().filter(|s| tick < s.lands) {
            last.zone = zone;
        }
    }

    pub(super) fn run_strikes(&mut self, events: &mut Events) {
        let tick = self.tick;
        for k in 0..self.strikes.len() {
            let Strike { zone, lands, is_a_look, is_a_shove, .. } = self.strikes[k];
            let at = (self.player.x, self.player.y);
            let late = self.late_at().filter(|&l| tick == lands && zone.depth(l) > -UNIT_RADIUS);
            if late.is_some_and(|l| !(is_a_look && self.is_out_of_sight(zone, l))) {
                self.put_out_the_late_one();
            }
            if self.image_at().is_some_and(|i| tick == lands && zone.depth(i) > -UNIT_RADIUS) {
                self.put_out_the_image();
            }
            let struck = tick == lands && zone.depth(at) > -UNIT_RADIUS;
            if struck && !(is_a_look && self.is_out_of_sight(zone, at)) {
                let (ux, uy) = zone.way_out(at);
                if is_a_shove {
                    self.player.velocity = (SHOVES * ux, SHOVES * uy);
                } else {
                    self.hit_player((ux, uy), events);
                }
            }
        }
        self.strikes.retain(|s| tick < s.lands + STRIKE_LINGERS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_zone_takes_its_ground_and_throws_out_of_it() {
        let disc = Zone::Disc { at: (50.0, 50.0), radius: 20.0 };
        let lane = Zone::Lane { from: (10.0, 50.0), to: (90.0, 50.0), half: 8.0 };
        let ring = Zone::Ring { at: (50.0, 50.0), inner: 20.0, outer: 40.0 };
        for (zone, inside, outside) in [
            (disc, [(50.0, 50.0), (50.0, 69.0)], [(50.0, 71.0), (71.0, 50.0)]),
            (lane, [(11.0, 50.0), (60.0, 57.0)], [(9.0, 50.0), (60.0, 59.0)]),
            (ring, [(50.0, 71.0), (11.0, 50.0)], [(50.0, 50.0), (9.0, 50.0)]),
        ] {
            assert!(inside.iter().all(|&p| zone.depth(p) > 0.0), "{zone:?}");
            assert!(outside.iter().all(|&p| zone.depth(p) < 0.0), "{zone:?}");
            for (x, y) in inside {
                let (dx, dy) = zone.way_out((x, y));
                assert!((dx.hypot(dy) - 1.0).abs() < 1e-3);
                assert!(zone.depth((x + dx, y + dy)) < zone.depth((x, y)) + 1e-3, "{zone:?} at {x}, {y}");
            }
        }
    }
}
