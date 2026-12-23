// SPDX-License-Identifier: GPL-3.0-or-later
//! Rhythms and melodies drawn from a seed: short motifs, which the music
//! brings back changed rather than drawing new notes for ever, and what makes
//! up a boss's own music.

use crate::harmony::{BOSS_SCALES, Key, PHRASE, Scale, phrase};
use crate::rng::Rng;

/// Sixteenths in a bar.
pub(crate) const SIXTEENTHS: usize = 16;

/// `hits` hits spread as evenly as can be over the sixteenths of a bar
/// (Euclid's rhythm), starting `turn` sixteenths later. Bit `k` is sixteenth `k`.
pub(crate) fn even_rhythm(hits: usize, turn: usize) -> u16 {
    let hits = hits.min(SIXTEENTHS);
    let mut bits = 0u16;
    for h in 0..hits {
        bits |= 1 << ((h * SIXTEENTHS).div_ceil(hits) % SIXTEENTHS);
    }
    bits.rotate_left(turn as u32 % 16)
}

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

/// How many voices a boss's theme can be sung by.
pub(crate) const LEADS: usize = 3;

/// The bosses' drums, by sixteenth: groups of three and two, never plain fours.
const BOSS_DRUMS: [u16; 5] =
    [0b0001_0000_1001_0001, 0b0001_0100_0100_1001, 0b0000_0100_1001_0001, 0b0100_0100_0010_1001, 0b0001_0001_0100_0101];

/// A boss's own music.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BossTheme {
    pub(crate) scale: Scale,
    pub(crate) theme: Motif,
    pub(crate) answer: Motif,
    pub(crate) chords: [i32; PHRASE],
    /// Its drum, by sixteenth.
    pub(crate) drum: u16,
    /// The voice that sings it, below `LEADS`.
    pub(crate) lead: usize,
}

impl BossTheme {
    /// The music of the boss met in this place. Scale, drum and voice are dealt
    /// in turn, not drawn: four, five and three of them, which come back
    /// together only after sixty bosses, and even two of them only after
    /// twelve. Its melodies and chords are drawn from its number.
    pub(crate) fn new(number: u32) -> Self {
        let turn = number as usize;
        let scale = BOSS_SCALES[turn % BOSS_SCALES.len()];
        let mut rng = Rng::new(u64::from(number));
        Self {
            scale,
            theme: Motif::new(5 + rng.below(3), 2, &mut rng),
            answer: Motif::new(4 + rng.below(3), 2, &mut rng),
            chords: phrase(&Key { root: 36, scale }, &mut rng),
            drum: BOSS_DRUMS[turn % BOSS_DRUMS.len()],
            lead: turn % LEADS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn even_rhythms_have_their_hits_spread() {
        assert_eq!(even_rhythm(4, 0), 0b0001_0001_0001_0001);
        assert_eq!(even_rhythm(0, 3), 0);
        for hits in 0..=16 {
            for turn in 0..16 {
                assert_eq!(even_rhythm(hits, turn).count_ones() as usize, hits);
            }
        }
    }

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
            [a.scale == b.scale, a.drum == b.drum, a.lead == b.lead].into_iter().filter(|&same| same).count()
        };
        for (k, boss) in bosses.iter().enumerate() {
            assert_eq!(*boss, BossTheme::new(k as u32 + 1), "the same each time");
            for (n, other) in bosses[..k].iter().enumerate() {
                let most = if n + 1 == k { 0 } else { 1 };
                assert!(shared(boss, other) <= most, "bosses {} and {} sound alike", n + 1, k + 1);
                assert!(boss.theme != other.theme, "bosses {} and {} sing the same", n + 1, k + 1);
            }
        }
    }
}
