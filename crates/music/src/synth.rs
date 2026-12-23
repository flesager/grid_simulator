// SPDX-License-Identifier: GPL-3.0-or-later
//! The instruments: notes in, sound out, one bus of sound per layer of the
//! music. Everything is computed by blocks of `BLOCK` frames; envelopes are
//! straight lines within a block, so nothing ever jumps. Nothing is allocated
//! once built.
//!
//! Tones read a few cycles drawn beforehand, each made of a handful of
//! harmonics: soft by construction, and never folding back over the sampling
//! rate. Two of them, a dark and a bright one, blend as a note rings, like a
//! filter closing. Drums are a falling sine and a band of noise.

use std::f32::consts::TAU;

use crate::moment::Color;
use crate::rng::Rng;

/// Frames computed at once: under a millisecond.
pub(crate) const BLOCK: usize = 32;

/// The layers of the music, each with its own loudness, echo and purpose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layer {
    /// Sustained chords, always there.
    Pad,
    /// The melody of the calm.
    Melody,
    /// Long notes in the calm, a beat when enemies press.
    Bass,
    /// Drums and a stubborn figure: the enemies.
    Enemies,
    /// A note per shot: the player.
    Shots,
    /// Drone, theme and drum of the boss.
    Boss,
    /// A boss about to strike, and its blow: always at their level, whatever
    /// the rest is doing.
    Signals,
    /// What just happened.
    Accents,
}

impl Layer {
    pub const ALL: [Layer; LAYERS] = [
        Layer::Pad,
        Layer::Melody,
        Layer::Bass,
        Layer::Enemies,
        Layer::Shots,
        Layer::Boss,
        Layer::Signals,
        Layer::Accents,
    ];
}

pub(crate) const LAYERS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Instrument {
    Pad,
    Bell,
    Bass,
    Figure,
    Shot(Color),
    Drone,
    /// The voice of a boss's theme (below `theme::LEADS`).
    Lead(usize),
    Tremolo,
    Trill,
    Stab,
    Chime,
    Drum(Drum),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Drum {
    /// A large frame drum: the enemies' beat.
    Frame,
    Rim,
    Shaker,
    Tom,
    /// The boss's.
    Boom,
    /// The boss's, when it strikes.
    Blow,
    /// A breath that rises.
    Swell,
    /// The heartbeat of a hull almost gone.
    Heart,
    /// The player is hit.
    Thud,
}

impl Instrument {
    pub(crate) fn layer(self) -> Layer {
        match self {
            Instrument::Pad => Layer::Pad,
            Instrument::Bell => Layer::Melody,
            Instrument::Bass => Layer::Bass,
            Instrument::Figure => Layer::Enemies,
            Instrument::Shot(_) => Layer::Shots,
            Instrument::Drone | Instrument::Lead(_) | Instrument::Trill => Layer::Boss,
            Instrument::Tremolo | Instrument::Stab | Instrument::Drum(Drum::Blow) => Layer::Signals,
            Instrument::Chime => Layer::Accents,
            Instrument::Drum(Drum::Frame | Drum::Rim | Drum::Shaker | Drum::Tom) => Layer::Enemies,
            Instrument::Drum(Drum::Boom) => Layer::Boss,
            Instrument::Drum(Drum::Swell | Drum::Heart | Drum::Thud) => Layer::Accents,
        }
    }
}

/// A note to play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Note {
    pub(crate) instrument: Instrument,
    /// MIDI number; for a drum, semitones above its own pitch.
    pub(crate) pitch: i32,
    /// From 0 to 1.
    pub(crate) velocity: f32,
    /// Seconds it is held; drums do not care, but for `Swell`.
    pub(crate) length: f32,
    /// From -1 (left) to 1 (right).
    pub(crate) pan: f32,
}

/// One cycle of a tone.
#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Soft,
    Odd,
    Warm,
    Brass,
}

/// The harmonics of each `Wave`, in order.
const HARMONICS: [&[f32]; 5] = [
    &[1.0],
    &[1.0, 0.30, 0.12, 0.05],
    &[1.0, 0.03, 0.34, 0.02, 0.16, 0.0, 0.07],
    &[1.0, 0.48, 0.30, 0.20, 0.13, 0.08, 0.05, 0.03],
    &[1.0, 0.75, 0.62, 0.44, 0.28, 0.18, 0.10, 0.06, 0.03],
];

