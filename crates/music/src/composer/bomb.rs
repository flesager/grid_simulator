// SPDX-License-Identifier: GPL-3.0-or-later
//! The bomb: electricity that gathers, then goes off. While it gathers, the
//! beat is sucked away, sparks crackle, more and more of them, and the notes
//! of the four colors pile up, from the lowest to the highest. A breath of
//! nothing. Then the largest drop of the game, at the very time it goes off,
//! and the whole beat for a couple of bars, whatever is around.

use super::{BAR, Now, SIXTEENTH, Score, shots};
use crate::moment::Color;
use crate::rng::Rng;
use crate::synth::{Drum, Instrument, Layer};
use crate::tuning::BOMB_BARS;

/// Slots it gathers for, at least: enough to hear something coming.
const SHORTEST: usize = 4;
/// Slots it goes on sparking for once it went off: about 0.6 s.
const SPARKS: usize = 11;

#[derive(Clone, Copy, Debug)]
struct Fuse {
    /// Slots gone by, out of how many, and how long each lasts, in seconds:
    /// the last one ends when it goes off.
    at: usize,
    of: usize,
    slot: f32,
}

pub(super) struct Bomb {
    fuse: Option<Fuse>,
    /// Slots since it went off.
    since: usize,
}

impl Bomb {
    pub(super) fn new() -> Self {
        Self { fuse: None, since: usize::MAX }
    }

    /// Dropped now: goes off in `seconds`, `slot` being what a slot lasts on
    /// the beat. False if one gathers already.
    pub(super) fn drop_now(&mut self, seconds: f32, slot: f32) -> bool {
        if self.fuse.is_some() {
            return false;
        }
        let seconds = if seconds > 0.0 { seconds.min(10.0) } else { 0.0 };
        let of = ((seconds / slot).round() as usize).max(SHORTEST);
        // A hair short of nothing, if it goes off at once.
        self.fuse = Some(Fuse { at: 0, of, slot: (seconds / of as f32).max(0.001) });
        true
    }

    /// The bomb goes off now, whatever was foreseen. True if the slots start
    /// again from now for it; false if the music did it already, or is about to.
    pub(super) fn burst_now(&mut self) -> bool {
        let late = self.fuse.is_some_and(|f| f.at + 1 < f.of);
        let missed = self.fuse.is_none() && !self.surges();
        if late || missed {
            self.fuse = Some(Fuse { at: 1, of: 1, slot: 0.001 });
        }
        late || missed
    }

    pub(super) fn forget(&mut self) {
        *self = Self::new();
    }

    /// Whether it gathers.
    pub(super) fn charges(&self) -> bool {
        self.fuse.is_some()
    }

    /// What a slot lasts while it gathers.
    pub(super) fn slot_seconds(&self) -> Option<f32> {
        self.fuse.map(|f| f.slot)
    }

    /// How much of the wait is gone, from 0 to 1.
    pub(super) fn gathered(&self) -> f32 {
        self.fuse.map_or(0.0, |f| f.at as f32 / f.of as f32)
    }

    /// The breath before it goes off: the last slot.
    pub(super) fn holds_its_breath(&self) -> bool {
        self.fuse.is_some_and(|f| f.at == f.of)
    }

    /// The whole beat plays, after it.
    pub(super) fn surges(&self) -> bool {
        self.since < BOMB_BARS * BAR
    }

    /// Whether it goes off at this slot.
    pub(super) fn goes_off(&mut self) -> bool {
        let goes_off = self.holds_its_breath();
        if goes_off {
            (self.fuse, self.since) = (None, 0);
        } else {
            self.since = self.since.saturating_add(1);
        }
        goes_off
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if let Some(fuse) = &mut self.fuse {
            Self::gather(*fuse, now, rng, score);
            fuse.at += 1;
        } else if self.since < SPARKS {
            self.go_off(now, rng, score);
        }
    }

    fn gather(fuse: Fuse, now: &Now, rng: &mut Rng, score: &mut Score) {
        let gone = fuse.at as f32 / fuse.of as f32;
        if fuse.at == 0 {
            let seconds = fuse.of as f32 * fuse.slot;
            score.strike(Layer::Touch, Drum::Impact, 5, 0.3, 0.0);
            score.strike(Layer::Touch, Drum::Crack, -5, 1.0, 0.0);
            score.rise(Layer::Signals, 1.0, seconds);
            score.slide(Layer::Signals, now.key.root + 12, now.key.root + 36, 0.8, seconds);
        }
        // The breath, before it goes off.
        if fuse.at + 1 == fuse.of {
            return;
        }
        // One color more each quarter of the way, each climbing at its pace.
        for (k, color) in Color::ALL.into_iter().rev().enumerate() {
            let quick = gone > 0.5 || fuse.at.is_multiple_of(SIXTEENTH);
            if gone < 0.24 * k as f32 || !quick {
                continue;
            }
            let step = [0, 2, 4, 7, 9][(fuse.at / SIXTEENTH + k) % 5];
            let pitch = shots::under_the_top(now.low(shots::FROM[color as usize], step));
            score.sing(Layer::Signals, Instrument::Shot(color), pitch, 0.6 + 0.4 * gone, 0.9 * fuse.slot);
            score.last().open = 1.5 * gone - 0.3;
            score.last().pan = [0.0, 0.6, -0.6, 0.8][k] * gone;
        }
        for _ in 0..2 {
            if rng.chance(0.25 + 0.65 * gone) {
                let pitch = (12.0 * rng.around() + 7.0 * gone) as i32;
                let velocity = 0.4 + 0.6 * gone * rng.unit();
                score.strike(Layer::Signals, Drum::Crack, pitch, velocity, 0.9 * rng.around());
            }
        }
    }

    fn go_off(&self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if self.since == 0 {
            score.let_go(Instrument::Siren);
            score.strike(Layer::Signals, Drum::Impact, 0, 1.0, 0.0);
            score.strike(Layer::Signals, Drum::Thud, -5, 1.0, 0.0);
            score.strike(Layer::Signals, Drum::Crash, 0, 1.0, -0.4);
            score.strike(Layer::Signals, Drum::Crash, -4, 1.0, 0.4);
            // Every color together, on the root.
            for color in Color::ALL {
                let pitch = now.low(shots::FROM[color as usize], 0);
                score.sing(Layer::Signals, Instrument::Blow, pitch, 0.8, 10.0 * now.sixteenth);
                score.last().open = 1.0;
            }
            return;
        }
        // It runs through all it touches: squeals that fall, sparks.
        let left = 1.0 - self.since as f32 / SPARKS as f32;
        let color = rng.pick(&Color::ALL);
        let pitch = now.low(shots::FROM[color as usize], rng.pick(&[0, 4, 7]));
        score.sing(Layer::Signals, Instrument::Zap, pitch, 0.35 + 0.5 * left, 0.5 * now.sixteenth);
        score.last().from = pitch + 24;
        score.last().pan = 0.9 * rng.around();
        score.strike(Layer::Signals, Drum::Crack, (9.0 * rng.around()) as i32, 0.7 * left, 0.9 * rng.around());
    }
}
