// SPDX-License-Identifier: GPL-3.0-or-later
//! What just happened: short figures of notes on the next eighth, a thud when
//! the player is hit, and the heart of a hull almost gone.

use super::{BAR, BEAT, Now, Score};
use crate::moment::{Accent, Color};
use crate::synth::{Drum, Instrument};
use crate::tuning::HEART_FROM;

/// A few notes in a row: notes of the chord counted from `around`.
#[derive(Clone, Copy)]
struct Figure {
    around: i32,
    notes: &'static [i32],
    /// Slots from one to the next.
    every: usize,
    velocity: f32,
    /// A figure never cuts one that matters more.
    matters: u8,
}

pub(super) struct Accents {
    next: Option<Figure>,
    under_way: Option<(Figure, usize)>,
    /// Slots until the next note.
    wait: usize,
    hit: bool,
    since_hit: usize,
    /// A wave of enemies comes, or a level ends: something swells.
    swell: bool,
    lost: bool,
}

impl Accents {
    pub(super) fn new() -> Self {
        Self { next: None, under_way: None, wait: 0, hit: false, since_hit: BAR, swell: false, lost: false }
    }

    pub(super) fn happen(&mut self, accent: Accent) {
        let figure = |around, notes, every, velocity, matters| Figure { around, notes, every, velocity, matters };
        let figure = match accent {
            Accent::Shot(_) => return,
            Accent::Hit => {
                self.hit = true;
                return;
            }
            Accent::Wave => {
                self.swell = true;
                return;
            }
            Accent::Broken(color) => {
                let around = match color {
                    Color::Blue => 79,
                    Color::Green => 72,
                    Color::Red => 62,
                    Color::Violet => 55,
                };
                figure(around, &[0, 1, 2], 2, 0.6, 0)
            }
            Accent::Trigger => figure(67, &[0, 2], 4, 0.6, 1),
            Accent::Opened => figure(62, &[0, 1, 2, 3], 4, 0.7, 2),
            Accent::Checkpoint => figure(67, &[0, 2, 1, 3], 4, 0.65, 2),
            Accent::Completed => {
                self.swell = true;
                figure(60, &[0, 1, 2, 3, 4, 5, 6, 6], 4, 0.8, 4)
            }
        };
        if self.next.is_none_or(|f| f.matters <= figure.matters) {
            self.next = Some(figure);
        }
    }

    /// The ship is lost: a fall, over before the player comes back (1.5 s in the
    /// adventure).
    pub(super) fn lost(&mut self) {
        self.lost = true;
        self.next = Some(Figure { around: 72, notes: &[0, -1, -2, -3], every: 4, velocity: 0.6, matters: 5 });
        self.under_way = None;
    }

    /// The player is back: nothing of its loss is left to play.
    pub(super) fn back(&mut self) {
        *self = Self::new();
    }

    pub(super) fn play(&mut self, now: &Now, score: &mut Score) {
        self.since_hit = (self.since_hit + 1).min(BAR);
        if std::mem::take(&mut self.hit) && self.since_hit >= BEAT {
            self.since_hit = 0;
            score.play(Instrument::Drum(Drum::Thud), 0, 0.85, 0.1, 0.0);
        }
        if std::mem::take(&mut self.lost) {
            score.play(Instrument::Drum(Drum::Thud), -5, 0.8, 0.1, 0.0);
        }
        if std::mem::take(&mut self.swell) {
            score.play(Instrument::Drum(Drum::Swell), 0, 0.8, 8.0 * now.sixteenth, 0.0);
        }
        self.beat_heart(now, score);
        if now.on(4)
            && let Some(next) = self.next
            && self.under_way.is_none_or(|(f, _)| f.matters <= next.matters)
        {
            (self.under_way, self.next, self.wait) = (Some((next, 0)), None, 0);
        }
        let Some((figure, k)) = self.under_way else { return };
        if self.wait > 0 {
            self.wait -= 1;
            return;
        }
        let Some(&note) = figure.notes.get(k) else {
            self.under_way = None;
            return;
        };
        let pitch = now.key.chord_pitch(now.chord, figure.around, note);
        let pan = if k % 2 == 0 { -0.25 } else { 0.25 };
        score.play(Instrument::Chime, pitch, figure.velocity, 0.6, pan);
        self.under_way = Some((figure, k + 1));
        self.wait = figure.every - 1;
    }

    /// Twice a bar, two soft beats, louder as the hull goes.
    fn beat_heart(&self, now: &Now, score: &mut Score) {
        let hull = now.moment.hull;
        if !now.playing() || hull >= HEART_FROM || hull <= 0.0 {
            return;
        }
        let danger = 1.0 - hull / HEART_FROM;
        let velocity = match now.slot % (BAR / 2) {
            0 => 0.55 + 0.4 * danger,
            5 => 0.35 + 0.3 * danger,
            _ => return,
        };
        score.play(Instrument::Drum(Drum::Heart), 0, velocity, 0.1, 0.0);
    }
}
