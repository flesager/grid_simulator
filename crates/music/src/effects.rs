// SPDX-License-Identifier: GPL-3.0-or-later
//! What the layers go through together: a hall, an echo in time with the
//! music, and a limiter, so that whatever plays at once stays under the
//! ceiling.

use crate::synth::BLOCK;

/// Left and right, over a block.
pub(crate) type Stereo = [[f32; BLOCK]; 2];

/// Adding then taking away this rounds the faintest sounds to silence: numbers
/// too small to be normal ones would slow the processor down.
const FAINT: f32 = 1e-15;

fn drop_faint(v: f32) -> f32 {
    v + FAINT - FAINT
}

/// A delay line.
struct Line {
    samples: Vec<f32>,
    at: usize,
}

impl Line {
    fn new(length: usize) -> Self {
        Self { samples: vec![0.0; length.max(1)], at: 0 }
    }

    /// Takes a sample in, gives the oldest one out.
    fn swap(&mut self, v: f32) -> f32 {
        let old = std::mem::replace(&mut self.samples[self.at], v);
        self.at += 1;
        if self.at == self.samples.len() {
            self.at = 0;
        }
        old
    }

    fn clear(&mut self) {
        self.samples.fill(0.0);
    }

    fn oldest(&self) -> f32 {
        self.samples[self.at]
    }
}

/// The lines of the hall, in seconds: unrelated lengths, so that no echo of
/// one falls on another's.
const HALL_LINES: [f32; 8] = [0.0297, 0.0371, 0.0453, 0.0533, 0.0617, 0.0729, 0.0813, 0.0929];
/// Those that blur what comes in, by side.
const HALL_BLUR: [[f32; 2]; 2] = [[0.0051, 0.0127], [0.0061, 0.0113]];

/// A hall: eight lines feeding one another, the highs dying first.
pub(crate) struct Hall {
    before: [Line; 2],
    blur: [[Line; 2]; 2],
    lines: [Line; 8],
    dull: [f32; 8],
    dullness: f32,
    keep: [f32; 8],
}

impl Hall {
    /// A hall where a sound takes `seconds` to die out.
    pub(crate) fn new(rate: f32, seconds: f32) -> Self {
        let line = |s: f32| Line::new((s * rate) as usize);
        Self {
            before: [line(0.018), line(0.023)],
            blur: HALL_BLUR.map(|side| side.map(line)),
            lines: HALL_LINES.map(line),
            dull: [0.0; 8],
            dullness: (-std::f32::consts::TAU * 3800.0 / rate).exp(),
            keep: HALL_LINES.map(|s| 10f32.powf(-3.0 * s / seconds)),
        }
    }

    /// Forgets what still rings.
    pub(crate) fn clear(&mut self) {
        let lines = self.before.iter_mut().chain(self.blur.iter_mut().flatten()).chain(&mut self.lines);
        lines.for_each(Line::clear);
        self.dull = [0.0; 8];
    }

    /// Adds the hall's answer to `input` to `out`.
    pub(crate) fn run(&mut self, input: &Stereo, out: &mut Stereo) {
        for k in 0..BLOCK {
            let mut sides = [input[0][k], input[1][k]];
            for (side, v) in sides.iter_mut().enumerate() {
                *v = self.before[side].swap(*v);
                for line in &mut self.blur[side] {
                    let old = line.oldest();
                    let fed = *v + 0.6 * old;
                    line.swap(drop_faint(fed));
                    *v = old - 0.6 * fed;
                }
            }
            let mut heard = [0.0; 8];
            for (n, heard) in heard.iter_mut().enumerate() {
                let v = self.lines[n].oldest();
                self.dull[n] = drop_faint(v + (self.dull[n] - v) * self.dullness);
                *heard = self.dull[n] * self.keep[n];
            }
            // Each line gets all the others' sound: the energy is kept.
            let shared = heard.iter().sum::<f32>() * 0.25;
            for (n, line) in self.lines.iter_mut().enumerate() {
                line.swap(heard[n] - shared + sides[n % 2] * 0.35);
            }
            out[0][k] += heard[0] - heard[2] + heard[4] - heard[6];
            out[1][k] += heard[1] - heard[3] + heard[5] - heard[7];
        }
    }
}

