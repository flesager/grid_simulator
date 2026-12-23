// SPDX-License-Identifier: GPL-3.0-or-later
//! Tones: two oscillators a little apart, a third one under or over them, then
//! a filter that closes as the note rings, and a touch of saturation.
//!
//! The oscillators read cycles drawn beforehand, one for each octave, with
//! the harmonics that fit under half the sampling rate: nothing folds back.

use std::f32::consts::TAU;

use super::{BLOCK, Instrument, Layer, Note, fading, panned, soft};
use crate::rng::Rng;

/// One cycle of an oscillator.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Wave {
    Sine,
    Triangle,
    Square,
    Saw,
}

const WAVES: usize = 4;
const CYCLE: usize = 2048;
/// Bits of a phase below the place in a cycle.
const FRACTION: u32 = 32 - CYCLE.trailing_zeros();
/// A cycle for each octave from this one up, in hertz.
const LOWEST: f32 = 27.5;
const OCTAVES: usize = 10;

/// The cycles of every wave, octave by octave.
pub(super) struct Cycles(Vec<[f32; CYCLE + 1]>);

impl Cycles {
    pub(super) fn new(rate: f32) -> Self {
        let sine: Vec<f32> = (0..CYCLE).map(|k| (k as f32 / CYCLE as f32 * TAU).sin()).collect();
        // The height of a harmonic, all of them together as loud as a sine of
        // height 1.
        let height = |wave: Wave, h: usize| {
            let (odd, over) = (h % 2 == 1, 1.0 / h as f32);
            match wave {
                Wave::Sine => f32::from(h == 1),
                Wave::Triangle if odd => 0.993 * over * over * if h % 4 == 1 { 1.0 } else { -1.0 },
                Wave::Square if odd => 0.9 * over,
                Wave::Saw => 0.78 * over,
                _ => 0.0,
            }
        };
        let mut cycles = Vec::with_capacity(WAVES * OCTAVES);
        for wave in [Wave::Sine, Wave::Triangle, Wave::Square, Wave::Saw] {
            for octave in 0..OCTAVES {
                let mut cycle = [0.0; CYCLE + 1];
                for h in 1..=harmonics(octave, rate) {
                    let height = height(wave, h);
                    if height != 0.0 {
                        cycle.iter_mut().enumerate().for_each(|(k, v)| *v += height * sine[h * k % CYCLE]);
                    }
                }
                cycles.push(cycle);
            }
        }
        Self(cycles)
    }

    /// Which one to read for a wave at that many hertz.
    fn index(wave: Wave, hertz: f32) -> usize {
        let octave = (hertz / LOWEST).max(1.0).log2() as usize;
        wave as usize * OCTAVES + octave.min(OCTAVES - 1)
    }
}

/// How many harmonics fit under the highest frequency, for any note of an
/// octave.
fn harmonics(octave: usize, rate: f32) -> usize {
    let top = LOWEST * 2f32.powi(octave as i32 + 1);
    (((0.42 * rate).min(18_000.0) / top) as usize).clamp(1, 340)
}

/// How a tone sounds.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Patch {
    pub(crate) wave: Wave,
    /// How far apart the two oscillators are, in semitones, one on each side;
    /// 0: a single one.
    pub(crate) spread: f32,
    /// A third oscillator in the middle: its wave, its frequency against the
    /// first's, its height.
    pub(crate) third: (Wave, f32, f32),
    /// Seconds to rise, to fall to `sustain`, and to die out once let go.
    pub(crate) attack: f32,
    pub(crate) decay: f32,
    pub(crate) sustain: f32,
    pub(crate) release: f32,
    /// Where the filter ends up, in hertz (for middle C: it follows the note,
    /// half as much), the octaves above it starts from, and the seconds it
    /// takes to come down.
    pub(crate) cutoff: f32,
    pub(crate) sweep: f32,
    pub(crate) sweep_time: f32,
    /// How much the filter rings, from 0 to 1.
    pub(crate) ring: f32,
    /// A filter twice as steep.
    pub(crate) steep: bool,
    /// Saturation, from 0 (none); 1 is warm, 4 bites.
    pub(crate) drive: f32,
    /// Seconds a slide takes from a note to the next; 0: as long as the note.
    pub(crate) glide: f32,
    /// How far the pitch wavers, in semitones.
    pub(crate) vibrato: f32,
    pub(crate) gain: f32,
}