const CYCLE: usize = 2048;
/// Bits of a phase below the place in a cycle.
const FRACTION: u32 = 32 - CYCLE.trailing_zeros();

/// How a tone sounds.
struct Tone {
    dark: Wave,
    bright: Wave,
    /// The second oscillator: its frequency against the first's, its height,
    /// and how fast it dies out, in seconds (0: with the first).
    ratio: f32,
    second: f32,
    second_decay: f32,
    /// Seconds to rise, to fall to `sustain`, and to die out once let go.
    attack: f32,
    decay: f32,
    sustain: f32,
    release: f32,
    /// Share of the bright cycle at first, in the end, and the seconds between.
    bright_from: f32,
    bright_to: f32,
    bright_time: f32,
    /// How far the pitch wavers, in semitones.
    vibrato: f32,
    gain: f32,
}

/// What `Tone`s share unless they say otherwise.
const PLUCK: Tone = Tone {
    dark: Wave::Sine,
    bright: Wave::Soft,
    ratio: 1.0,
    second: 0.0,
    second_decay: 0.0,
    attack: 0.004,
    decay: 0.3,
    sustain: 0.0,
    release: 0.15,
    bright_from: 0.6,
    bright_to: 0.0,
    bright_time: 0.15,
    vibrato: 0.0,
    gain: 0.2,
};

/// Two oscillators this far apart, as a ratio, sound like one wider voice.
const WIDE: f32 = 1.0045;

const PAD: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Warm,
    ratio: WIDE,
    second: 1.0,
    attack: 1.3,
    decay: 6.0,
    sustain: 0.7,
    release: 1.6,
    bright_from: 0.35,
    bright_to: 0.12,
    bright_time: 3.0,
    vibrato: 0.03,
    gain: 0.05,
    ..PLUCK
};
const BELL: Tone =
    Tone { ratio: 3.0, second: 0.2, second_decay: 0.25, attack: 0.006, decay: 0.9, release: 0.6, gain: 0.13, ..PLUCK };
const BASS: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Warm,
    attack: 0.012,
    decay: 0.8,
    sustain: 0.35,
    release: 0.12,
    bright_from: 0.8,
    bright_to: 0.25,
    gain: 0.22,
    ..PLUCK
};
const FIGURE: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Odd,
    decay: 0.16,
    release: 0.08,
    bright_from: 1.0,
    bright_to: 0.4,
    gain: 0.35,
    ..PLUCK
};
/// The shots' notes, by color: glass, wood, a low string, a swell.
const SHOTS: [Tone; 4] = [
    Tone {
        bright: Wave::Odd,
        ratio: 4.0,
        second: 0.22,
        second_decay: 0.07,
        decay: 0.28,
        release: 0.2,
        bright_from: 0.9,
        gain: 0.18,
        ..PLUCK
    },
    Tone {
        dark: Wave::Soft,
        bright: Wave::Odd,
        ratio: 3.93,
        second: 0.2,
        second_decay: 0.05,
        decay: 0.34,
        gain: 0.19,
        ..PLUCK
    },
    Tone {
        dark: Wave::Soft,
        bright: Wave::Warm,
        attack: 0.006,
        decay: 0.6,
        release: 0.25,
        bright_from: 0.8,
        bright_to: 0.1,
        bright_time: 0.2,
        gain: 0.27,
        ..PLUCK
    },
    Tone {
        dark: Wave::Soft,
        bright: Wave::Warm,
        ratio: WIDE,
        second: 0.9,
        attack: 0.16,
        decay: 1.4,
        sustain: 0.2,
        release: 0.8,
        bright_to: 0.2,
        bright_time: 0.8,
        gain: 0.115,
        ..PLUCK
    },
];
const DRONE: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Odd,
    ratio: 1.006,
    second: 1.0,
    attack: 1.6,
    decay: 4.0,
    sustain: 0.85,
    release: 1.4,
    bright_from: 0.2,
    bright_to: 0.7,
    bright_time: 3.0,
    gain: 0.06,
    ..PLUCK
};
const LEAD: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Brass,
    ratio: 1.003,
    second: 0.5,
    attack: 0.04,
    decay: 0.6,
    sustain: 0.65,
    release: 0.2,
    bright_from: 0.9,
    bright_to: 0.6,
    bright_time: 0.4,
    vibrato: 0.1,
    gain: 0.17,
    ..PLUCK
};
/// The voices of the bosses' themes: a horn, a reed, a bowed string.
const LEADS: [Tone; crate::theme::LEADS] = [
    LEAD,
    Tone { dark: Wave::Soft, bright: Wave::Odd, second: 0.0, attack: 0.03, bright_to: 0.8, gain: 0.25, ..LEAD },
    Tone { bright: Wave::Warm, ratio: 1.007, second: 1.0, attack: 0.07, bright_to: 0.7, gain: 0.15, ..LEAD },
];
const TREMOLO: Tone = Tone { bright: Wave::Brass, attack: 0.008, decay: 0.14, gain: 0.2, ..PLUCK };
const TRILL: Tone = Tone { bright: Wave::Odd, attack: 0.012, decay: 0.2, gain: 0.11, ..PLUCK };
const STAB: Tone = Tone {
    dark: Wave::Soft,
    bright: Wave::Brass,
    attack: 0.01,
    decay: 0.4,
    release: 0.25,
    bright_from: 0.8,
    gain: 0.16,
    ..PLUCK
};
const CHIME: Tone =
    Tone { ratio: 2.76, second: 0.18, second_decay: 0.3, decay: 1.0, release: 0.8, gain: 0.13, ..PLUCK };