/// The longest echo, in seconds.
const LONGEST_ECHO: f32 = 1.2;

/// An echo that goes from side to side, a little duller each time.
pub(crate) struct Echo {
    lines: [Vec<f32>; 2],
    at: usize,
    rate: f32,
    /// How far back it reads, in frames: it slides to a new tempo.
    delay: f32,
    dull: [f32; 2],
}

impl Echo {
    pub(crate) fn new(rate: f32) -> Self {
        let line = || vec![0.0; (LONGEST_ECHO * rate) as usize + 2 * BLOCK];
        Self { lines: [line(), line()], at: 0, rate, delay: 0.5 * rate, dull: [0.0; 2] }
    }

    /// Forgets what still comes back.
    pub(crate) fn clear(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill(0.0));
        self.dull = [0.0; 2];
    }

    /// Adds to `out` the echoes of `input`, `seconds` apart, `feedback` times
    /// as loud each time.
    pub(crate) fn run(&mut self, input: &Stereo, out: &mut Stereo, seconds: f32, feedback: f32) {
        let goal = (seconds.min(LONGEST_ECHO) * self.rate).max(BLOCK as f32 + 2.0);
        let delay_by = (goal - self.delay) * 0.002 / BLOCK as f32;
        let length = self.lines[0].len();
        for k in 0..BLOCK {
            self.delay += delay_by;
            let back = self.delay as usize;
            let part = self.delay - back as f32;
            let read = |line: &[f32], back: usize| line[(self.at + length - back) % length];
            let heard: [f32; 2] = std::array::from_fn(|side| {
                let line = &self.lines[side];
                let (a, b) = (read(line, back), read(line, back + 1));
                a + (b - a) * part
            });
            for (side, &v) in heard.iter().enumerate() {
                self.dull[side] = drop_faint(self.dull[side] + (v - self.dull[side]) * 0.35);
                out[side][k] += self.dull[side];
            }
            // What was heard on one side comes back on the other; new sounds
            // start on the left.
            self.lines[0][self.at] = (input[0][k] + input[1][k]) * 0.7 + self.dull[1] * feedback;
            self.lines[1][self.at] = self.dull[0] * feedback;
            self.at = (self.at + 1) % length;
        }
    }
}

/// A low-pass filter (two poles, no resonance) that opens and closes
/// smoothly, and takes away what is too low to be heard.
pub(crate) struct Veil {
    rate: f32,
    cutoff: f32,
    states: [[f32; 2]; 2],
    slow: [f32; 2],
}

impl Veil {
    pub(crate) fn new(rate: f32, cutoff: f32) -> Self {
        Self { rate, cutoff, states: [[0.0; 2]; 2], slow: [0.0; 2] }
    }

    /// Forgets what still goes through.
    pub(crate) fn clear(&mut self) {
        (self.states, self.slow) = ([[0.0; 2]; 2], [0.0; 2]);
    }

    pub(crate) fn run(&mut self, sound: &mut Stereo, cutoff: f32) {
        // Along octaves, in about a fifth of a second.
        self.cutoff *= (cutoff / self.cutoff).powf((BLOCK as f32 / (0.2 * self.rate)).min(1.0));
        let by = 1.0 - (-std::f32::consts::TAU * self.cutoff.min(0.45 * self.rate) / self.rate).exp();
        let slow_by = std::f32::consts::TAU * 22.0 / self.rate;
        for (side, sound) in sound.iter_mut().enumerate() {
            for v in sound {
                self.slow[side] = drop_faint(self.slow[side] + (*v - self.slow[side]) * slow_by);
                let mut x = *v - self.slow[side];
                for state in &mut self.states[side] {
                    *state = drop_faint(*state + (x - *state) * by);
                    x = *state;
                }
                *v = x;
            }
        }
    }
}

/// Blocks the limiter hears ahead of what it lets out: about 3 ms.
const AHEAD: usize = 4;

