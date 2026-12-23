// SPDX-License-Identifier: GPL-3.0-or-later
//! The player: a shot plays a note on the next sixteenth, high for the short
//! waves, low for the long ones. Held fire turns into a sequence, the style's,
//! in time whatever the cannon's own pace, harder where the bass plays; the
//! longer it lasts, the softer, so that it can be held for minutes.

use super::{BAR, BEAT, Now, SIXTEENTH, Score};
use crate::moment::Color;
use crate::pattern::Sequence;
use crate::rng::Rng;
use crate::style::SHOT_LINES;
use crate::synth::{Instrument, Layer};
use crate::tuning::{HELD_UNTIL, HELD_WITHIN};

/// The lowest chord root of each color, and the side it comes from: Echo's
/// two heads.
pub(super) const FROM: [i32; 4] = [72, 60, 43, 36];
pub(super) const PANS: [f32; 4] = [-0.3, 0.0, 0.3, 0.0];
/// Higher notes come down an octave.
const TOP: i32 = 94;
/// How much each note tires, by color, and what is left of it a slot later.
const TIRES: [f32; 4] = [0.02, 0.02, 0.03, 0.0];
const RESTS: f32 = 0.996;
/// No shot for longer than any fire can be held, in slots.
const LONG_AGO: usize = 16 * BAR;

/// That note, or the same some octaves lower.
pub(super) fn under_the_top(pitch: i32) -> i32 {
    if pitch > TOP { pitch - 12 * ((pitch - TOP + 11) / 12) } else { pitch }
}

#[derive(Clone, Copy)]
struct Cannon {
    /// A shot waits for its note.
    waiting: bool,
    /// Slots since the last shot, and between it and the one before.
    since: usize,
    gap: usize,
    /// How long it has been going on, from 0 to 1.
    tired: f32,
    sequence: Sequence,
}

impl Cannon {
    fn is_held(&self, slot: f32) -> bool {
        let (gap, since) = (self.gap as f32 * slot, self.since as f32 * slot);
        gap < HELD_WITHIN && since < HELD_UNTIL * gap.max(0.17)
    }
}

pub(super) struct Shots {
    cannons: [Cannon; 4],
}

impl Shots {
    pub(super) fn new() -> Self {
        let cannon = Cannon { waiting: false, since: LONG_AGO, gap: LONG_AGO, tired: 0.0, sequence: Sequence::NONE };
        Self { cannons: [cannon; 4] }
    }

    pub(super) fn fire(&mut self, color: Color) {
        let cannon = &mut self.cannons[color as usize];
        (cannon.waiting, cannon.gap, cannon.since) = (true, cannon.since, 0);
    }

    /// Whether that color's fire is held, `slot` seconds each slot.
    pub(super) fn is_held(&self, color: Color, slot: f32) -> bool {
        self.cannons[color as usize].is_held(slot)
    }

    pub(super) fn play(&mut self, now: &Now, bass_plays: bool, rng: &mut Rng, score: &mut Score) {
        let slot_seconds = now.sixteenth / SIXTEENTH as f32;
        for color in Color::ALL {
            let (n, line) = (color as usize, &SHOT_LINES[color as usize]);
            let cannon = &mut self.cannons[n];
            let held = cannon.is_held(slot_seconds);
            cannon.since = (cannon.since + 1).min(LONG_AGO);
            cannon.tired *= RESTS;
            let Some(at) = now.at_sixteenth() else { continue };
            if cannon.sequence.is_silent() || (at == 0 && now.bar.is_multiple_of(4)) {
                cannon.sequence = Sequence::draw(line, rng);
            }
            let first = std::mem::take(&mut cannon.waiting) && !held;
            if now.charging {
                // The bomb has its own notes for every color.
                continue;
            }
            let note = match cannon.sequence.at(now.bar, at) {
                Some(note) if held || first => note,
                // A single shot is always heard.
                None if first => crate::pattern::Step { step: 0, velocity: 1.0, length: line.length, from: None },
                _ => continue,
            };
            cannon.tired += TIRES[n] * (1.0 - cannon.tired);
            let velocity = if first { 1.0 } else { note.velocity * if bass_plays { 1.0 } else { 0.85 } };
            let velocity = velocity * (1.0 - 0.3 * cannon.tired) * (1.0 + 0.06 * rng.around());
            let pitch = |step| under_the_top(now.low(FROM[n], step));
            let length = note.length * now.sixteenth;
            score.sing(Layer::Shots, Instrument::Shot(color), pitch(note.step), velocity, length);
            score.last().from = pitch(note.from.unwrap_or(note.step));
            score.last().open = 0.4 * now.sweep + 0.5 * now.moment.fire;
            score.last().pan = PANS[n] + 0.15 * rng.around();
            // Under heavy fire, the beats are doubled an octave below.
            if now.on(BEAT) && now.moment.fire > 0.55 && color != Color::Violet {
                score.sing(Layer::Shots, Instrument::Shot(color), pitch(note.step) - 12, 0.6 * velocity, length);
            }
        }
    }
}