fn tone(instrument: Instrument) -> &'static Tone {
    match instrument {
        Instrument::Pad => &PAD,
        Instrument::Bell => &BELL,
        Instrument::Bass => &BASS,
        Instrument::Figure => &FIGURE,
        Instrument::Shot(color) => &SHOTS[color as usize],
        Instrument::Drone => &DRONE,
        Instrument::Lead(k) => &LEADS[k % LEADS.len()],
        Instrument::Tremolo => &TREMOLO,
        Instrument::Trill => &TRILL,
        Instrument::Stab => &STAB,
        Instrument::Chime | Instrument::Drum(_) => &CHIME,
    }
}

/// How a drum sounds: a sine falling from a frequency to another, its body,
/// and noise around a third.
struct Skin {
    from: f32,
    to: f32,
    fall: f32,
    tone: f32,
    tone_decay: f32,
    /// A second sine: how many times as high, as loud, and its own decay. All
    /// that small speakers play of the low drums.
    body: (f32, f32, f32),
    noise: f32,
    noise_decay: f32,
    noise_around: f32,
    attack: f32,
    gain: f32,
}

fn skin(drum: Drum) -> Skin {
    let skin = |(from, to, fall), (tone, tone_decay), body, (noise, noise_decay, noise_around), attack, gain| Skin {
        from,
        to,
        fall,
        tone,
        tone_decay,
        body,
        noise,
        noise_decay,
        noise_around,
        attack,
        gain,
    };
    const NONE: (f32, f32, f32) = (1.0, 0.0, 0.01);
    match drum {
        Drum::Frame => skin((104.0, 56.0, 0.05), (0.85, 0.2), (3.7, 1.0, 0.13), (0.45, 0.04, 800.0), 0.003, 0.33),
        Drum::Rim => skin((330.0, 290.0, 0.03), (0.35, 0.05), NONE, (1.0, 0.07, 1700.0), 0.002, 0.42),
        Drum::Shaker => skin((200.0, 200.0, 1.0), (0.0, 0.01), NONE, (1.0, 0.045, 5200.0), 0.008, 0.30),
        Drum::Tom => skin((165.0, 105.0, 0.08), (1.0, 0.24), (2.4, 0.3, 0.1), (0.2, 0.03, 900.0), 0.003, 0.30),
        Drum::Boom | Drum::Blow => {
            skin((78.0, 43.0, 0.09), (1.0, 0.55), (4.4, 0.75, 0.18), (0.45, 0.09, 420.0), 0.005, 0.32)
        }
        Drum::Swell => skin((200.0, 200.0, 1.0), (0.0, 0.01), NONE, (1.0, 0.25, 1300.0), 1.0, 0.13),
        Drum::Heart => skin((62.0, 46.0, 0.05), (1.0, 0.13), (4.7, 0.6, 0.09), (0.0, 0.01, 300.0), 0.012, 0.42),
        Drum::Thud => skin((92.0, 44.0, 0.08), (1.0, 0.3), (4.1, 0.3, 0.12), (0.5, 0.09, 420.0), 0.004, 0.45),
    }
}

/// Where a note is in its life.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Rising,
    Holding,
    LetGo,
}

