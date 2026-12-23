// SPDX-License-Identifier: GPL-3.0-or-later
//! The boss. Asleep, a drone, louder as one comes near, with the first notes
//! of its theme. It wakes: a blow, everything stops for a bar while something
//! rises, and its beat drops, with its own riff and its theme over them. About
//! to strike, the beat stops, a siren climbs over a roll of the snare; the
//! strike falls, and the beat with it. Stunned, all goes half as fast.

use super::drums::{self, Part};
use super::{BAR, BEAT, Mood, Now, SIXTEENTH, Score};
use crate::moment::{BossState, Moment};
use crate::rng::Rng;
use crate::style::{BOSS_FROM, BOSSES, STUNNED_BEAT};
use crate::synth::{Drum, Instrument, Layer};
use crate::theme::{BossTheme, Motif};

/// Where its theme is sung.
const AROUND: i32 = 69;
/// Seconds the siren takes to climb, and to fall: about a warning.
const CLIMB: f32 = 1.0;
const FALL: f32 = 0.9;

pub(super) struct BossPart {
    theme: Option<(u32, BossTheme)>,
    before: Option<BossState>,
    /// The root the drone holds, and bars since it was played.
    drone: Option<(i32, usize)>,
    /// Slots since it entered its state.
    count: usize,
    /// Slots since the last blow.
    since_blow: usize,
    /// The line the two bars under way sing, and its octave.
    line: Option<(Motif, i32)>,
}

impl BossPart {
    pub(super) fn new() -> Self {
        Self { theme: None, before: None, drone: None, count: 0, since_blow: BAR, line: None }
    }

    /// The theme of the boss of the moment, if there is one.
    pub(super) fn theme(&mut self, moment: &Moment) -> Option<BossTheme> {
        let number = moment.boss?.number;
        if self.theme.is_none_or(|(n, _)| n != number) {
            self.theme = Some((number, BossTheme::new(number)));
        }
        self.theme.map(|(_, theme)| theme)
    }

    pub(super) fn play(&mut self, now: &Now, rng: &mut Rng, score: &mut Score) {
        self.since_blow = (self.since_blow + 1).min(BAR);
        let (Some(theme), Some(boss)) = (self.theme(&now.moment), now.moment.boss) else {
            self.fall_silent(score);
            return;
        };
        if !now.playing() {
            self.fall_silent(score);
            return;
        }
        if boss.state == BossState::Beaten {
            if self.before.is_some_and(|s| !matches!(s, BossState::Beaten | BossState::Asleep)) {
                self.end(now, score);
            }
            self.fall_silent(score);
            self.before = Some(BossState::Beaten);
            return;
        }
        self.play_drone(now, boss.near, score);
        let entered = self.before != Some(boss.state);
        let slept = matches!(self.before, None | Some(BossState::Asleep));
        self.before = Some(boss.state);
        self.count = if entered { 0 } else { self.count + 1 };
        if entered && slept && now.waking {
            self.wake(now, score);
        }
        // Before its beat drops, or while a bomb gathers.
        if now.waking || now.charging {
            return;
        }
        match boss.state {
            // Left behind, it fades with its layer until the bar ends.
            BossState::Asleep if now.mood == Mood::Boss => {}
            BossState::Asleep => {
                self.line = None;
                // From time to time, the first notes of its theme, far away.
                if now.bar % 8 == 4 && boss.near > 0.25 {
                    self.sing(&theme, (theme.theme, -12), 3, 0.6, now, score);
                }
                return;
            }
            BossState::Warning => {
                self.climb(entered, now, score);
                return;
            }
            BossState::Striking if entered && self.since_blow >= BEAT => self.blow(now, score),
            BossState::Stunned => {
                self.stun(entered, now, rng, score);
                return;
            }
            BossState::Fighting | BossState::Striking | BossState::Beaten => {}
        }
        if now.mood != Mood::Boss {
            return;
        }
        if now.slot == 0 && now.bar.is_multiple_of(2) {
            self.next_line(now.bar / 2, &theme, boss.wear, rng);
        }
        if let Some(line) = self.line {
            self.sing(&theme, line, usize::MAX, 0.8 + 0.2 * boss.wear, now, score);
        }
        self.riff(&theme, boss.wear, now, score);
        self.drum(&theme, boss.wear, now, rng, score);
    }