/// What patches share unless they say otherwise: a short plucked saw.
pub(crate) const PLUCK: Patch = Patch {
    wave: Wave::Saw,
    spread: 0.0,
    third: (Wave::Sine, 1.0, 0.0),
    attack: 0.001,
    decay: 0.22,
    sustain: 0.0,
    release: 0.12,
    cutoff: 700.0,
    sweep: 3.0,
    sweep_time: 0.08,
    ring: 0.2,
    steep: false,
    drive: 0.0,
    glide: 0.03,
    vibrato: 0.0,
    gain: 0.15,
};

/// Where a note is in its life.
#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Rising,
    Holding,
    LetGo,
}

/// Below this, a sound that dies is gone.
const GONE: f32 = 5e-4;

/// A state variable filter's settings, for its low output (Zavalishin's, which
/// stays stable however fast it moves): `g`, from its frequency, and how much
/// it is damped.
fn low_pass(g: f32, damping: f32) -> [f32; 3] {
    let a = 1.0 / (1.0 + g * (g + damping));
    [a, g * a, g * g * a]
}

fn run(state: &mut [f32; 2], [a, b, c]: [f32; 3], v: f32) -> f32 {
    let rest = v - state[1];
    let band = a * state[0] + b * rest;
    let low = state[1] + b * state[0] + c * rest;
    *state = [2.0 * band - state[0], 2.0 * low - state[1]];
    low
}

/// A tone being played.
#[derive(Clone, Copy)]
pub(super) struct Voice {
    pub(super) instrument: Instrument,
    pub(super) layer: Layer,
    patch: &'static Patch,
    stage: Stage,
    /// Blocks until it is let go.
    held: u32,
    /// The oscillators: left, right (or both sides), and third.
    cycles: [usize; 3],
    phases: [u32; 3],
    /// Phase each gains a frame, without slide nor vibrato.
    steps: [f32; 3],
    /// Semitones the pitch is still away from its own, and what changes it at
    /// each block: a share that is left, or as much each time.
    bend: f32,
    bend_keeps: f32,
    bend_by: f32,
    wobble: f32,
    /// How far it rose, from 0 to 1, and by how much each block.
    rise: f32,
    rise_by: f32,
    pub(super) level: f32,
    decay: f32,
    release: f32,
    /// The filter: where it ends, in hertz, the octaves above that, and what
    /// is left of them after a block.
    cutoff: f32,
    sweep: f32,
    sweep_keeps: f32,
    settings: [[f32; 3]; 2],
    states: [[[f32; 2]; 2]; 2],
    /// Heights on the left and right, of each side's oscillator.
    gains: [[f32; 2]; 2],
    /// Its level at the end of the last block.
    now: f32,
}

