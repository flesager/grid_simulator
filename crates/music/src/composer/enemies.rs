// SPDX-License-Identifier: GPL-3.0-or-later
//! The beat: light in the calm; and with the enemies, step by step as they
//! press, the whole drum machine, a bass that runs, a riff, chords, a voice.
//! What plays at each step is the style's. A step more comes in on the next
//! beat, one at a time; steps go at the next bar.

use super::drums::{self, Part};
use super::{BAR, BEAT, Mood, Now, SIXTEENTH, Score};
use crate::pattern::{Line, SILENT, Sequence};
use crate::rng::Rng;
use crate::style::{BASS_FROM, CALM_BASS, CALM_BEAT, ENEMIES, RELIEF_BEAT, RIFF_FROM};
use crate::synth::{Drum, Instrument, Layer};
use crate::theme::Motif;
use crate::tuning::{ENEMY_STEP_BACK, ENEMY_STEPS};

/// Where the voice sings.
const LEAD_AROUND: i32 = 74;

pub(super) struct Enemies {
    /// How many of the steps are in, from 0 to all.
    step: usize,
    /// Bars since the first one was, or since the last left.
    bars: usize,
    bass: Sequence,
    riff: Sequence,
    stab: Sequence,
    /// Those the sequences were drawn for: the step, and whether a boss fights.
    drawn_for: Option<(usize, Mood)>,
    motif: Option<Motif>,
    sung: Option<Motif>,
    /// The bass plays a note on this sixteenth.
    bass_plays: bool,
}

impl Enemies {
    pub(super) fn new() -> Self {
        Self {
            step: 0,
            bars: 0,
            bass: Sequence::NONE,
            riff: Sequence::NONE,
            stab: Sequence::NONE,
            drawn_for: None,
            motif: None,
            sung: None,
            bass_plays: false,
        }
    }

    #[cfg(test)]
    pub(super) fn step(&self) -> usize {
        self.step
    }

    pub(super) fn bass_plays(&self) -> bool {
        self.bass_plays
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        self.bass_plays = false;
        if now.on(BEAT) {
            self.settle(now, score);
        }
        if self.drawn_for != Some((self.step, now.mood)) {
            self.draw(now, rng);
        } else if now.slot == 0 && self.bars > 0 {
            self.change(rng);
        }
        if !now.held {
            self.play_drums(now, rng, score);
            if now.mood != Mood::Boss && !now.fallen() {
                self.play_bass(now, score);
                self.play_lines(now, score);
            }
        }
        if now.slot + 1 == BAR {
            self.bars += 1;
        }
    }

    /// Goes up a step if they press more, back as far as it must at a bar.
    fn settle(&mut self, now: &Now, score: &mut Score) {
        let pressure = if now.playing() { now.moment.enemies } else { 0.0 };
        let before = self.step;
        if now.surge {
            // After a bomb, all of it, at once.
            if before < ENEMY_STEPS.len() {
                (self.step, self.bars) = (ENEMY_STEPS.len(), 0);
            }
            return;
        }
        // Easier to stay than to come in: nothing comes and goes at each beat.
        let wanted = ENEMY_STEPS
            .iter()
            .enumerate()
            .take_while(|&(k, &from)| pressure > if k < before { from * ENEMY_STEP_BACK } else { from })
            .count();
        if wanted > before {
            self.step += 1;
        } else if now.slot == 0 {
            self.step = wanted;
        }
        if (before == 0) != (self.step == 0) {
            self.bars = 0;
        }
        if before == 0 && self.step > 0 && !now.held {
            score.strike(Layer::Enemies, Drum::Crash, 0, 0.7, 0.2);
        }
    }

    fn lines(&self) -> [&'static Line; 3] {
        match self.step {
            0 => [&CALM_BASS, &SILENT, &SILENT],
            n => {
                let step = &ENEMIES[n - 1];
                [&step.bass, &step.riff, &step.stab]
            }
        }
    }

    fn draw(&mut self, now: &Now, rng: &mut Rng) {
        self.drawn_for = Some((self.step, now.mood));
        let [bass, riff, stab] = self.lines();
        self.bass = Sequence::draw(bass, rng);
        // What was heard goes on as it was, when it can.
        if self.riff.is_silent() || riff.gates == [""] || rng.chance(0.3) {
            self.riff = Sequence::draw(riff, rng);
        } else {
            self.riff = self.riff.with_gate_of(riff, rng);
        }
        self.stab = Sequence::draw(stab, rng);
    }

    /// Between two bars: a note or two change every other bar, and all of it
    /// every eight.
    fn change(&mut self, rng: &mut Rng) {
        let [bass, riff, stab] = self.lines();
        if self.bars.is_multiple_of(8) {
            self.bass = Sequence::draw(bass, rng);
            self.stab = Sequence::draw(stab, rng);
            if self.bars.is_multiple_of(16) {
                self.riff = Sequence::draw(riff, rng);
            }
        } else if self.bars.is_multiple_of(2) {
            self.riff.change(riff, rng);
        }
        if self.bars.is_multiple_of(2) {
            self.next_line(rng);
        }
    }

