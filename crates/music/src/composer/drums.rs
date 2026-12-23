// SPDX-License-Identifier: GPL-3.0-or-later
//! What the drums of a pattern play, whoever asks: the calm, the enemies, a
//! boss. And the fills that end phrases.

use super::{BAR, Now, SIXTEENTH, Score};
use crate::pattern::{Beat, hit};
use crate::rng::Rng;
use crate::style::FILLS;
use crate::synth::{Drum, Layer};

/// Which drums of a beat are played.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    All,
    /// With the muffled kick.
    Muffled,
    /// Hats and small drums only: another one has the kick and the snare.
    Tops,
}

/// Plays the sixteenth under way of a beat, `bar` bars into its phrase.
pub(super) fn play(
    beat: &Beat,
    part: Part,
    layer: Layer,
    (bar, loud): (usize, f32),
    now: &Now,
    rng: &mut Rng,
    score: &mut Score,
) {
    let Some(at) = now.at_sixteenth() else { return };
    let mut strike = |drum, pattern, pan: f32| {
        let velocity = hit(pattern, bar, at) * loud;
        if velocity > 0.0 {
            // No two hits alike, but for the kick: the floor does not move.
            let alive = if matches!(drum, Drum::Kick | Drum::Thump) { 0.0 } else { 0.09 };
            score.strike(layer, drum, 0, velocity * (1.0 + alive * rng.around()), pan);
        }
    };
    if part != Part::Tops {
        strike(if part == Part::Muffled { Drum::Thump } else { Drum::Kick }, beat.kick, 0.0);
        strike(Drum::Snare, beat.snare, 0.05);
        strike(Drum::Clap, beat.clap, -0.05);
        strike(Drum::Tom, beat.tom, 0.5 - at as f32 / 15.0);
    }
    strike(Drum::Hat, beat.hat, 0.2);
    strike(Drum::Open, beat.open, -0.15);
    strike(Drum::Ride, beat.ride, 0.4);
    strike(Drum::Shaker, beat.shaker, -0.4);
    strike(Drum::Rim, beat.rim, -0.45);
}

/// The fill that takes the beat's place now, if any: the last beat of every
/// four bars, the last two of every eight.
pub(super) fn fill(now: &Now, bar: usize) -> Option<&'static Beat> {
    let from = match bar % 8 {
        3 => BAR * 3 / 4,
        7 => BAR / 2,
        _ => return None,
    };
    (now.slot >= from).then(|| &FILLS[bar / 4 % FILLS.len()])
}

/// A roll of the snare, harder and quicker as it goes: `count` slots in.
pub(super) fn roll(count: usize, now: &Now, score: &mut Score) {
    let quick = count >= BAR / 4;
    if quick || now.on(SIXTEENTH) {
        let velocity = (0.3 + 0.022 * count as f32).min(0.9) * if now.on(SIXTEENTH) { 1.0 } else { 0.7 };
        score.strike(Layer::Signals, Drum::Snare, (count as i32 / 6).min(5), velocity, 0.0);
    }
}