/// A tone being played.
#[derive(Clone, Copy)]
struct Voice {
    instrument: Instrument,
    stage: Stage,
    /// Blocks until it is let go.
    held: u32,
    waves: [usize; 2],
    phases: [u32; 2],
    /// Phase it gains each frame, without its vibrato.
    steps: [f32; 2],
    vibrato: f32,
    wobble: f32,
    /// How far it rose, from 0 to 1, and by how much each block.
    rise: f32,
    rise_by: f32,
    level: f32,
    sustain: f32,
    /// What is left after a block of what goes on dying: the note, the second
    /// oscillator, the brightness, the note let go.
    decay: f32,
    second_decay: f32,
    bright_decay: f32,
    release: f32,
    second: f32,
    bright: f32,
    bright_to: f32,
    /// Heights on the left and right, of each oscillator.
    gains: [[f32; 2]; 2],
    /// What they were at the end of the last block, envelope and all.
    now: [[f32; 2]; 2],
}

/// A drum being played.
#[derive(Clone, Copy)]
struct Hit {
    layer: Layer,
    phase: f32,
    /// The same for what sounds over it, so many times as high.
    body_phase: f32,
    body_ratio: f32,
    /// Its frequency, in cycles per block's frame, and where it falls to.
    frequency: f32,
    to: f32,
    fall: f32,
    tone: f32,
    tone_decay: f32,
    body: f32,
    body_decay: f32,
    noise: f32,
    noise_decay: f32,
    /// The noise's filter: its settings, then its state.
    cut: f32,
    damping: f32,
    band: f32,
    low: f32,
    rise: f32,
    rise_by: f32,
    pan: [f32; 2],
    /// Heights of the tone, the body and the noise at the end of the last block.
    now: [f32; 3],
}

/// Below this, a sound that dies is gone.
const GONE: f32 = 1e-4;
/// Voices played at once; a few are kept for new notes, the quietest being
/// let go early when there are fewer.
const VOICES: usize = 64;
const SPARE_VOICES: usize = 8;
const HITS: usize = 24;

/// Sound of each layer over a block: left and right.
pub(crate) type Buses = [[[f32; BLOCK]; 2]; LAYERS];

pub(crate) struct Synth {
    rate: f32,
    cycles: Vec<[f32; CYCLE + 1]>,
    voices: [Option<Voice>; VOICES],
    hits: [Option<Hit>; HITS],
    rng: Rng,
    noise: u32,
}

/// What is left after a block of what falls by e in `seconds`.
fn fading(seconds: f32, rate: f32) -> f32 {
    if seconds <= 0.0 { 1.0 } else { (-(BLOCK as f32) / (seconds * rate)).exp() }
}

fn blocks(seconds: f32, rate: f32) -> u32 {
    (seconds.clamp(0.0, 600.0) * rate / BLOCK as f32) as u32
}

/// Heights on the left and right of something at `pan`, equally loud
/// anywhere.
fn panned(pan: f32) -> [f32; 2] {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * TAU / 8.0;
    [angle.cos(), angle.sin()]
}

impl Synth {
    pub(crate) fn new(rate: f32, seed: u64) -> Self {
        let cycle = |harmonics: &&[f32]| {
            let mut cycle = [0.0; CYCLE + 1];
            for (k, v) in cycle.iter_mut().enumerate() {
                let t = k as f32 / CYCLE as f32 * TAU;
                *v = harmonics.iter().enumerate().map(|(h, a)| a * (t * (h + 1) as f32).sin()).sum();
            }
            // As loud as a sine of height 1, whatever its harmonics.
            let power: f32 = harmonics.iter().map(|a| a * a).sum();
            cycle.map(|v| v / power.sqrt())
        };
        Self {
            rate,
            cycles: HARMONICS.iter().map(cycle).collect(),
            voices: [None; VOICES],
            hits: [None; HITS],
            rng: Rng::new(seed),
            noise: 0x2545_F491,
        }
    }

    pub(crate) fn play(&mut self, note: Note) {
        match note.instrument {
            Instrument::Drum(drum) => self.strike(drum, note),
            _ => self.sing(note),
        }
    }

