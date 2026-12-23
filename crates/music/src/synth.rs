// SPDX-License-Identifier: GPL-3.0-or-later
//! The instruments: notes in, sound out, one bus of sound per layer of the
//! music. Everything is computed by blocks of `BLOCK` frames; envelopes are
//! straight lines within a block, so nothing ever jumps. Nothing is allocated
//! once built. How each instrument sounds is in `sounds.rs`.

mod drum;
mod tone;

use std::f32::consts::TAU;

use drum::Hit;
pub(crate) use drum::{Drum, MUTE, Skin};
use tone::{Cycles, Voice};
pub(crate) use tone::{PLUCK, Patch, Wave};

use crate::moment::Color;
use crate::rng::Rng;
use crate::sounds;

/// Frames computed at once: under a millisecond.
pub(crate) const BLOCK: usize = 32;

/// The layers of the music, each with its own loudness, echo and purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Sustained chords, always there.
    Pad,
    /// The sequence and the melody of the calm.
    Melody,
    /// The bass line, quicker as the enemies press.
    Bass,
    /// The light beat of the calm.
    Pulse,
    /// The beat of the enemies, their riff and their lead.
    Enemies,
    /// The player's shots.
    Shots,
    /// Drone, riff, theme and drums of the boss.
    Boss,
    /// A boss wakes, is about to strike, strikes: always at their level,
    /// whatever the rest is doing.
    Signals,
    /// What just happened, on the beat.
    Accents,
    /// What just happened, at once: very short, and dry.
    Touch,
}

impl Layer {
    pub const ALL: [Layer; LAYERS] = [
        Layer::Pad,
        Layer::Melody,
        Layer::Bass,
        Layer::Pulse,
        Layer::Enemies,
        Layer::Shots,
        Layer::Boss,
        Layer::Signals,
        Layer::Accents,
        Layer::Touch,
    ];
}

pub(crate) const LAYERS: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Instrument {
    Pad,
    /// The calm's sequence.
    Arp,
    /// The calm's melody.
    Bell,
    Bass,
    /// What the enemies repeat.
    Riff,
    Stab,
    /// What many of them sing.
    Lead,
    Shot(Color),
    Drone,
    BossRiff,
    /// The voice of a boss's theme (below `theme::VOICES`).
    BossLead(usize),
    /// It slides, up before a strike, down when all falls.
    Siren,
    Trill,
    /// The chord of a strike.
    Blow,
    /// Something is torn: a squeal that falls onto its note.
    Zap,
    /// Something small, of metal.
    Ping,
    /// Something rings with the waves, and will give way.
    Ring,
    /// A color turns into another.
    Morph,
    Drum(Drum),
}

/// A note to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Note {
    pub(crate) layer: Layer,
    pub(crate) instrument: Instrument,
    /// MIDI number; for a drum, semitones above its own pitch.
    pub(crate) pitch: i32,
    /// The pitch it slides from: its own, not to slide.
    pub(crate) from: i32,
    /// From 0 to 1.
    pub(crate) velocity: f32,
    /// Seconds it is held; drums do not care, but for `Riser`.
    pub(crate) length: f32,
    /// From -1 (left) to 1 (right).
    pub(crate) pan: f32,
    /// Octaves its filter is open more than the patch says.
    pub(crate) open: f32,
}

/// Voices played at once; a few are kept for new notes, the quietest being
/// let go early when there are fewer.
const VOICES: usize = 64;
const SPARE_VOICES: usize = 8;
const HITS: usize = 32;

/// Sound of each layer over a block: left and right.
pub(crate) type Buses = [[[f32; BLOCK]; 2]; LAYERS];

pub(crate) struct Synth {
    rate: f32,
    cycles: Cycles,
    voices: [Option<Voice>; VOICES],
    hits: [Option<Hit>; HITS],
    rng: Rng,
    noise: u32,
}

/// What is left after a block of what falls by e in `seconds`.
fn fading(seconds: f32, rate: f32) -> f32 {
    if seconds <= 0.0 { 1.0 } else { (-(BLOCK as f32) / (seconds * rate)).exp() }
}