impl Voice {
    pub(super) fn new(note: &Note, patch: &'static Patch, rate: f32, rng: &mut Rng) -> Self {
        let hertz = |pitch: f32| 440.0 * 2f32.powf((pitch - 69.0) / 12.0);
        let (pitch, bend) = (note.pitch as f32, (note.from - note.pitch) as f32);
        let ratios = [2f32.powf(-patch.spread / 24.0), 2f32.powf(patch.spread / 24.0), patch.third.1];
        let waves = [patch.wave, patch.wave, patch.third.0];
        // A long note starts anywhere in its cycle, or its two sides would
        // always beat in the same way; a short one, from silence.
        let phase = if patch.attack > 0.02 { rng.next_u64() as u32 } else { 1 << 31 };
        let height = patch.gain * note.velocity;
        let wide = patch.spread > 0.0;
        let pans = if wide { [note.pan - 0.6, note.pan + 0.6] } else { [note.pan; 2] };
        let held = (note.length.clamp(0.0, 600.0) * rate / BLOCK as f32) as u32;
        let mut voice = Self {
            instrument: note.instrument,
            layer: note.layer,
            patch,
            stage: Stage::Rising,
            held: held.max(1),
            cycles: std::array::from_fn(|k| Cycles::index(waves[k], hertz(pitch + bend.max(0.0)) * ratios[k])),
            phases: [phase, if patch.attack > 0.02 { rng.next_u64() as u32 } else { phase }, 1 << 31],
            steps: ratios.map(|r| (hertz(pitch) * r / rate).min(0.4) * 2f32.powi(32)),
            bend,
            bend_keeps: if patch.glide > 0.0 { fading(patch.glide, rate) } else { 1.0 },
            bend_by: if patch.glide > 0.0 { 0.0 } else { -bend / held.max(1) as f32 },
            wobble: rng.unit() * TAU,
            rise: 0.0,
            rise_by: (BLOCK as f32 / (patch.attack * rate)).min(1.0),
            level: 0.0,
            decay: fading(patch.decay, rate),
            release: fading(patch.release / 3.0, rate),
            cutoff: patch.cutoff * 2f32.powf((pitch - 60.0) / 24.0 + note.open),
            // Played softly, a note is darker too.
            sweep: patch.sweep * (0.35 + 0.65 * note.velocity),
            sweep_keeps: fading(patch.sweep_time, rate),
            settings: [[0.0; 3]; 2],
            states: [[[0.0; 2]; 2]; 2],
            gains: pans.map(|p| panned(p).map(|g| g * height)),
            now: 0.0,
        };
        voice.settings = voice.filter(rate);
        voice
    }

    fn filter(&self, rate: f32) -> [[f32; 3]; 2] {
        let hertz = (self.cutoff * self.sweep.exp2()).min(17_000.0);
        let g = (TAU / 2.0 * (hertz / rate).clamp(0.0005, 0.42)).tan();
        [low_pass(g, 2.0 - 1.9 * self.patch.ring), low_pass(g, 1.6)]
    }

    pub(super) fn let_go(&mut self) {
        self.held = 0;
    }

    /// Leaves in `release` (what is left after a block), if not sooner.
    pub(super) fn hurry(&mut self, release: f32) {
        (self.stage, self.release) = (Stage::LetGo, self.release.min(release));
    }

    pub(super) fn is_leaving(&self, release: f32) -> bool {
        self.stage == Stage::LetGo && self.release <= release
    }

    /// Adds its next block to `bus`; false once it is over.
    pub(super) fn render(&mut self, cycles: &Cycles, rate: f32, bus: &mut [[f32; BLOCK]; 2]) -> bool {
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
            Stage::Holding => {
                self.level = self.patch.sustain + (self.level - self.patch.sustain) * self.decay;
            }
            Stage::LetGo => self.level *= self.release,
        }
        // A last block down to silence.
        let over = self.level < GONE && self.stage != Stage::Rising;
        if over {
            self.level = 0.0;
        }
        self.wobble = (self.wobble + TAU * 5.3 * BLOCK as f32 / rate) % TAU;
        let bend = self.bend + self.patch.vibrato * self.wobble.sin();
        let bend = if bend == 0.0 { 1.0 } else { 2f32.powf(bend / 12.0) };
        self.bend = if self.held == 0 { self.bend } else { self.bend * self.bend_keeps + self.bend_by };
        let steps = self.steps.map(|s| (s * bend) as u32);

        self.sweep *= self.sweep_keeps;
        let before = self.settings;
        // Once down, the filter moves no more.
        if self.sweep != 0.0 {
            if self.sweep.abs() < 0.005 {
                self.sweep = 0.0;
            }
            self.settings = self.filter(rate);
        }

