// SPDX-License-Identifier: GPL-3.0-or-later
//! Rhythms as they are written in `style.rs`: a character a sixteenth, how
//! hard it is hit (`X` an accent, `x`, `o`, `-` a ghost, `.` nothing), one bar
//! or several that come back in turn. And the lines of notes that follow them.

use crate::rng::Rng;
use crate::theme::SIXTEENTHS;

/// How hard a pattern hits at a sixteenth of a bar, from 0 (it does not) to 1.
pub(crate) fn hit(pattern: &str, bar: usize, at: usize) -> f32 {
    let bytes = pattern.as_bytes();
    if bytes.is_empty() {
        return 0.0;
    }
    match bytes[(bar * SIXTEENTHS + at) % bytes.len()] {
        b'X' => 1.0,
        b'x' => 0.72,
        b'o' => 0.46,
        b'-' => 0.24,
        _ => 0.0,
    }
}

/// What the drums play: a pattern each, empty for none.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Beat {
    pub(crate) kick: &'static str,
    pub(crate) snare: &'static str,
    pub(crate) clap: &'static str,
    pub(crate) hat: &'static str,
    pub(crate) open: &'static str,
    pub(crate) ride: &'static str,
    pub(crate) shaker: &'static str,
    pub(crate) rim: &'static str,
    pub(crate) tom: &'static str,
}

/// No drum at all.
pub(crate) const REST: Beat =
    Beat { kick: "", snare: "", clap: "", hat: "", open: "", ride: "", shaker: "", rim: "", tom: "" };

/// A line of notes that repeats, out of which a `Sequence` is drawn.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    /// Its rhythms, one of which plays.
    pub(crate) gates: &'static [&'static str],
    /// Its notes, by sixteenth, in steps of the scale above the chord's root
    /// (7: an octave), one of which plays.
    pub(crate) steps: &'static [&'static [i32]],
    /// Notes that take the place of others, and the chance of each to be so.
    pub(crate) strays: (&'static [i32], f32),
    /// How long each is held, in sixteenths.
    pub(crate) length: f32,
    /// The chance that a note slides from the one before.
    pub(crate) slides: f32,
}

/// No line.
pub(crate) const SILENT: Line = Line { gates: &[""], steps: &[&[0]], strays: (&[0], 0.0), length: 1.0, slides: 0.0 };

/// A line as it plays for a while.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sequence {
    gate: &'static str,
    steps: [i32; SIXTEENTHS],
    slides: u16,
    length: f32,
}

/// A note of a sequence.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Step {
    pub(crate) step: i32,
    pub(crate) velocity: f32,
    /// In sixteenths.
    pub(crate) length: f32,
    /// The step it slides from.
    pub(crate) from: Option<i32>,
}

impl Sequence {
    pub(crate) const NONE: Self = Self { gate: "", steps: [0; SIXTEENTHS], slides: 0, length: 1.0 };

    pub(crate) fn draw(line: &Line, rng: &mut Rng) -> Self {
        let steps = rng.pick(line.steps);
        let mut sequence = Self {
            gate: rng.pick(line.gates),
            steps: std::array::from_fn(|k| steps[k % steps.len()]),
            slides: 0,
            length: line.length,
        };
        for k in 0..SIXTEENTHS {
            if rng.chance(line.strays.1) {
                sequence.steps[k] = rng.pick(line.strays.0);
            }
            sequence.slides |= u16::from(rng.chance(line.slides)) << k;
        }
        sequence
    }

    /// The same, but for a note or two.
    pub(crate) fn change(&mut self, line: &Line, rng: &mut Rng) {
        for _ in 0..2 {
            // The first note stays: the ear hangs on to it.
            self.steps[1 + rng.below(SIXTEENTHS - 1)] = rng.pick(line.strays.0);
        }
    }

    /// The same notes, on the rhythm of another line.
    pub(crate) fn with_gate_of(self, line: &Line, rng: &mut Rng) -> Self {
        Self { gate: rng.pick(line.gates), length: line.length, ..self }
    }

    pub(crate) fn is_silent(&self) -> bool {
        self.gate.is_empty()
    }

    /// The note that starts at a sixteenth of a bar.
    pub(crate) fn at(&self, bar: usize, at: usize) -> Option<Step> {
        let velocity = hit(self.gate, bar, at);
        if velocity == 0.0 {
            return None;
        }
        let slides = self.slides >> at & 1 == 1 && at > 0;
        let from = slides.then(|| self.steps[at - 1]).filter(|&s| s != self.steps[at]);
        // Tied to the next, a note that slides rings longer.
        let length = if slides { self.length.max(1.6) } else { self.length };
        Some(Step { step: self.steps[at], velocity, length, from })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_are_read_bar_after_bar() {
        let heard: Vec<f32> = (0..3).map(|bar| hit("X...............o...............", bar, 0)).collect();
        assert_eq!(heard, [1.0, 0.46, 1.0]);
        assert_eq!(hit("", 3, 4), 0.0);
    }

    #[test]
    fn a_sequence_changes_little_by_little() {
        let line = Line {
            gates: &["XXXXXXXXXXXXXXXX"],
            steps: &[&[0, 2, 4, 7]],
            strays: (&[9], 0.0),
            length: 0.8,
            slides: 0.0,
        };
        let mut rng = Rng::new(1);
        let mut sequence = Sequence::draw(&line, &mut rng);
        let notes = |s: &Sequence| (0..16).map(|at| s.at(0, at).unwrap().step).collect::<Vec<_>>();
        let before = notes(&sequence);
        assert_eq!(before[..5], [0, 2, 4, 7, 0]);
        sequence.change(&line, &mut rng);
        let changed = before.iter().zip(notes(&sequence)).filter(|(a, b)| *a != b).count();
        assert!((1..=2).contains(&changed), "{changed} notes changed");
    }
}
