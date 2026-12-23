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
            let place = |back: usize| if self.at >= back { self.at - back } else { self.at + length - back };
            let (near, far) = (place(back), place(back + 1));
            let heard: [f32; 2] = std::array::from_fn(|side| {
                let line = &self.lines[side];
                let (a, b) = (line[near], line[far]);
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
            self.at = if self.at + 1 == length { 0 } else { self.at + 1 };
        }
    }
}

/// What a `Veil` lets through, in hertz, and the seconds it takes to get there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Opening {
    pub(crate) from: f32,
    pub(crate) to: f32,
    pub(crate) seconds: f32,
}

/// Lower than this, nothing is heard.
pub(crate) const FLOOR: f32 = 22.0;
/// Lets everything through, untouched.
pub(crate) const WIDE_OPEN: Opening = Opening { from: 1.0, to: 60_000.0, seconds: 0.05 };

/// A filter for the lows and one for the highs (two poles each, no resonance)
/// that open and close smoothly.
pub(crate) struct Veil {
    rate: f32,
    from: f32,
    to: f32,
    highs: [[f32; 2]; 2],
    lows: [[f32; 2]; 2],
}

impl Veil {
    pub(crate) fn new(rate: f32, to: f32) -> Self {
        Self { rate, from: FLOOR, to, highs: [[0.0; 2]; 2], lows: [[0.0; 2]; 2] }
    }

    /// Forgets what still goes through.
    pub(crate) fn clear(&mut self) {
        (self.highs, self.lows) = ([[0.0; 2]; 2], [[0.0; 2]; 2]);
    }

    pub(crate) fn run(&mut self, sound: &mut Stereo, goal: Opening) {
        // Along octaves.
        let share = (BLOCK as f32 / (goal.seconds * self.rate)).min(1.0);
        self.from *= (goal.from / self.from).powf(share);
        self.to *= (goal.to / self.to).powf(share);
        let part = |hertz: f32| 1.0 - (-std::f32::consts::TAU * hertz / self.rate).exp();
        // The second pole only from where something can be heard.
        let lows_by = [part(self.from), part((self.from - FLOOR).max(0.0))];
        let high_by = if self.to < 0.45 * self.rate { part(self.to) } else { 1.0 };
        for (side, sound) in sound.iter_mut().enumerate() {
            for v in sound {
                let mut x = *v;
                for (state, by) in self.lows[side].iter_mut().zip(lows_by) {
                    *state = drop_faint(*state + (x - *state) * by);
                    x -= *state;
                }
                for state in &mut self.highs[side] {
                    *state = drop_faint(*state + (x - *state) * high_by);
                    x = *state;
                }
                *v = x;
            }
        }
    }
}

/// Seconds of sound the tape keeps.
const TAPE_SECONDS: f32 = 1.5;
/// Seconds to go from what plays to the tape, and at the ends of a slice; to
/// come back after a slice, after a stop.
const TAPE_CUTS: f32 = 0.002;
const TAPE_BACK: f32 = 0.004;
const TAPE_WAKES: f32 = 0.25;

#[derive(Clone, Copy)]
enum Reel {
    /// What plays goes through.
    Live,
    /// A slice of what was just heard, again and again.
    Again { from: usize, length: usize, played: usize, left: usize },
    /// It slows down until it stops: how far behind it is, in frames, its
    /// speed, and what it loses of it each frame.
    Stops { behind: f64, speed: f64, by: f64 },
}

/// What was just heard, kept, to be played again: in slices, or slower and
/// slower.
pub(crate) struct Tape {
    lines: [Vec<f32>; 2],
    at: usize,
    rate: f32,
    reel: Reel,
    /// The share of what plays, against the tape's, and how fast it comes back.
    live: f32,
    back: f32,
}

impl Tape {
    pub(crate) fn new(rate: f32) -> Self {
        let line = || vec![0.0; (TAPE_SECONDS * rate) as usize + 2 * BLOCK];
        Self { lines: [line(), line()], at: 0, rate, reel: Reel::Live, live: 1.0, back: TAPE_BACK }
    }

    pub(crate) fn clear(&mut self) {
        self.lines.iter_mut().for_each(|l| l.fill(0.0));
        (self.reel, self.live) = (Reel::Live, 1.0);
    }

    /// The last `seconds` heard, `times` more.
    pub(crate) fn again(&mut self, seconds: f32, times: usize) {
        if matches!(self.reel, Reel::Stops { .. }) {
            return;
        }
        let total = self.lines[0].len();
        let length = ((seconds * self.rate) as usize).clamp(BLOCK, total / 2);
        let from = (self.at + total - length) % total;
        self.reel = Reel::Again { from, length, played: 0, left: length * times };
        self.back = TAPE_BACK;
    }

