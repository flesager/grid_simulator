// SPDX-License-Identifier: GPL-3.0-or-later
//! Rhythms and melodies drawn from a seed: short motifs, which the music
//! brings back changed rather than drawing new notes for ever, and what makes
//! up a boss's own music.

use crate::harmony::{BOSS_SCALES, Key, PHRASE, Scale, phrase};
use crate::rng::Rng;

/// Sixteenths in a bar.
pub(crate) const SIXTEENTHS: usize = 16;

/// Notes in a motif at most.
pub(crate) const MOTIF_NOTES: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct MotifNote {
    /// When it starts, in sixteenths from the motif's start.
    pub(crate) at: usize,
    /// How long it lasts, in sixteenths.
    pub(crate) length: usize,
    /// Steps of the scale above the motif's first note.
    pub(crate) step: i32,
}

/// A short melody over two bars.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Motif {
    notes: [MotifNote; MOTIF_NOTES],
    count: usize,
}

impl Motif {
    /// A motif of `count` notes that start on multiples of `grid` sixteenths,
    /// the last one resting on the second bar.
    pub(crate) fn new(count: usize, grid: usize, rng: &mut Rng) -> Self {
        let count = count.clamp(2, MOTIF_NOTES);
        let places = 2 * SIXTEENTHS / grid;
        // The last quarter stays free, for the last note to ring.
        let usable = (places * 3 / 4).max(count);
        let mut chosen = [false; 2 * SIXTEENTHS];
        chosen[0] = true;
        let mut left = count - 1;
        while left > 0 {
            let place = 1 + rng.below(usable - 1);
            // On a beat rather than off.
            let on_beat = (place * grid).is_multiple_of(4);
            if !chosen[place] && rng.chance(if on_beat { 0.9 } else { 0.4 }) {
                chosen[place] = true;
                left -= 1;
            }
        }
        let mut motif = Self { notes: [MotifNote::default(); MOTIF_NOTES], count };
        let mut step: i32 = 0;
        let mut at = (0..usable).filter(|&p| chosen[p]).map(|p| p * grid);
        for k in 0..count {
            motif.notes[k].at = at.next().expect("as many places as notes");
            motif.notes[k].step = step;
            // By steps more than by leaps, and never far from the start.
            let mut by = rng.pick(&[1, 1, 1, 2, 2, 3, 4]);
            if rng.chance(0.5 + 0.12 * step as f32) {
                by = -by;
            }
            step = (step + by).clamp(-4, 5);
        }
        for k in 0..count {
            let end = if k + 1 < count { motif.notes[k + 1].at } else { 2 * SIXTEENTHS };
            motif.notes[k].length = end - motif.notes[k].at;
        }
        motif
    }

    pub(crate) fn notes(&self) -> &[MotifNote] {
        &self.notes[..self.count]
    }

    /// The same rhythm, ending otherwise.
    pub(crate) fn with_another_end(mut self, rng: &mut Rng) -> Self {
        for k in self.count.saturating_sub(2)..self.count {
            self.notes[k].step += rng.pick(&[-2, -1, 1, 2]);
        }
        self
    }
}

/// How many voices a boss's theme can be sung by, and how many beats a style
/// has for them.
pub(crate) const VOICES: usize = 3;
pub(crate) const BOSS_BEATS: usize = 5;

/// The notes a riff is made of, in steps of its scale: the root most of all.
const RIFF_NOTES: [i32; 12] = [0, 0, 0, 0, 1, 2, 3, 4, 4, 7, 7, 8];

/// A boss's own music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BossTheme {
    pub(crate) scale: Scale,
    pub(crate) theme: Motif,
    pub(crate) answer: Motif,
    pub(crate) chords: [i32; PHRASE],
    /// Its riff, by sixteenth.
    pub(crate) riff: [i32; SIXTEENTHS],
    /// Which of the style's beats is its own, below `BOSS_BEATS`: its drums,
    /// and the rhythm of its riff.
    pub(crate) beat: usize,
    /// The voice that sings it, below `VOICES`.
    pub(crate) voice: usize,
}

impl BossTheme {
    /// The music of the boss met in this place. Scale, beat and voice are dealt
    /// in turn, not drawn: four, five and three of them, which come back
    /// together only after sixty bosses, and even two of them only after
    /// twelve. Its melodies, riff and chords are drawn from its number.
    pub(crate) fn new(number: u32) -> Self {
        let turn = number as usize;
        let scale = BOSS_SCALES[turn % BOSS_SCALES.len()];
        let mut rng = Rng::new(u64::from(number));
        // Two beats that come back, the second one ending otherwise.
        let mut riff = [0; SIXTEENTHS];
        for k in 1..SIXTEENTHS {
            riff[k] = if (8..12).contains(&k) { riff[k - 8] } else { rng.pick(&RIFF_NOTES) };
        }
        Self {
            scale,
            theme: Motif::new(5 + rng.below(3), 2, &mut rng),
            answer: Motif::new(4 + rng.below(3), 2, &mut rng),
            chords: phrase(&Key { root: 36, scale }, &mut rng),
            riff,
            beat: turn % BOSS_BEATS,
            voice: turn % VOICES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motifs_go_forward_and_end_within_two_bars() {
        for seed in 0..500 {
            let mut rng = Rng::new(seed);
            let count = 2 + rng.below(MOTIF_NOTES - 1);
            let motif = Motif::new(count, 2, &mut rng);
            assert_eq!(motif.notes().len(), count);
            assert!(motif.notes().windows(2).all(|w| w[0].at + w[0].length == w[1].at), "{motif:?}");
            let last = motif.notes()[count - 1];
            assert_eq!(last.at + last.length, 32);
            assert!(last.length >= 8, "it rings: {motif:?}");
        }
    }

    #[test]
    fn ten_bosses_in_a_row_are_told_apart_by_ear() {
        let bosses: Vec<BossTheme> = (1..=10).map(BossTheme::new).collect();
        let shared = |a: &BossTheme, b: &BossTheme| {
            [a.scale == b.scale, a.beat == b.beat, a.voice == b.voice].into_iter().filter(|&same| same).count()
        };
        for (k, boss) in bosses.iter().enumerate() {
            assert_eq!(*boss, BossTheme::new(k as u32 + 1), "the same each time");
            for (n, other) in bosses[..k].iter().enumerate() {
                let most = if n + 1 == k { 0 } else { 1 };
                assert!(shared(boss, other) <= most, "bosses {} and {} sound alike", n + 1, k + 1);
                let same = boss.theme == other.theme || boss.riff == other.riff;
                assert!(!same, "bosses {} and {} play the same", n + 1, k + 1);
            }
        }
    }
}