/// Heights on the left and right of something at `pan`, equally loud
/// anywhere.
fn panned(pan: f32) -> [f32; 2] {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * TAU / 8.0;
    [angle.cos(), angle.sin()]
}

/// Bends what is high toward 1: a hyperbolic tangent, nearly.
pub(crate) fn soft(v: f32) -> f32 {
    let v = v.clamp(-3.0, 3.0);
    v * (27.0 + v * v) / (27.0 + 9.0 * v * v)
}

impl Synth {
    pub(crate) fn new(rate: f32, seed: u64) -> Self {
        Self {
            rate,
            cycles: Cycles::new(rate),
            voices: [None; VOICES],
            hits: [None; HITS],
            rng: Rng::new(seed),
            noise: 0x2545_F491,
        }
    }

    pub(crate) fn play(&mut self, note: Note) {
        match note.instrument {
            Instrument::Drum(drum) => self.strike(drum, &note),
            _ => self.sing(&note),
        }
    }

    /// Lets go of every note of this instrument.
    pub(crate) fn let_go(&mut self, instrument: Instrument) {
        self.voices.iter_mut().flatten().filter(|v| v.instrument == instrument).for_each(Voice::let_go);
    }

    /// Stops everything at once: only to be heard by nobody.
    pub(crate) fn clear(&mut self) {
        (self.voices, self.hits) = ([None; VOICES], [None; HITS]);
    }

    /// Voices and drums under way.
    #[cfg(test)]
    pub(crate) fn playing(&self) -> usize {
        self.voices.iter().flatten().count() + self.hits.iter().flatten().count()
    }

    fn sing(&mut self, note: &Note) {
        let free = self.voices.iter().filter(|v| v.is_none()).count();
        if free <= SPARE_VOICES {
            // The quietest under way makes room, in a few milliseconds.
            let quick = fading(0.003, self.rate);
            let ringing = self.voices.iter_mut().flatten().filter(|v| !v.is_leaving(quick));
            if let Some(v) = ringing.min_by(|a, b| a.level.total_cmp(&b.level)) {
                v.hurry(quick);
            }
        }
        if let Some(slot) = self.voices.iter_mut().find(|v| v.is_none()) {
            *slot = Some(Voice::new(note, sounds::patch(note.instrument), self.rate, &mut self.rng));
        }
    }

    fn strike(&mut self, drum: Drum, note: &Note) {
        let cut = match drum {
            Drum::Hat => Some((Drum::Open, 0.012)),
            // One skin, one cymbal: a new hit takes over from what still rings.
            Drum::Kick | Drum::Thump | Drum::Ride => Some((drum, 0.03)),
            _ => None,
        };
        if let Some((cut, seconds)) = cut {
            let quick = fading(seconds, self.rate);
            self.hits.iter_mut().flatten().filter(|h| h.drum == cut).for_each(|h| h.choke(quick));
        }
        if let Some(slot) = self.hits.iter_mut().find(|h| h.is_none()) {
            *slot = Some(Hit::new(drum, note, self.rate));
        }
    }

    /// Adds the next block of every sound under way to its layer's bus. Tones
    /// are as loud as `duck` says, by layer, at the start and the end of the
    /// block; drums always as they are.
    pub(crate) fn render(&mut self, duck: &[[f32; 2]; LAYERS], buses: &mut Buses) {
        for slot in &mut self.voices {
            if let Some(v) = slot
                && !v.render(&self.cycles, self.rate, &mut buses[v.layer as usize])
            {
                *slot = None;
            }
        }
        for (bus, [from, to]) in buses.iter_mut().zip(duck) {
            let by = (to - from) / BLOCK as f32;
            for side in bus {
                side.iter_mut().enumerate().for_each(|(k, v)| *v *= from + by * k as f32);
            }
        }
        for slot in &mut self.hits {
            if let Some(h) = slot
                && !h.render(&mut self.noise, &mut buses[h.layer as usize])
            {
                *slot = None;
            }
        }
    }
}

#[cfg(test)]
mod tests;