    /// Lets go of every note of this instrument.
    pub(crate) fn let_go(&mut self, instrument: Instrument) {
        for v in self.voices.iter_mut().flatten().filter(|v| v.instrument == instrument) {
            v.held = 0;
        }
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

    fn sing(&mut self, note: Note) {
        let free = self.voices.iter().filter(|v| v.is_none()).count();
        if free <= SPARE_VOICES {
            // The quietest under way makes room, in a few milliseconds.
            let quick = fading(0.008, self.rate);
            let ringing = self.voices.iter_mut().flatten().filter(|v| v.release > quick);
            if let Some(v) = ringing.min_by(|a, b| a.level.total_cmp(&b.level)) {
                (v.stage, v.release) = (Stage::LetGo, quick);
            }
        }
        let Some(slot) = self.voices.iter().position(Option::is_none) else { return };
        let (t, rate) = (tone(note.instrument), self.rate);
        let step = |ratio: f32| {
            let hertz = 440.0 * 2f32.powf((note.pitch as f32 - 69.0) / 12.0) * ratio;
            (hertz / rate).min(0.4) * 2f32.powi(32)
        };
        // Sustained voices start anywhere in their cycle, or two of them
        // would always beat in the same way; short ones start from silence.
        let sustained = t.attack > 0.02;
        let phase = |rng: &mut Rng| if sustained { rng.next_u64() as u32 } else { 0 };
        let height = t.gain * note.velocity;
        let wide = t.ratio < 1.01 && t.second > 0.0;
        let pans = if wide { [note.pan - 0.45, note.pan + 0.45] } else { [note.pan; 2] };
        let gains = [panned(pans[0]).map(|g| g * height), panned(pans[1]).map(|g| g * height)];
        self.voices[slot] = Some(Voice {
            instrument: note.instrument,
            stage: Stage::Rising,
            held: blocks(note.length, rate).max(1),
            waves: [t.dark as usize, t.bright as usize],
            phases: [phase(&mut self.rng), phase(&mut self.rng)],
            steps: [step(1.0), step(t.ratio)],
            vibrato: t.vibrato,
            wobble: self.rng.unit() * TAU,
            rise: 0.0,
            rise_by: (BLOCK as f32 / (t.attack * rate)).min(1.0),
            level: 0.0,
            sustain: t.sustain,
            decay: fading(t.decay, rate),
            second_decay: fading(t.second_decay, rate),
            bright_decay: fading(t.bright_time, rate),
            release: fading(t.release / 3.0, rate),
            second: t.second,
            // Played softly, a note is darker too.
            bright: t.bright_from * (0.4 + 0.6 * note.velocity),
            bright_to: t.bright_to,
            gains,
            now: [[0.0; 2]; 2],
        });
    }

    fn strike(&mut self, drum: Drum, note: Note) {
        let Some(slot) = self.hits.iter().position(Option::is_none) else { return };
        let (s, rate) = (skin(drum), self.rate);
        let up = 2f32.powf(note.pitch as f32 / 12.0);
        let height = s.gain * note.velocity;
        // A state variable filter: a band around a frequency.
        let around = (s.noise_around * up).min(rate * 0.4);
        // A swell rises for as long as it is held.
        let attack = if drum == Drum::Swell { note.length.max(0.05) } else { s.attack };
        self.hits[slot] = Some(Hit {
            layer: note.instrument.layer(),
            phase: 0.0,
            body_phase: 0.0,
            body_ratio: s.body.0,
            frequency: s.from * up / rate,
            to: s.to * up / rate,
            fall: fading(s.fall, rate),
            tone: s.tone * height,
            tone_decay: fading(s.tone_decay, rate),
            body: s.body.1 * height,
            body_decay: fading(s.body.2, rate),
            noise: s.noise * height,
            noise_decay: fading(s.noise_decay, rate),
            cut: (TAU * around / rate / 2.0).tan(),
            damping: 0.9,
            band: 0.0,
            low: 0.0,
            rise: 0.0,
            rise_by: (BLOCK as f32 / (attack * rate)).min(1.0),
            pan: panned(note.pan),
            now: [0.0; 3],
        });
    }

    /// Adds the next block of every sound under way to its layer's bus.
    pub(crate) fn render(&mut self, buses: &mut Buses) {
        for slot in &mut self.voices {
            if let Some(v) = slot
                && !v.render(&self.cycles, self.rate, &mut buses[v.instrument.layer() as usize])
            {
                *slot = None;
            }
        }
        for slot in &mut self.hits {
            if let Some(h) = slot
                && !h.render(&self.cycles[Wave::Sine as usize], &mut self.noise, &mut buses[h.layer as usize])
            {
                *slot = None;
            }
        }
    }
}

impl Voice {
    /// Adds its next block to `bus`; false once it is over.
    fn render(&mut self, cycles: &[[f32; CYCLE + 1]], rate: f32, bus: &mut [[f32; BLOCK]; 2]) -> bool {
        self.held = self.held.saturating_sub(1);
        if self.held == 0 {
            self.stage = Stage::LetGo;
        }
        match self.stage {
            Stage::Rising => {
                self.rise = (self.rise + self.rise_by).min(1.0);
                self.level = self.rise * self.rise * (3.0 - 2.0 * self.rise);
                if self.rise >= 1.0 {
                    self.stage = Stage::Holding;
                }
            }
            Stage::Holding => self.level = self.sustain + (self.level - self.sustain) * self.decay,
            Stage::LetGo => self.level *= self.release,
        }
        // A last block down to silence.
        let over = self.level < GONE && self.stage != Stage::Rising;
        if over {
            self.level = 0.0;
        }
        self.second *= self.second_decay;
        if self.second < 1e-3 {
            self.second = 0.0;
        }
        let bright = self.bright;
        self.bright = self.bright_to + (self.bright - self.bright_to) * self.bright_decay;
        let bright_by = (self.bright - bright) / BLOCK as f32;

        self.wobble = (self.wobble + TAU * 5.1 * BLOCK as f32 / rate) % TAU;
        // A semitone is about 5.9%.
        let bend = 1.0 + 0.059 * self.vibrato * self.wobble.sin();
        let steps = self.steps.map(|s| (s * bend) as u32);

        let heights = [self.level, self.level * self.second];
        let goal: [[f32; 2]; 2] = std::array::from_fn(|o| self.gains[o].map(|g| g * heights[o]));
        let by: [[f32; 2]; 2] =
            std::array::from_fn(|o| std::array::from_fn(|side| (goal[o][side] - self.now[o][side]) / BLOCK as f32));
        let [dark, light] = self.waves.map(|w| &cycles[w]);
        let [left, right] = bus;
        for (o, step) in steps.into_iter().enumerate() {
            if goal[o] == [0.0; 2] && self.now[o] == [0.0; 2] {
                continue;
            }
            let ([mut l, mut r], [l_by, r_by]) = (self.now[o], by[o]);
            let (mut phase, mut b) = (self.phases[o], bright);
            for (left, right) in left.iter_mut().zip(right.iter_mut()) {
                let at = (phase >> FRACTION) as usize & (CYCLE - 1);
                let part = (phase & ((1 << FRACTION) - 1)) as f32 / (1u32 << FRACTION) as f32;
                let d = dark[at] + (dark[at + 1] - dark[at]) * part;
                let u = light[at] + (light[at + 1] - light[at]) * part;
                let v = d + (u - d) * b;
                l += l_by;
                r += r_by;
                b += bright_by;
                *left += v * l;
                *right += v * r;
                phase = phase.wrapping_add(step);
            }
            self.phases[o] = phase;
        }
        self.now = goal;
        !over
    }
}

impl Hit {
    /// Adds its next block to `bus`; false once it is over.
    fn render(&mut self, sine: &[f32; CYCLE + 1], noise: &mut u32, bus: &mut [[f32; BLOCK]; 2]) -> bool {
        let rising = self.rise < 1.0;
        self.rise = (self.rise + self.rise_by).min(1.0);
        if !rising {
            self.tone *= self.tone_decay;
            self.body *= self.body_decay;
            self.noise *= self.noise_decay;
        }
        // Squared: a long rise starts from almost nothing.
        let rise = self.rise * self.rise;
        let over = !rising && self.tone < GONE && self.body < GONE && self.noise < GONE;
        let goal = if over { [0.0; 3] } else { [self.tone, self.body, self.noise].map(|h| h * rise) };
        let by = [0, 1, 2].map(|k| (goal[k] - self.now[k]) / BLOCK as f32);
        self.frequency = self.to + (self.frequency - self.to) * self.fall;
        let [mut tone, mut body, mut hiss] = self.now;
        let scale = 1.0 / (1.0 + self.cut * (self.cut + self.damping));
        // No need to blend two places of the cycle: a drum is not that pure.
        let at = |phase: f32| sine[(phase * CYCLE as f32) as usize & (CYCLE - 1)];
        let [left, right] = bus;
        for (left, right) in left.iter_mut().zip(right) {
            tone += by[0];
            body += by[1];
            hiss += by[2];
            self.phase += self.frequency;
            self.phase -= self.phase.floor();
            self.body_phase += self.frequency * self.body_ratio;
            self.body_phase -= self.body_phase.floor();
            *noise ^= *noise << 13;
            *noise ^= *noise >> 17;
            *noise ^= *noise << 5;
            let white = *noise as i32 as f32 / 2f32.powi(31);
            let high = (white - self.low - (self.cut + self.damping) * self.band) * scale;
            let band = self.band + self.cut * high;
            self.band = band + self.cut * high;
            let low = self.low + self.cut * band;
            self.low = low + self.cut * band;
            let v = at(self.phase) * tone + at(self.body_phase) * body + band * hiss;
            *left += v * self.pan[0];
            *right += v * self.pan[1];
        }
        self.now = goal;
        !over
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Instrument::*;

    const RATE: f32 = 48000.0;

    const EVERY: [Instrument; 25] = [
        Pad,
        Bell,
        Bass,
        Figure,
        Shot(Color::Blue),
        Shot(Color::Green),
        Shot(Color::Red),
        Shot(Color::Violet),
        Drone,
        Lead(0),
        Lead(1),
        Lead(2),
        Tremolo,
        Trill,
        Stab,
        Chime,
        Drum(super::Drum::Frame),
        Drum(super::Drum::Rim),
        Drum(super::Drum::Shaker),
        Drum(super::Drum::Tom),
        Drum(super::Drum::Boom),
        Drum(super::Drum::Blow),
        Drum(super::Drum::Swell),
        Drum(super::Drum::Heart),
        Drum(super::Drum::Thud),
    ];

    fn note(instrument: Instrument) -> Note {
        let pitch = if matches!(instrument, Drum(_)) { 0 } else { 60 };
        Note { instrument, pitch, velocity: 1.0, length: 0.5, pan: 0.0 }
    }

    /// The left side of what the synth plays over so many seconds.
    fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
        let mut heard = Vec::new();
        while (heard.len() as f32) < seconds * RATE {
            let mut buses = [[[0.0; BLOCK]; 2]; LAYERS];
            synth.render(&mut buses);
            heard.extend((0..BLOCK).map(|k| buses.iter().map(|b| b[0][k]).sum::<f32>()));
        }
        heard
    }

