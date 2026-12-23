// SPDX-License-Identifier: GPL-3.0-or-later
//! The melody of the calm: a motif, a silence, the motif changed, a silence
//! or an answer; and now and then a few notes of the chord, far away. More
//! rests than notes: one must be able to stay here for long.

use super::{BAR, Mood, Now, Score};
use crate::rng::Rng;
use crate::synth::Instrument;
use crate::theme::Motif;

/// Where the melody sits: around the E over middle C's octave.
const AROUND: i32 = 73;

pub(super) struct Melody {
    motifs: [Motif; 2],
    /// What the two bars under way play: a motif, and the octave under or not.
    line: Option<(Motif, i32)>,
    /// Steps the motif is moved by.
    shift: i32,
    /// The chance a note of the chord comes by itself on an eighth.
    drops: f32,
    /// Times the four lines went round.
    rounds: usize,
}

impl Melody {
    pub(super) fn new(rng: &mut Rng) -> Self {
        Self { motifs: [new_motif(rng), new_motif(rng)], line: None, shift: 0, drops: 0.1, rounds: 0 }
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if !matches!(now.mood, Mood::Calm | Mood::Relief) {
            self.line = None;
            return;
        }
        let slot = now.slot + BAR * (now.bar % 2);
        if slot == 0 {
            self.next_line(now.bar / 2 % 4, rng);
        }
        let Some(at) = now.at_sixteenth() else { return };
        let mut sang = false;
        if let Some((motif, octave)) = self.line {
            let base = now.key.chord_step(now.chord, AROUND + octave) + self.shift;
            let place = at + (BAR / 2) * (now.bar % 2);
            for note in motif.notes().iter().filter(|n| n.at == place) {
                let mut step = base + note.step;
                // On the beat, or held: a note of the chord.
                if note.at % 4 == 0 || note.length > 4 {
                    step = now.key.onto_chord(now.chord, step);
                }
                let velocity = 0.62 + 0.12 * rng.around() - if octave < 0 { 0.15 } else { 0.0 };
                let length = note.length as f32 * now.sixteenth;
                score.play(Instrument::Bell, now.key.pitch(step), velocity, length, 0.25 * rng.around());
                sang = true;
            }
        }
        if !sang && at % 2 == 0 && rng.chance(self.drops) {
            let pitch = now.key.chord_pitch(now.chord, 64, rng.below(5) as i32);
            score.play(Instrument::Bell, pitch, 0.22 + 0.1 * rng.unit(), 1.0, 0.8 * rng.around());
        }
    }

    /// Chooses what the next two bars play: the `line`th of four.
    fn next_line(&mut self, line: usize, rng: &mut Rng) {
        if line == 0 {
            self.rounds += 1;
            self.drops = 0.05 + 0.18 * rng.unit();
            // The motifs stay for a few rounds, long enough to be known.
            if self.rounds.is_multiple_of(4) {
                self.motifs[1] = self.motifs[0];
                self.motifs[0] = new_motif(rng);
            }
        }
        // Some rounds have no melody at all.
        let silent = self.rounds % 5 == 3;
        self.shift = rng.pick(&[0, 0, 1, -1, 2]);
        self.line = match line {
            _ if silent => None,
            0 => Some((self.motifs[0], 0)),
            1 if rng.chance(0.3) => Some((self.motifs[1], -12)),
            2 => Some((self.motifs[0].with_another_end(rng), 0)),
            3 if rng.chance(0.4) => Some((self.motifs[1].with_another_end(rng), 0)),
            _ => None,
        };
    }
}

fn new_motif(rng: &mut Rng) -> Motif {
    Motif::new(3 + rng.below(3), 2, rng)
}