    /// What the voice sings over the next two bars: a motif, the same ending
    /// otherwise, a breath.
    fn next_line(&mut self, rng: &mut Rng) {
        let line = self.bars / 2 % 4;
        if line == 0 && (self.motif.is_none() || self.bars.is_multiple_of(16)) {
            self.motif = Some(Motif::new(5 + rng.below(4), 2, rng));
        }
        self.sung = match line {
            0 | 2 => self.motif,
            1 => self.motif.map(|m| m.with_another_end(rng)),
            _ => None,
        };
    }

    fn play_drums(&self, now: &Now, rng: &mut Rng, score: &mut Score) {
        let phrase = |loud| (self.bars, loud);
        let Some(step) = self.step.checked_sub(1).map(|n| &ENEMIES[n]) else {
            if now.mood != Mood::Boss && !now.fallen() {
                let beat = if now.mood == Mood::Relief { &RELIEF_BEAT } else { &CALM_BEAT };
                drums::play(beat, Part::Muffled, Layer::Pulse, (now.bar, 1.0), now, rng, score);
            }
            return;
        };
        let loud = 0.86 + 0.14 * now.pressure();
        if now.mood == Mood::Boss {
            // The boss has the floor: they only make it denser.
            if !now.half {
                drums::play(&step.beat, Part::Tops, Layer::Enemies, phrase(0.7 * loud), now, rng, score);
            }
            return;
        }
        // After a long fill, the bar opens with a crash.
        if self.bars > 0 && self.bars.is_multiple_of(8) && now.slot == 0 {
            score.strike(Layer::Enemies, Drum::Crash, 0, 0.8, -0.2);
        }
        let fill = if self.step >= 2 { drums::fill(now, self.bars) } else { None };
        drums::play(fill.unwrap_or(&step.beat), Part::All, Layer::Enemies, phrase(loud), now, rng, score);
        if fill.is_some() && self.step >= 4 {
            if now.slot == BAR / 2 {
                score.rise(Layer::Enemies, 0.6, 8.0 * now.sixteenth);
            }
            // The last beat rolls twice as fast.
            if now.slot >= BAR * 3 / 4 && !now.on(SIXTEENTH) {
                score.strike(Layer::Enemies, Drum::Snare, 0, 0.45, 0.05);
            }
        }
    }

    fn play_bass(&mut self, now: &Now, score: &mut Score) {
        let Some(at) = now.at_sixteenth() else { return };
        // Stunned, a boss leaves a single note a bar.
        let Some(note) = self.bass.at(self.bars, at).filter(|_| !now.half || at == 0) else { return };
        self.bass_plays = true;
        let from = BASS_FROM;
        let open = 0.35 * now.sweep + 0.9 * now.pressure();
        score.sing(Layer::Bass, Instrument::Bass, now.low(from, note.step), note.velocity, note.length * now.sixteenth);
        score.last().from = now.low(from, note.from.unwrap_or(note.step));
        score.last().open = open;
    }

    fn play_lines(&self, now: &Now, score: &mut Score) {
        let Some(at) = now.at_sixteenth() else { return };
        let Some(step) = self.step.checked_sub(1).map(|n| &ENEMIES[n]) else { return };
        // The more they are, the wider the filters open.
        let open = 0.5 * now.sweep + 1.6 * (now.pressure() - 0.4);
        // It makes room for the player's fire.
        let room = 0.95 - 0.35 * now.moment.fire;
        if let Some(note) = self.riff.at(self.bars, at).filter(|_| !now.given_up) {
            let from = RIFF_FROM;
            let length = note.length * now.sixteenth;
            score.sing(Layer::Enemies, Instrument::Riff, now.low(from, note.step), room * note.velocity, length);
            score.last().from = now.low(from, note.from.unwrap_or(note.step));
            score.last().open = open;
            score.last().pan = 0.15;
        }
        if let Some(note) = self.stab.at(self.bars, at).filter(|_| !now.given_up) {
            for (k, pitch) in now.voicing.into_iter().enumerate().take(3) {
                score.sing(Layer::Enemies, Instrument::Stab, pitch, 0.9 * note.velocity, 0.9 * now.sixteenth);
                score.last().open = 0.7 * open;
                score.last().pan = -0.3 + 0.1 * k as f32;
            }
        }
        if let Some(motif) = self.sung.filter(|_| step.lead) {
            let place = at + BAR / SIXTEENTH * (self.bars % 2);
            let base = now.key.chord_step(now.chord, LEAD_AROUND);
            for note in motif.notes().iter().filter(|n| n.at == place) {
                let mut step = base + note.step;
                if note.at % 4 == 0 || note.length > 4 {
                    step = now.key.onto_chord(now.chord, step);
                }
                let length = 0.9 * note.length.min(10) as f32 * now.sixteenth;
                score.sing(Layer::Enemies, Instrument::Lead, now.key.pitch(step), 0.85, length);
            }
        }
    }
}
