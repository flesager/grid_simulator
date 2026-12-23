// SPDX-License-Identifier: GPL-3.0-or-later
//! Scales, chords and the way from one chord to the next. Pitches are MIDI
//! numbers (60: middle C, 12 an octave); a "step" is a degree of the scale
//! counted from its root, any octave: 7 is the root an octave up.

use crate::rng::Rng;

/// Seven notes, in semitones above the root.
pub(crate) type Scale = [i32; 7];

pub(crate) const IONIAN: Scale = [0, 2, 4, 5, 7, 9, 11];
pub(crate) const LYDIAN: Scale = [0, 2, 4, 6, 7, 9, 11];
pub(crate) const MIXOLYDIAN: Scale = [0, 2, 4, 5, 7, 9, 10];
pub(crate) const DORIAN: Scale = [0, 2, 3, 5, 7, 9, 10];
pub(crate) const AEOLIAN: Scale = [0, 2, 3, 5, 7, 8, 10];
const PHRYGIAN: Scale = [0, 1, 3, 5, 7, 8, 10];
const HARMONIC_MINOR: Scale = [0, 2, 3, 5, 7, 8, 11];
const PHRYGIAN_MAJOR: Scale = [0, 1, 4, 5, 7, 8, 10];
const DOUBLE_MINOR: Scale = [0, 2, 3, 6, 7, 8, 11];

/// The scales of the calm, by level: open and gentle.
pub(crate) const CALM_SCALES: [Scale; 5] = [LYDIAN, DORIAN, MIXOLYDIAN, AEOLIAN, IONIAN];
/// The scales a boss's theme is drawn from: narrow steps, leading notes.
pub(crate) const BOSS_SCALES: [Scale; 4] = [PHRYGIAN, HARMONIC_MINOR, PHRYGIAN_MAJOR, DOUBLE_MINOR];

/// A key: its lowest root, and its scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Key {
    pub(crate) root: i32,
    pub(crate) scale: Scale,
}

impl Key {
    /// The pitch of a step of the scale.
    pub(crate) fn pitch(&self, step: i32) -> i32 {
        self.root + 12 * step.div_euclid(7) + self.scale[step.rem_euclid(7) as usize]
    }

    /// Whether the chord on this degree has a perfect fifth: the others sound
    /// unfinished.
    pub(crate) fn is_stable(&self, degree: i32) -> bool {
        let third = self.pitch(degree + 2) - self.pitch(degree);
        self.pitch(degree + 4) - self.pitch(degree) == 7 && (third == 3 || third == 4)
    }

    /// The step nearest to `pitch` among those `keep` takes.
    fn nearest(&self, pitch: i32, keep: impl Fn(i32) -> bool) -> i32 {
        let around = (pitch - self.root).div_euclid(12) * 7;
        let far = |s: &i32| (self.pitch(*s) - pitch).abs();
        (around - 8..around + 16).filter(|&s| keep(s)).min_by_key(far).unwrap_or(around)
    }

    /// The step of the chord on `degree` (root, third or fifth) nearest to
    /// `pitch`.
    pub(crate) fn chord_step(&self, degree: i32, pitch: i32) -> i32 {
        self.nearest(pitch, |s| matches!((s - degree).rem_euclid(7), 0 | 2 | 4))
    }

    /// The `k`th note of the chord on `degree`, counted up from the one
    /// nearest to `pitch`.
    pub(crate) fn chord_pitch(&self, degree: i32, pitch: i32, k: i32) -> i32 {
        let first = self.chord_step(degree, pitch);
        // Root, third, fifth, root: steps 2, 2, 3 apart.
        let within = (first - degree).rem_euclid(7) / 2 + k;
        let base = first - (first - degree).rem_euclid(7);
        self.pitch(base + 7 * within.div_euclid(3) + 2 * within.rem_euclid(3))
    }

    /// A step moved, if it must, to the nearest one of the chord.
    pub(crate) fn onto_chord(&self, degree: i32, step: i32) -> i32 {
        self.chord_step(degree, self.pitch(step))
    }
}

/// Notes of a sustained chord.
pub(crate) const VOICES: usize = 4;

/// A sustained chord whose voices move as little as they can from one chord
/// to the next.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Voicing {
    pub(crate) pitches: [i32; VOICES],
}

/// Where the voices like to be, and how far from there they may go.
const VOICES_AROUND: [i32; VOICES] = [53, 58, 63, 67];
const VOICES_WITHIN: i32 = 9;

impl Voicing {
    pub(crate) fn new() -> Self {
        Self { pitches: VOICES_AROUND }
    }

