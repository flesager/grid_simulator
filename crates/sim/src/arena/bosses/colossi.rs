// SPDX-License-Identifier: GPL-3.0-or-later
//! Two who sit at both ends of a room and sing at each other, over two beds of dyed sand: where
//! they are, what they sing, and the glass it goes through.

use super::stinger::turned;
use crate::Burst;
use crate::arena::sand::{Dust, SandState};
use crate::arena::{Arena, Events, Zone};
use crate::structure::outward;
use crate::tuning::{BURST_AMPLITUDE, BURST_CYCLES, SHOT_LEVELS};
use crate::weapon::{beam_aperture, shot_strength};

/// A point, in cells, from the middle of the room, the way in downward.
type Spot = (f32, f32);

/// How far from the middle across each sings from, and the middle of the two lanes of a song, up
/// and down from the middle; half of how wide one is.
const MOUTH: f32 = 64.0;
pub(crate) const LANES: [f32; 2] = [-51.0, 51.0];
const HALF: f32 = 19.0;
/// How strong a note is, against a cannon's shot, and how often one comes, in ticks.
const LOUD: f32 = 0.7;
const NOTE: u64 = 84;

/// From the map to the frame of a boss that looks that way.
pub(super) fn back_in((x, y): Spot, frame: f32) -> Spot {
    let (sin, cos) = (frame - std::f32::consts::FRAC_PI_2).sin_cos();
    (x * cos + y * sin, y * cos - x * sin)
}

impl Arena {
    /// The way the boss looks as it was put, in radians.
    pub(super) fn frame(&self) -> f32 {
        let (x, y) = self.boss.as_ref().map_or((0.0, 1.0), |b| outward(b.facing()));
        y.atan2(x)
    }

    pub(crate) fn in_the_frame(&self, spot: Spot) -> Spot {
        let (c, d) = (self.middle_of_the_lair(), turned(spot, self.frame()));
        (c.0 + d.0, c.1 + d.1)
    }

    /// The lanes a song will fill, from one end to the other, in so many ticks: 0 sings from the
    /// left, 1 from the right.
    pub(crate) fn call_a_song(&mut self, singer: usize, after: u64) {
        let side = if singer == 0 { -1.0 } else { 1.0 };
        for y in LANES {
            let (from, to) = (self.in_the_frame((side * MOUTH, y)), self.in_the_frame((-side * MOUTH, y)));
            self.call_strike(Zone::Lane { from, to, half: HALF }, after);
        }
    }

    /// A tick of it: two voices at once, blue and red, from the mouth of who sings, down both lanes.
    pub(crate) fn sing_across(&mut self, singer: usize, since: u64) {
        if !since.is_multiple_of(NOTE) {
            return;
        }
        let side = if singer == 0 { -1.0 } else { 1.0 };
        for y in LANES {
            let (at, to) = (self.in_the_frame((side * MOUTH, y)), self.in_the_frame((0.0, y)));
            let aim = (to.0 - at.0, to.1 - at.1);
            for color in [SHOT_LEVELS[0], SHOT_LEVELS[2]] {
                let amplitude = LOUD * BURST_AMPLITUDE * shot_strength(color);
                let (x, y) = (at.0.max(0.0) as usize, at.1.max(0.0) as usize);
                self.medium.emit(Burst {
                    amplitude,
                    cycles: BURST_CYCLES,
                    ..Burst::beam(x, y, color, aim, beam_aperture(color))
                });
            }
        }
    }

    /// Ground before a body, from so far of its point to so far.
    pub(crate) fn before_a_body(&self, body: usize, near: f32, far: f32) -> (Spot, Spot) {
        let c = self.middle_of_the_lair();
        let at = self.points(body).0;
        let long = (c.0 - at.0).hypot(c.1 - at.1).max(1.0);
        let on = |by: f32| (at.0 + by * (c.0 - at.0) / long, at.1 + by * (c.1 - at.1) / long);
        (on(near), on(far))
    }

    /// All of that dust is glass, still hot.
    #[cfg(test)]
    pub(crate) fn melt_the_dust(&mut self, dust: Dust) {
        let all: Vec<Spot> =
            self.sand().filter(|s| s.dust == dust).map(|s| crate::structure::middle(s.bounds)).collect();
        self.turn_the_sand(SandState::Glass, |p| all.contains(&p));
    }

    /// How many blocks of glass of that dust there are in its room.
    pub(crate) fn glass_of(&self, dust: Dust) -> usize {
        let Some(room) = self.lair.as_ref().map(|l| l.room) else { return 0 };
        self.sand_in(room).filter(|s| s.dust == dust && s.state == SandState::Glass).count()
    }

    /// A part of it loses that share of its strength, whatever covers it: gone if there is no more.
    pub(crate) fn wear_down(&mut self, name: &'static str, share: f32, events: &mut Events) {
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        for i in parts {
            if self.structures[i].is_broken() {
                continue;
            }
            self.structures[i].wound(share);
            if self.structures[i].damage() >= 1.0 {
                self.structures[i].fall();
                self.break_structure(i, events);
            }
        }
    }
}
