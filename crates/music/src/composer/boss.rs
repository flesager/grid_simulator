// SPDX-License-Identifier: GPL-3.0-or-later
//! The boss: a drone while it sleeps, louder as one comes near, with the first
//! notes of its theme; its theme and its drum while it fights; notes that
//! climb when it is about to strike, a blow when it does, a trill in the void
//! while it is stunned. All of it its own (see `BossTheme`).

use super::{BAR, BEAT, Mood, Now, SIXTEENTH, Score};
use crate::moment::{BossState, Moment};
use crate::rng::Rng;
use crate::synth::{Drum, Instrument};
use crate::theme::{BossTheme, Motif};

/// Where its theme is sung, and where the climb starts.
const AROUND: i32 = 64;
const CLIMB_FROM: i32 = 57;
/// The climb stops there, at worst, in steps.
const CLIMB: i32 = 10;

pub(super) struct BossPart {
    theme: Option<(u32, BossTheme)>,
    before: Option<BossState>,
    /// The root the drone holds, and bars since it was played.
    drone: Option<(i32, usize)>,
    /// Sixteenths since the warning, or the stun, began.
    count: i32,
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
        if boss.state == BossState::Beaten || !now.playing() {
            self.fall_silent(score);
            return;
        }
        self.play_drone(now, boss.near, score);
        let entered = self.before != Some(boss.state);
        self.before = Some(boss.state);
        if entered {
            self.count = 0;
        }
        match boss.state {
            // Left behind, it fades with its layer until the bar ends.
            BossState::Asleep if now.mood == Mood::Boss => {}
            BossState::Asleep => {
                self.line = None;
                // From time to time, the first notes of its theme, far away.
                if now.bar % 4 == 2 && boss.near > 0.25 {
                    self.sing(&theme, (theme.theme, -12), 3, 0.5, now, score);
                }
            }
            BossState::Striking if entered && self.since_blow >= BEAT => self.blow(now, score),
            BossState::Warning => self.climb(now, score),
            BossState::Stunned => self.trill(entered, now, score),
            BossState::Fighting | BossState::Striking | BossState::Beaten => {}
        }
        if now.mood != Mood::Boss || boss.state == BossState::Stunned {
            return;
        }
        if now.slot == 0 && (now.bar % 2 == 1 || now.bar == 0) {
            self.next_line(now.bar.div_ceil(2), &theme, boss.wear, rng);
        }
        if boss.state != BossState::Warning
            && let Some(line) = self.line
        {
            self.sing(&theme, line, usize::MAX, 0.75 + 0.2 * boss.wear, now, score);
        }
        self.drum(&theme, boss.wear, now, score);
    }

    fn fall_silent(&mut self, score: &mut Score) {
        if self.drone.take().is_some() {
            score.let_go(Instrument::Drone);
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
        score.play(Instrument::Drone, now.key.root, 0.9, 60.0, -0.1);
        score.play(Instrument::Drone, now.key.pitch(4), 0.6, 60.0, 0.1);
        self.drone = Some((now.key.root, 0));
    }

    /// What the next two bars sing, after a bar of drums alone.
    fn next_line(&mut self, line: usize, theme: &BossTheme, wear: f32, rng: &mut Rng) {
        self.line = match line % 4 {
            _ if line == 0 => None,
            1 => Some((theme.theme, 0)),
            2 => Some((theme.theme.with_another_end(rng), if wear > 0.5 { 12 } else { 0 })),
            3 => Some((theme.answer, 0)),
            // A breath, until it is hurt enough to have none.
            _ if wear < 0.35 => None,
            _ => Some((theme.theme, -12)),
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
        // Lines start on odd bars once the fight is on (see `next_line`).
        let second = if now.mood == Mood::Boss { now.bar.is_multiple_of(2) } else { now.bar % 2 == 1 };
        let place = at + if second { BAR / SIXTEENTH } else { 0 };
        let base = now.key.chord_step(now.chord, AROUND + octave);
        for note in motif.notes().iter().take(count).filter(|n| n.at == place) {
            let mut step = base + note.step;
            if note.at % 8 == 0 || note.length > 6 {
                step = now.key.onto_chord(now.chord, step);
            }
            let length = 0.92 * note.length.min(12) as f32 * now.sixteenth;
            score.play(Instrument::Lead(theme.lead), now.key.pitch(step), velocity, length, -0.12);
        }
    }

    fn drum(&self, theme: &BossTheme, wear: f32, now: &Now, score: &mut Score) {
        let Some(at) = now.at_sixteenth() else { return };
        // Hurt, it hurries: a hit more at the end of the bar.
        let more = if wear > 0.5 { 1 << 14 } else { 0 };
        if (theme.drum | more) >> at & 1 == 1 {
            // The first bar comes in softly.
            let coming = if now.bar == 0 { 0.6 } else { 1.0 };
            let velocity = coming * if at == 0 { 0.85 } else { 0.6 };
            score.play(Instrument::Drum(Drum::Boom), 0, velocity, 0.1, 0.0);
        }
    }

    /// About to strike: up the scale, louder and louder.
    fn climb(&mut self, now: &Now, score: &mut Score) {
        if self.count == 0 {
            score.let_go(Instrument::Lead(self.theme.map_or(0, |(_, t)| t.lead)));
            score.play(Instrument::Drum(Drum::Swell), 0, 0.6, 0.9, 0.0);
            self.count = 1;
        }
        if !now.on(SIXTEENTH) {
            return;
        }
        let step = now.key.chord_step(0, CLIMB_FROM) + self.count.min(CLIMB);
        let velocity = (0.35 + 0.08 * self.count as f32).min(0.95);
        let pan = if self.count % 2 == 0 { 0.3 } else { -0.3 };
        score.play(Instrument::Tremolo, now.key.pitch(step), velocity, 0.12, pan);
        self.count += 1;
    }

    fn blow(&mut self, now: &Now, score: &mut Score) {
        self.since_blow = 0;
        score.play(Instrument::Drum(Drum::Blow), 0, 1.0, 0.1, 0.0);
        let low = now.key.root + 12;
        score.play(Instrument::Stab, low, 0.8, 0.25, -0.2);
        score.play(Instrument::Stab, low + 1, 0.5, 0.25, 0.2);
        score.play(Instrument::Stab, low + 7, 0.6, 0.25, 0.0);
    }

    /// Stunned: two neighboring notes spin, high and light, and fade.
    fn trill(&mut self, entered: bool, now: &Now, score: &mut Score) {
        if entered {
            score.let_go(Instrument::Lead(self.theme.map_or(0, |(_, t)| t.lead)));
            self.line = None;
        }
        if !now.on(SIXTEENTH) {
            return;
        }
        let top = now.key.chord_step(0, 79);
        // It falls first, then turns round.
        let step = if self.count < 5 { top + 4 - self.count } else { top - self.count % 2 };
        let velocity = (0.7 - 0.02 * self.count as f32).max(0.3);
        score.play(Instrument::Trill, now.key.pitch(step), velocity, 0.15, 0.4 * (self.count as f32 * 0.7).sin());
        self.count += 1;
    }
}