/// Holds everything under a ceiling, by turning the sound down smoothly just
/// before it would go over.
pub(crate) struct Limiter {
    ceiling: f32,
    /// The blocks that wait, and what each asks the gain to be under. The
    /// first is the next to go out.
    waiting: [Stereo; AHEAD],
    needs: [f32; AHEAD],
    gain: f32,
    release: f32,
}

impl Limiter {
    pub(crate) fn new(rate: f32, ceiling: f32) -> Self {
        let release = 1.0 - (-(BLOCK as f32) / (0.35 * rate)).exp();
        Self { ceiling, waiting: [[[0.0; BLOCK]; 2]; AHEAD], needs: [1.0; AHEAD], gain: 1.0, release }
    }

    /// Forgets the blocks that wait.
    pub(crate) fn clear(&mut self) {
        (self.waiting, self.needs, self.gain) = ([[[0.0; BLOCK]; 2]; AHEAD], [1.0; AHEAD], 1.0);
    }

    /// Takes a block in, and gives one that waited out in its place.
    pub(crate) fn run(&mut self, sound: &mut Stereo) {
        let peak = sound.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
        let out = self.waiting[0];
        self.waiting.rotate_left(1);
        self.waiting[AHEAD - 1] = *sound;
        let need = self.needs[0];
        self.needs.rotate_left(1);
        self.needs[AHEAD - 1] = if peak > self.ceiling { self.ceiling / peak } else { 1.0 };
        // Up slowly; down in time for each block that waits.
        let mut goal = (self.gain + (1.0 - self.gain) * self.release).min(need);
        for (k, &need) in self.needs.iter().enumerate() {
            if need < self.gain {
                goal = goal.min(self.gain + (need - self.gain) / (k + 1) as f32);
            } else {
                goal = goal.min(need);
            }
        }
        let by = (goal - self.gain) / BLOCK as f32;
        for (side, out) in out.iter().enumerate() {
            for (k, v) in out.iter().enumerate() {
                sound[side][k] = v * (self.gain + by * (k + 1) as f32);
            }
        }
        self.gain = goal;
    }

    /// How much it turns the sound down now: 1, not at all.
    pub(crate) fn gain(&self) -> f32 {
        self.gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    const RATE: f32 = 48000.0;

    #[test]
    fn the_limiter_holds_the_ceiling_whatever_comes() {
        let mut rng = Rng::new(3);
        let mut limiter = Limiter::new(RATE, 0.8);
        for k in 0..20_000 {
            // Bursts of any height, silences between.
            let height = if k % 7 < 3 { 0.0 } else { 10.0 * rng.unit() };
            let mut sound = [[0.0; BLOCK]; 2].map(|side: [f32; BLOCK]| side.map(|_| height * rng.around()));
            limiter.run(&mut sound);
            assert!(sound.iter().flatten().all(|v| v.abs() <= 0.8001), "block {k}");
        }
    }

    #[test]
    fn the_limiter_leaves_what_is_quiet_alone() {
        let mut limiter = Limiter::new(RATE, 0.8);
        let mut sound = [[0.5; BLOCK]; 2];
        for _ in 0..=AHEAD {
            sound = [[0.5; BLOCK]; 2];
            limiter.run(&mut sound);
        }
        assert_eq!(sound, [[0.5; BLOCK]; 2]);
    }

    #[test]
    fn the_hall_and_the_echo_die_out_to_silence() {
        let (mut hall, mut echo) = (Hall::new(RATE, 2.5), Echo::new(RATE));
        let mut loudest = 0.0f32;
        for k in 0..(20.0 * RATE) as usize / BLOCK {
            let input = [[if k < 100 { 0.5 } else { 0.0 }; BLOCK]; 2];
            let mut out = [[0.0; BLOCK]; 2];
            hall.run(&input, &mut out);
            echo.run(&input, &mut out, 0.5, 0.4);
            let peak = out.iter().flatten().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak < 6.0);
            loudest = if k as f32 * BLOCK as f32 > 19.0 * RATE { loudest.max(peak) } else { 0.0 };
        }
        assert!(loudest < 1e-5, "{loudest} after 19 s");
    }
}
