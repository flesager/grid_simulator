// SPDX-License-Identifier: GPL-3.0-or-later
//! The player: each shot plays a note of the chord, high for the short waves,
//! low for the long ones, on the next sixteenth (sooner for the first of a
//! burst). Held fire is an arpeggio; the longer it lasts, the softer and the
//! more broken it gets, so that it can be held for minutes.

use super::{BAR, BEAT, Now, SIXTEENTH, Score};
use crate::moment::Color;
use crate::rng::Rng;
use crate::synth::Instrument;
use crate::theme::even_rhythm;

/// The lowest note of each color, about, and the side it comes from: Echo's
/// two heads.
const AROUND: [i32; 4] = [76, 66, 50, 43];
const PANS: [f32; 4] = [-0.35, 0.0, 0.35, 0.0];
/// How long each color's note is held, in seconds.
const HELD: [f32; 4] = [0.25, 0.3, 0.45, 1.5];
/// The ways up and down the chord.
const WAYS: [[i32; 8]; 5] = [
    [0, 1, 2, 3, 2, 1, 2, 1],
    [0, 2, 1, 3, 2, 4, 3, 1],
    [0, 1, 3, 2, 0, 2, 3, 1],
    [0, 3, 2, 1, 0, 1, 2, 3],
    [0, 2, 3, 2, 1, 2, 0, 1],
];
/// How much each note tires, by color, and what is left of it a slot later.
const TIRES: [f32; 4] = [0.05, 0.05, 0.12, 0.0];
const RESTS: f32 = 0.99;

#[derive(Clone, Copy, Default)]
struct Cannon {
    /// Shots waiting for their note.
    waiting: bool,
    /// Slots since its last note.
    since: usize,
    /// How long it has been going on, from 0 to 1.
    tired: f32,
    played: usize,
}

pub(super) struct Shots {
    cannons: [Cannon; 4],
    way: [i32; 8],
    /// The sixteenths left once tired.
    broken: u16,
}

impl Shots {
    pub(super) fn new() -> Self {
        Self { cannons: [Cannon { since: BAR, ..Cannon::default() }; 4], way: WAYS[0], broken: u16::MAX }
    }

    pub(super) fn fire(&mut self, color: Color) {
        self.cannons[color as usize].waiting = true;
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        if now.slot == 0 {
            self.way = rng.pick(&WAYS);
            self.broken = even_rhythm(10 + rng.below(3), rng.below(4)) | 1;
        }
        for color in Color::ALL {
            let cannon = &mut self.cannons[color as usize];
            cannon.since = (cannon.since + 1).min(BAR);
            cannon.tired *= RESTS;
            // A shot that comes after a silence does not wait for the beat.
            let first = cannon.since > 3 * SIXTEENTH;
            if !cannon.waiting || cannon.since < SIXTEENTH || !(first || now.on(SIXTEENTH)) {
                continue;
            }
            cannon.waiting = false;
            cannon.since = 0;
            cannon.tired += TIRES[color as usize] * (1.0 - cannon.tired);
            let on_beat = now.on(BEAT);
            let quick = matches!(color, Color::Blue | Color::Green);
            if quick && cannon.tired > 0.45 && self.broken >> (now.slot / SIXTEENTH) & 1 == 0 {
                continue;
            }
            let k = if on_beat { 0 } else { self.way[cannon.played % 8] };
            cannon.played += 1;
            // The long waves stay on the ground: a root or a fifth.
            let k = if color == Color::Violet { 0 } else { k };
            let pitch = now.key.chord_pitch(now.chord, AROUND[color as usize], k);
            let velocity = if on_beat || first { 0.95 } else { 0.7 } * (1.0 - 0.4 * cannon.tired);
            let (pan, held) = (PANS[color as usize], HELD[color as usize]);
            let pan = pan + 0.15 * rng.around();
            score.play(Instrument::Shot(color), pitch, velocity + 0.06 * rng.around(), held, pan);
            // Under heavy fire, the beats are doubled an octave below.
            if on_beat && now.moment.fire > 0.55 && color != Color::Violet {
                score.play(Instrument::Shot(color), pitch - 12, 0.5 * velocity, held, -pan);
            }
        }
    }
}
