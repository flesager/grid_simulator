// SPDX-License-Identifier: GPL-3.0-or-later
//! The enemies: a beat that comes in by steps as they press, first a drum far
//! away, in the end drums, rattles and a stubborn figure over a bass that
//! runs. The bass is theirs too; in the calm, it only holds the chords' roots.

use super::{Now, Score};
use crate::rng::Rng;
use crate::synth::{Drum, Instrument};
use crate::theme::even_rhythm;
use crate::tuning::{ENEMY_STEP_BACK, ENEMY_STEPS, ENEMY_STEPS_A_BAR};

/// The big drum's beat at each step, by sixteenth (the first is the lowest
/// bit).
const FRAME: [u16; 6] = [
    0,
    0b0000_0001_0000_0001,
    0b0000_0001_0100_0001,
    0b0100_0001_0100_0001,
    0b0100_1001_0100_1001,
    0b0100_1101_0100_1001,
];
/// Hits a bar of the figure, of the toms and of the bass, at each step.
const FIGURE_HITS: [usize; 6] = [0, 0, 3, 5, 7, 9];
const TOM_HITS: [usize; 6] = [0, 0, 0, 0, 3, 5];
const BASS_HITS: [usize; 6] = [0, 2, 3, 5, 7, 9];
/// The figure's notes, in steps of the chord: it hardly moves.
const FIGURES: [[i32; 4]; 4] = [[0, 0, 1, 0], [0, 1, 0, 2], [0, 0, 0, 1], [0, 2, 1, 0]];

pub(super) struct Enemies {
    /// How many of the layers play, from 0 to 5.
    step: usize,
    figure: u16,
    toms: u16,
    bass: u16,
    notes: [i32; 4],
    played: usize,
    bars: usize,
}

impl Enemies {
    pub(super) fn new() -> Self {
        Self { step: 0, figure: 0, toms: 0, bass: 0, notes: FIGURES[0], played: 0, bars: 0 }
    }

    /// Whether there is a beat at all.
    pub(super) fn are_heard(&self) -> bool {
        self.step > 0
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if now.slot == 0 {
            self.start_bar(now, rng);
        }
        let Some(at) = now.at_sixteenth() else { return };
        self.play_bass(at, now, score);
        if self.step == 0 || !now.playing() {
            return;
        }
        let pressure = now.moment.enemies;
        let hit = |bits: u16| bits >> at & 1 == 1;
        // The fourth bar of four ends on a roll, when it is lively enough.
        let roll = self.step >= 3 && self.bars % 4 == 3 && at >= 12;
        let mut strike = |drum, pitch, velocity: f32, pan| {
            let velocity = velocity * (0.75 + 0.25 * pressure) * (1.0 + 0.1 * rng.around());
            score.play(Instrument::Drum(drum), pitch, velocity, 0.1, pan);
        };
        if hit(FRAME[self.step]) {
            strike(Drum::Frame, 0, if at == 0 { 1.0 } else { 0.72 }, 0.0);
        }
        if self.step >= 2 && (at % 2 == 0 || self.step >= 4) {
            strike(Drum::Shaker, 0, [0.55, 0.25, 0.9, 0.3][at % 4], 0.35);
        }
        if self.step >= 3 && (at % 8 == 4 || (self.step == 5 && at % 8 == 7)) {
            strike(Drum::Rim, 0, if at % 8 == 4 { 0.8 } else { 0.35 }, -0.2);
        }
        if roll {
            strike(Drum::Tom, 12 - 3 * (at as i32 - 12), 0.5 + 0.1 * (at - 12) as f32, -0.45 + 0.3 * (at - 12) as f32);
        } else if hit(self.toms) {
            strike(Drum::Tom, [0, 3, 7][at % 3], 0.6, -0.4);
        }
        if hit(self.figure) {
            let k = self.notes[self.played % 4];
            self.played += 1;
            let pitch = now.key.chord_pitch(now.chord, 57, k);
            let velocity = (0.6 + 0.3 * pressure) * if at % 4 == 0 { 1.0 } else { 0.8 };
            score.play(Instrument::Figure, pitch, velocity, 0.12, 0.3);
        }
    }

    fn start_bar(&mut self, now: &Now, rng: &mut Rng) {
        let pressure = if now.playing() { now.moment.enemies } else { 0.0 };
        let before = self.step;
        // Easier to stay than to come in: no layer comes and goes at each bar.
        self.step = ENEMY_STEPS
            .iter()
            .enumerate()
            .take_while(|&(k, &from)| pressure > if k < before { from - ENEMY_STEP_BACK } else { from })
            .count()
            // Many at once come in over a few bars, not in one blow.
            .min(before + ENEMY_STEPS_A_BAR);
        // A boss has the bass walk, alone or not.
        let bass_step = self.step.max(if now.boss_awake() { 2 } else { 0 });
        self.bars += 1;
        if before != self.step || self.bars.is_multiple_of(4) || self.bass.count_ones() as usize != BASS_HITS[bass_step]
        {
            // The bass always falls on the first beat; the others turn around.
            self.bass = even_rhythm(BASS_HITS[bass_step], 0);
            self.figure = even_rhythm(FIGURE_HITS[self.step], rng.below(4));
            self.toms = even_rhythm(TOM_HITS[self.step], 1 + rng.below(5));
            self.notes = rng.pick(&FIGURES);
        }
    }

    fn play_bass(&self, at: usize, now: &Now, score: &mut Score) {
        // From A1 up: lower would not be heard on small speakers.
        let root = 33 + (now.key.pitch(now.chord) - 33).rem_euclid(12);
        if self.bass == 0 {
            // As long as the chord, two bars; its fifth now and then in between.
            if at == 0 && now.bar.is_multiple_of(2) {
                score.play(Instrument::Bass, root, 0.5, 28.0 * now.sixteenth, 0.0);
            } else if at == 8 && now.bar % 4 == 3 {
                score.play(Instrument::Bass, root + 7, 0.3, 7.0 * now.sixteenth, 0.0);
            }
        } else if self.bass >> at & 1 == 1 {
            let up = if self.step >= 3 && at % 4 == 3 { 12 } else { 0 };
            let velocity = (0.5 + 0.06 * self.step as f32) * if at == 0 { 1.0 } else { 0.8 };
            score.play(Instrument::Bass, root + up, velocity, 1.6 * now.sixteenth, 0.0);
        }
    }
}
