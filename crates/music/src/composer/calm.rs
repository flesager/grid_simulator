// SPDX-License-Identifier: GPL-3.0-or-later
//! The tune of the calm: a sequence that goes on and on, a note or two
//! changing now and then, its filter opening and closing; and a motif over
//! it, a silence, the motif changed, a silence or an answer. One must be able
//! to stay here for long.

use super::{BAR, Mood, Now, SIXTEENTH, Score};
use crate::pattern::Sequence;
use crate::rng::Rng;
use crate::style::CALM_ARP;
use crate::synth::{Instrument, Layer};
use crate::theme::Motif;

/// Where the melody sits; the lowest chord root of the sequence.
const AROUND: i32 = 73;
const ARP_FROM: i32 = 57;

pub(super) struct Melody {
    sequence: Sequence,
    motifs: [Motif; 2],
    /// What the two bars under way play: a motif, and the octave under or not.
    line: Option<(Motif, i32)>,
    /// Steps the motif is moved by.
    shift: i32,
    /// Times the four lines went round.
    rounds: usize,
}

impl Melody {
    pub(super) fn new(rng: &mut Rng) -> Self {
        Self { sequence: Sequence::NONE, motifs: [new_motif(rng), new_motif(rng)], line: None, shift: 0, rounds: 0 }
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if !matches!(now.mood, Mood::Calm | Mood::Relief) || now.held {
            self.line = None;
            return;
        }
        let slot = now.slot + BAR * (now.bar % 2);
        if slot == 0 {
            if self.sequence.is_silent() || now.bar.is_multiple_of(8) {
                self.sequence = Sequence::draw(&CALM_ARP, rng);
            } else {
                self.sequence.change(&CALM_ARP, rng);
            }
            self.next_line(now.bar / 2 % 4, rng);
        }
        let Some(at) = now.at_sixteenth() else { return };
        if let Some(note) = self.sequence.at(now.bar, at) {
            let velocity = 0.75 * note.velocity * (1.0 + 0.1 * rng.around());
            score.sing(
                Layer::Melody,
                Instrument::Arp,
                now.low(ARP_FROM, note.step),
                velocity,
                note.length * now.sixteenth,
            );
            score.last().open = 0.9 * now.sweep + if now.mood == Mood::Relief { 0.6 } else { 0.0 };
            score.last().pan = if at % 4 < 2 { -0.3 } else { 0.3 };
        }
        let Some((motif, octave)) = self.line else { return };
        let base = now.key.chord_step(now.chord, AROUND + octave) + self.shift;
        let place = at + (BAR / SIXTEENTH) * (now.bar % 2);
        for note in motif.notes().iter().filter(|n| n.at == place) {
            let mut step = base + note.step;
            // On the beat, or held: a note of the chord.
            if note.at % 4 == 0 || note.length > 4 {
                step = now.key.onto_chord(now.chord, step);
            }
            let velocity = 0.66 + 0.1 * rng.around() - if octave < 0 { 0.1 } else { 0.0 };
            let length = 0.9 * note.length.min(8) as f32 * now.sixteenth;
            score.sing(Layer::Melody, Instrument::Bell, now.key.pitch(step), velocity, length);
            score.last().pan = 0.2 * rng.around();
        }
    }

    /// Chooses what the next two bars play: the `line`th of four.
    fn next_line(&mut self, line: usize, rng: &mut Rng) {
        if line == 0 {
            self.rounds += 1;
            // The motifs stay for a few rounds, long enough to be known.
            if self.rounds.is_multiple_of(4) {
                self.motifs[1] = self.motifs[0];
                self.motifs[0] = new_motif(rng);
            }
        }
        // Some rounds leave the sequence alone.
        let silent = self.rounds % 3 == 2;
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