    fn fall_silent(&mut self, score: &mut Score) {
        if self.drone.take().is_some() {
            score.let_go(Instrument::Drone);
            score.let_go(Instrument::Siren);
        }
        (self.before, self.line) = (None, None);
    }

    /// Two low notes that never stop; played again when the key moves, and
    /// now and then for them to breathe.
    fn play_drone(&mut self, now: &Now, near: f32, score: &mut Score) {
        if now.slot != 0 || (near < 0.02 && !now.boss_awake()) {
            return;
        }
        if let Some((root, bars)) = &mut self.drone
            && *root == now.key.root
            && *bars < 7
        {
            *bars += 1;
            return;
        }
        score.let_go(Instrument::Drone);
        // In a fight, it leaves room for the riff.
        let loud = if now.mood == Mood::Boss { 0.45 } else { 0.9 };
        let low = BOSS_FROM;
        let root = low + (now.key.root - low).rem_euclid(12);
        for (above, loud) in [(0, loud), (now.key.pitch(4) - now.key.root, 0.6 * loud)] {
            score.sing(Layer::Boss, Instrument::Drone, root + above, loud, 60.0);
            score.last().open = 0.6 * now.sweep;
        }
        self.drone = Some((now.key.root, 0));
    }

    /// The last blow, softer, for a stun may come before it; and all of it runs
    /// down.
    fn end(&mut self, now: &Now, score: &mut Score) {
        score.strike(Layer::Signals, Drum::Impact, 0, 0.6, 0.0);
        score.strike(Layer::Signals, Drum::Crash, 0, 0.9, 0.0);
        score.slide(Layer::Signals, now.key.root + 36, now.key.root + 12, 0.7, FALL);
    }

    /// A blow, then a bar where something rises.
    fn wake(&mut self, now: &Now, score: &mut Score) {
        score.strike(Layer::Signals, Drum::Impact, 0, 0.75, 0.0);
        let bar = 16.0 * now.sixteenth;
        score.rise(Layer::Signals, 0.9, bar);
        score.slide(Layer::Signals, now.key.root + 12, now.key.root + 24, 0.75, bar);
    }

    /// What the next two bars sing: at first, nothing but the riff.
    fn next_line(&mut self, line: usize, theme: &BossTheme, wear: f32, rng: &mut Rng) {
        self.line = match line % 4 {
            1 => Some((theme.theme, 0)),
            2 => Some((theme.theme.with_another_end(rng), if wear > 0.5 { 12 } else { 0 })),
            3 => Some((theme.answer, 0)),
            // A breath, until it is hurt enough to have none.
            _ if line == 0 || wear < 0.35 => None,
            _ => Some((theme.theme, 12)),
        };
    }

    /// The first `count` notes of a line, those that start now.
    fn sing(
        &self,
        theme: &BossTheme,
        (motif, octave): (Motif, i32),
        count: usize,
        velocity: f32,
        now: &Now,
        score: &mut Score,
    ) {
        let Some(at) = now.at_sixteenth() else { return };
        let place = at + BAR / SIXTEENTH * (now.bar % 2);
        let base = now.key.chord_step(now.chord, AROUND + octave);
        for note in motif.notes().iter().take(count).filter(|n| n.at == place) {
            let mut step = base + note.step;
            if note.at % 8 == 0 || note.length > 6 {
                step = now.key.onto_chord(now.chord, step);
            }
            let length = 0.92 * note.length.min(12) as f32 * now.sixteenth;
            score.sing(Layer::Boss, Instrument::BossLead(theme.voice), now.key.pitch(step), velocity, length);
            score.last().pan = -0.1;
        }
    }