        // The third oscillator goes to both sides.
        let mut middle = [0.0; BLOCK];
        let third = self.patch.third.2;
        if third > 0.0 {
            let cycle = &cycles.0[self.cycles[2]];
            for v in &mut middle {
                *v = third * read(cycle, self.phases[2]);
                self.phases[2] = self.phases[2].wrapping_add(steps[2]);
            }
        }
        let sound = match (self.patch.spread > 0.0, self.patch.steep) {
            (true, true) => self.sides::<2, true>(cycles, &middle, steps, before),
            (true, false) => self.sides::<2, false>(cycles, &middle, steps, before),
            (false, true) => self.sides::<1, true>(cycles, &middle, steps, before),
            (false, false) => self.sides::<1, false>(cycles, &middle, steps, before),
        };
        let level_by = (self.level - self.now) / BLOCK as f32;
        let [left, right] = bus;
        for (side, sound) in sound.iter().enumerate().take(if self.patch.spread > 0.0 { 2 } else { 1 }) {
            let ([to_left, to_right], mut level) = (self.gains[side], self.now);
            for ((v, left), right) in sound.iter().zip(left.iter_mut()).zip(right.iter_mut()) {
                level += level_by;
                *left += v * level * to_left;
                *right += v * level * to_right;
            }
        }
        self.now = self.level;
        !over
    }

    /// The oscillators of one side or both, through the filter, whose settings
    /// go from `before` to what they are now.
    fn sides<const SIDES: usize, const STEEP: bool>(
        &mut self,
        cycles: &Cycles,
        middle: &[f32; BLOCK],
        steps: [u32; 3],
        before: [[f32; 3]; 2],
    ) -> [[f32; BLOCK]; 2] {
        let mut sound = [[0.0; BLOCK]; 2];
        let cycle: [&[f32; CYCLE + 1]; SIDES] = std::array::from_fn(|side| &cycles.0[self.cycles[side]]);
        let mut phases: [u32; SIDES] = std::array::from_fn(|side| self.phases[side]);
        let mut states: [[[f32; 2]; 2]; SIDES] = std::array::from_fn(|side| self.states[side]);
        let mut settings = before;
        let by: [[f32; 3]; 2] =
            std::array::from_fn(|n| std::array::from_fn(|k| (self.settings[n][k] - before[n][k]) / BLOCK as f32));
        for k in 0..BLOCK {
            (0..3).for_each(|s| settings[0][s] += by[0][s]);
            if STEEP {
                (0..3).for_each(|s| settings[1][s] += by[1][s]);
            }
            for side in 0..SIDES {
                let v = read(cycle[side], phases[side]) + middle[k];
                phases[side] = phases[side].wrapping_add(steps[side]);
                let v = run(&mut states[side][0], settings[0], v);
                sound[side][k] = if STEEP { run(&mut states[side][1], settings[1], v) } else { v };
            }
        }
        self.phases[..SIDES].copy_from_slice(&phases);
        self.states[..SIDES].copy_from_slice(&states);
        if self.patch.drive > 0.0 {
            for v in sound[..SIDES].iter_mut().flatten() {
                *v = soft(*v * self.patch.drive);
            }
        }
        sound
    }
}

/// A cycle at a phase, between two of its places.
fn read(cycle: &[f32; CYCLE + 1], phase: u32) -> f32 {
    let at = (phase >> FRACTION) as usize & (CYCLE - 1);
    let part = (phase & ((1 << FRACTION) - 1)) as f32 * (1.0 / (1u32 << FRACTION) as f32);
    cycle[at] + (cycle[at + 1] - cycle[at]) * part
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_harmonic_folds_back() {
        for rate in [22_050.0, 44_100.0, 48_000.0, 96_000.0] {
            // From the lowest note played to the highest.
            for pitch in 28..100 {
                let hertz = 440.0 * 2f32.powf((pitch as f32 - 69.0) / 12.0);
                let octave = Cycles::index(Wave::Sine, hertz);
                let top = harmonics(octave, rate) as f32 * hertz;
                assert!(top < rate / 2.0, "{hertz} Hz up to {top} at {rate}");
                assert!(top > 0.15 * rate.min(48_000.0) || hertz < 60.0, "{hertz} Hz is dull at {rate}: {top}");
            }
        }
    }
}