    /// Moves to the chord on `degree`, with one note more when it blends in.
    pub(crate) fn move_to(&mut self, key: &Key, degree: i32, rich: bool) {
        let mut steps = [degree, degree + 2, degree + 4, degree];
        // The ninth, or the seventh: whichever rubs no note of the chord.
        let rubs =
            |step: i32| steps[..3].iter().any(|&s| matches!((key.pitch(step) - key.pitch(s)).rem_euclid(12), 1 | 11));
        if let Some(more) = [degree + 1, degree + 6].into_iter().find(|&s| rich && !rubs(s)) {
            steps[3] = more;
        }
        let mut left = steps.map(Some);
        let mut taken = [0; VOICES];
        for v in 0..VOICES {
            let mut best: Option<(i32, usize, i32)> = None;
            for (n, step) in left.iter().enumerate() {
                let Some(step) = *step else { continue };
                for octave in 0..8 {
                    let pitch = key.pitch(step.rem_euclid(7)) - 24 + 12 * octave;
                    let home = VOICES_AROUND[v];
                    if (pitch - home).abs() > VOICES_WITHIN || taken[..v].iter().any(|&t| (t - pitch).abs() < 2) {
                        continue;
                    }
                    // Near where it was, and not too far from home.
                    let cost = 2 * (pitch - self.pitches[v]).abs() + (pitch - home).abs();
                    if best.is_none_or(|b| cost < b.0) {
                        best = Some((cost, n, pitch));
                    }
                }
            }
            // Nothing free around: it stays silent under its neighbor.
            let Some((_, n, pitch)) = best else {
                taken[v] = taken[v.saturating_sub(1)];
                continue;
            };
            left[n] = None;
            taken[v] = pitch;
        }
        self.pitches = taken;
    }
}

/// Chords in a phrase.
pub(crate) const PHRASE: usize = 4;

/// A phrase of chords, from the root's: each on a stable degree, none twice in
/// a row, moves of a fourth, a fifth or a third more often than a step.
pub(crate) fn phrase(key: &Key, rng: &mut Rng) -> [i32; PHRASE] {
    const MOVES: [i32; 10] = [3, 3, 3, 4, 4, 5, 5, 5, 1, 6];
    let mut degrees = [0; PHRASE];
    for k in 1..PHRASE {
        degrees[k] = (0..20)
            .map(|_| (degrees[k - 1] + rng.pick(&MOVES)) % 7)
            // The last one leads back to the root.
            .find(|&d| key.is_stable(d) && (k + 1 < PHRASE || d != 0))
            .unwrap_or(0);
    }
    degrees
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: Key = Key { root: 36, scale: DORIAN };

    #[test]
    fn steps_go_up_the_scale_octave_after_octave() {
        let pitches: Vec<i32> = (-1..9).map(|s| KEY.pitch(s)).collect();
        assert_eq!(pitches, [34, 36, 38, 39, 41, 43, 45, 46, 48, 50]);
    }

    #[test]
    fn chord_notes_go_up_the_chord_from_where_asked() {
        // On the root: C, E flat, G.
        let notes: Vec<i32> = (-1..5).map(|k| KEY.chord_pitch(0, 61, k)).collect();
        assert_eq!(notes, [55, 60, 63, 67, 72, 75]);
    }

    #[test]
    fn phrases_keep_to_stable_chords_that_change() {
        let mut rng = Rng::new(1);
        for scale in CALM_SCALES.into_iter().chain(BOSS_SCALES) {
            let key = Key { root: 40, scale };
            for _ in 0..200 {
                let p = phrase(&key, &mut rng);
                assert!(p.iter().all(|&d| key.is_stable(d)), "{scale:?}: {p:?}");
                assert_eq!(p[0], 0);
            }
        }
    }

    #[test]
    fn voices_stay_apart_near_home_and_move_little() {
        let mut rng = Rng::new(2);
        for scale in CALM_SCALES.into_iter().chain(BOSS_SCALES) {
            for root in 36..48 {
                let key = Key { root, scale };
                let mut voicing = Voicing::new();
                let (mut moves, mut count) = (0, 0);
                for degree in (0..50).flat_map(|_| phrase(&key, &mut rng)) {
                    let before = voicing.pitches;
                    voicing.move_to(&key, degree, true);
                    let p = voicing.pitches;
                    for v in 0..VOICES {
                        assert!((p[v] - VOICES_AROUND[v]).abs() <= VOICES_WITHIN, "{p:?}");
                        assert!(scale.contains(&(p[v] - root).rem_euclid(12)), "{p:?} out of key");
                        moves += (p[v] - before[v]).abs();
                        count += 1;
                    }
                }
                assert!((moves as f32) < 3.5 * count as f32, "{} semitones a move", moves as f32 / count as f32);
            }
        }
    }
}