    fn riff(&self, theme: &BossTheme, wear: f32, now: &Now, score: &mut Score) {
        let Some(at) = now.at_sixteenth() else { return };
        let velocity = crate::pattern::hit(BOSSES[theme.beat].riff, now.bar, at);
        if velocity > 0.0 && !now.given_up {
            let pitch = now.low(BOSS_FROM, theme.riff[at]);
            score.sing(Layer::Boss, Instrument::BossRiff, pitch, velocity, 0.85 * now.sixteenth);
            // Hurt, it screams.
            score.last().open = 0.5 * now.sweep + wear;
        }
    }

    fn drum(&self, theme: &BossTheme, wear: f32, now: &Now, rng: &mut Rng, score: &mut Score) {
        // The drop, and the end of each long fill.
        if now.slot == 0 && now.bar.is_multiple_of(8) {
            score.strike(Layer::Boss, Drum::Crash, 0, 0.9, 0.2);
        }
        let beat = &BOSSES[theme.beat].beat;
        let beat = drums::fill(now, now.bar).unwrap_or(beat);
        drums::play(beat, Part::All, Layer::Boss, (now.bar, 1.0), now, rng, score);
        // Hurt, it hurries.
        if wear > 0.5
            && let Some(at) = now.at_sixteenth()
        {
            score.strike(Layer::Boss, Drum::Shaker, 0, if at % 4 == 2 { 0.9 } else { 0.5 }, -0.4);
        }
    }

    /// About to strike.
    fn climb(&mut self, entered: bool, now: &Now, score: &mut Score) {
        if entered {
            self.line = None;
            score.let_go(Instrument::BossLead(self.theme.map_or(0, |(_, t)| t.voice)));
            score.rise(Layer::Signals, 0.9, CLIMB);
            score.slide(Layer::Signals, now.key.root + 24, now.key.root + 36, 0.9, CLIMB);
        }
        drums::roll(self.count, now, score);
    }

    fn blow(&mut self, now: &Now, score: &mut Score) {
        self.since_blow = 0;
        score.let_go(Instrument::Siren);
        score.strike(Layer::Signals, Drum::Impact, 0, 1.0, 0.0);
        score.strike(Layer::Signals, Drum::Crash, 0, 1.0, -0.2);
        let low = now.key.root + 12;
        for (above, velocity) in [(0, 0.9), (1, 0.5), (7, 0.7)] {
            score.sing(Layer::Signals, Instrument::Blow, low + above, velocity, 0.25);
        }
    }

    /// Stunned: the siren falls, the beat is half as fast, two neighboring
    /// notes spin, high and light, and fade.
    fn stun(&mut self, entered: bool, now: &Now, rng: &mut Rng, score: &mut Score) {
        if entered {
            self.line = None;
            score.let_go(Instrument::BossLead(self.theme.map_or(0, |(_, t)| t.voice)));
            score.let_go(Instrument::Siren);
            score.slide(Layer::Signals, now.key.root + 36, now.key.root + 12, 0.8, FALL);
        }
        drums::play(&STUNNED_BEAT, Part::All, Layer::Boss, (0, 1.0), now, rng, score);
        if !now.on(SIXTEENTH) {
            return;
        }
        let count = (self.count / SIXTEENTH) as i32;
        let top = now.key.chord_step(0, 79);
        // It falls first, then turns round.
        let step = if count < 5 { top + 4 - count } else { top - count % 2 };
        score.sing(
            Layer::Boss,
            Instrument::Trill,
            now.key.pitch(step),
            (0.8 - 0.02 * count as f32).max(0.35),
            0.8 * now.sixteenth,
        );
        score.last().pan = 0.5 * (count as f32 * 0.7).sin();
    }
}