    #[test]
    fn every_instrument_sounds_on_its_layer_then_ends() {
        for instrument in EVERY {
            let mut synth = Synth::new(RATE, 1);
            synth.play(note(instrument));
            let mut buses = [[[0.0; BLOCK]; 2]; LAYERS];
            for _ in 0..200 {
                synth.render(&mut buses);
            }
            for (k, bus) in buses.iter().enumerate() {
                assert_eq!(k == instrument.layer() as usize, bus[0].iter().any(|&v| v != 0.0), "{instrument:?}");
            }
            let heard = listen(&mut synth, 8.0);
            assert!(heard.iter().all(|v| v.is_finite() && v.abs() < 1.0));
            assert_eq!(synth.playing(), 0, "{instrument:?} never ends");
        }
    }

    #[test]
    fn notes_start_and_end_without_a_click() {
        // A click is a jump: against what a note this loud does from one
        // frame to the next, at most.
        for instrument in EVERY.into_iter().filter(|i| !matches!(i, Drum(_))) {
            let mut synth = Synth::new(RATE, 1);
            synth.play(note(instrument));
            let heard = listen(&mut synth, 6.0);
            let peak = heard.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let jump = heard.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
            // Middle C and its harmonics: the steepest of them, all in phase.
            assert!(jump < 0.25 * peak, "{instrument:?} jumps by {jump}, its peak is {peak}");
            assert!(heard[0].abs() < 0.01 * peak, "{instrument:?} starts at {}", heard[0]);
        }
    }

    #[test]
    fn a_flood_of_notes_never_runs_out_of_voices_nor_blows_up() {
        let mut synth = Synth::new(RATE, 1);
        for k in 0..2000 {
            for instrument in [Bell, Pad, Drum(super::Drum::Boom)] {
                synth.play(Note { pitch: 40 + k % 40, velocity: 0.3, ..note(instrument) });
            }
            let mut buses = [[[0.0; BLOCK]; 2]; LAYERS];
            synth.render(&mut buses);
            assert!(buses.iter().flatten().flatten().all(|v| v.is_finite() && v.abs() < 20.0));
        }
        listen(&mut synth, 10.0);
        assert_eq!(synth.playing(), 0);
    }
}