    /// Slows down to a stop in `seconds`.
    pub(crate) fn stop(&mut self, seconds: f32) {
        let frames = (seconds.min(2.0 * TAPE_SECONDS - 0.2) * self.rate).max(1.0);
        self.reel = Reel::Stops { behind: 1.0, speed: 1.0, by: 1.0 / f64::from(frames) };
        self.back = TAPE_WAKES;
    }

    pub(crate) fn run(&mut self, sound: &mut Stereo) {
        let total = self.lines[0].len();
        let edge = TAPE_CUTS * self.rate;
        let [left, right] = sound;
        for (left, right) in left.iter_mut().zip(right) {
            let input = [*left, *right];
            self.lines.iter_mut().zip(input).for_each(|(line, v)| line[self.at] = v);
            let taped = match &mut self.reel {
                Reel::Live => None,
                Reel::Again { from, length, played, left } => {
                    let place = *played % *length;
                    let at = (*from + place) % total;
                    let near = place.min(*length - 1 - place) as f32;
                    let height = (near / edge).min(1.0);
                    (*played, *left) = (*played + 1, *left - 1);
                    let v = [self.lines[0][at] * height, self.lines[1][at] * height];
                    if *left == 0 {
                        self.reel = Reel::Live;
                    }
                    Some(v)
                }
                Reel::Stops { behind, speed, by } => {
                    let back = *behind as usize;
                    let part = (*behind - back as f64) as f32;
                    let place = |back: usize| (self.at + 2 * total - back) % total;
                    let (near, far) = (place(back), place(back + 1));
                    let height = (3.0 * *speed as f32).min(1.0);
                    let v = [0, 1].map(|s| {
                        let line = &self.lines[s];
                        (line[near] + (line[far] - line[near]) * part) * height
                    });
                    *behind += 1.0 - *speed;
                    *speed -= *by;
                    if *speed <= 0.0 {
                        self.reel = Reel::Live;
                    }
                    Some(v)
                }
            };
            let by = |seconds: f32| 1.0 / (seconds * self.rate);
            self.live = match taped {
                Some(_) => (self.live - by(TAPE_CUTS)).max(0.0),
                None => (self.live + by(self.back)).min(1.0),
            };
            let taped = taped.unwrap_or_default();
            *left = input[0] * self.live + taped[0] * (1.0 - self.live);
            *right = input[1] * self.live + taped[1] * (1.0 - self.live);
            self.at = if self.at + 1 == total { 0 } else { self.at + 1 };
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

    /// A sine, block after block, through what `run` does.
    fn heard(frames: usize, mut run: impl FnMut(usize, &mut Stereo)) -> Vec<f32> {
        let mut heard = Vec::new();
        for k in 0..frames / BLOCK {
            let place = |n: usize| 0.5 * ((k * BLOCK + n) as f32 * 0.05).sin();
            let mut sound = [std::array::from_fn(place); 2];
            run(k, &mut sound);
            heard.extend(sound[0]);
        }
        heard
    }

    #[test]
    fn the_tape_lets_through_repeats_and_stops_without_a_click() {
        let steepest = |s: &[f32]| s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        let mut tape = Tape::new(RATE);
        let through = heard(48_000, |_, s| tape.run(s));
        assert_eq!(through, heard(48_000, |_, _| {}));
        for stops in [false, true] {
            let mut tape = Tape::new(RATE);
            let played = heard(2 * 48_000, |k, s| {
                match k {
                    500 if stops => tape.stop(1.0),
                    500 => tape.again(0.05, 4),
                    _ => {}
                }
                tape.run(s);
            });
            assert!(steepest(&played) < 1.6 * steepest(&through), "a click, stopping: {stops}");
            assert_eq!(played.last(), heard(2 * 48_000, |_, _| {}).last(), "live again");
            if stops {
                // Lower and lower, then silence, then it comes back.
                let crossings = |s: &[f32]| s.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
                let (first, late) = (&played[16_000..24_000], &played[44_000..52_000]);
                assert!(2 * crossings(late) < crossings(first), "{} then {}", crossings(first), crossings(late));
                assert!(played[63_600..63_900].iter().all(|v| v.abs() < 0.02), "it stopped");
            }
        }
    }

    #[test]
    fn a_veil_takes_the_lows_and_the_highs() {
        // The sine is at 380 Hz.
        let loud = |from, to| {
            let mut veil = Veil::new(RATE, 18_000.0);
            let sound = heard(48_000, |_, s| veil.run(s, Opening { from, to, seconds: 0.01 }));
            sound[24_000..].iter().fold(0.0f32, |m, v| m.max(v.abs()))
        };
        assert!(loud(WIDE_OPEN.from, WIDE_OPEN.to) > 0.4995);
        assert!(loud(FLOOR, 18_000.0) > 0.47);
        assert!(loud(3000.0, 18_000.0) < 0.05 && loud(FLOOR, 60.0) < 0.05);
    }
}
