// SPDX-License-Identifier: GPL-3.0-or-later
//! What happens, played by the music itself: no sound over it, but gestures of
//! its own. Each has two halves. A touch, at once, very short and dry: what the
//! player does must be felt (`touch`). Then its body, on the next sixteenth, in
//! the key: a squeal that falls, metal, a slide, a roll when many things break
//! in a row, each a step higher than the one before.
//!
//! Some touch what is playing rather than add to it: a blow taken muffles the
//! music and makes it stutter, a door opens its filter, a checkpoint brings
//! the chord home, a loss stops it like a tape.

use super::{BAR, BEAT, Now, SIXTEENTH, Score, shots};
use crate::moment::{Accent, Color};
use crate::synth::{Drum, Instrument, Layer};
use crate::tuning::{CHOKE, CROWD_CLEARS, CROWDS, DOOR, HEART_FROM, ROLL, ROLL_HURRIES, STUTTER, TAPE_STOPS};

/// Notes of the scale things that break go up by, one after the other.
const LADDER: [i32; 8] = [0, 2, 4, 7, 9, 11, 14, 16];

/// Something that breaks, waiting for its place in a roll.
#[derive(Clone, Copy)]
enum Burst {
    Thing { color: Color, size: f32 },
    Enemy(Color),
    Ball(Color),
}

/// A few notes in a row: notes of the chord counted from `around`.
#[derive(Clone, Copy)]
struct Figure {
    instrument: Instrument,
    around: i32,
    notes: &'static [i32],
    /// Slots from one to the next.
    every: usize,
    velocity: f32,
    /// A figure never cuts one that matters more.
    matters: u8,
}

pub(super) struct Gestures {
    /// What breaks and waits, and how many did in a row so far.
    bursts: [Option<Burst>; ROLL],
    chain: usize,
    since_burst: usize,
    /// How many gestures there were lately: they make one another softer.
    crowd: f32,
    /// The kinds of touches played on this slot already.
    touched: u16,
    next: Option<Figure>,
    under_way: Option<(Figure, usize)>,
    /// Slots until the figure's next note.
    wait: usize,
    exchanged: Option<(Color, Color)>,
    torn: Option<Color>,
    /// A wave of enemies comes, a level ends: something swells; a door opens:
    /// it leads to the next bar.
    swell: bool,
    door: bool,
    lands: bool,
    hit: bool,
    since_hit: usize,
    lost: bool,
    /// How muffled the music is, from 0 to 1, and by how much less each slot.
    muffled: f32,
    clears_by: f32,
    /// The note of the menu.
    rung: usize,
}

impl Gestures {
    pub(super) fn new() -> Self {
        Self {
            bursts: [None; ROLL],
            chain: 0,
            since_burst: BAR,
            crowd: 0.0,
            touched: 0,
            next: None,
            under_way: None,
            wait: 0,
            exchanged: None,
            torn: None,
            swell: false,
            door: false,
            lands: false,
            hit: false,
            since_hit: BAR,
            lost: false,
            muffled: 0.0,
            clears_by: 1.0,
            rung: 0,
        }
    }

    /// How many octaves under its highs the music is muffled now.
    pub(super) fn muffled(&self) -> f32 {
        self.muffled
    }

    /// Whether one is to have the next sixteenth for itself: not when there are
    /// so many that no riff would be left.
    pub(super) fn are_due(&self) -> bool {
        let any = self.bursts[0].is_some() || self.exchanged.is_some() || self.torn.is_some();
        any && self.crowd < 2.0 * CROWDS
    }

    fn muffle(&mut self, (octaves, beats): (f32, f32)) {
        self.muffled = self.muffled.max(octaves);
        self.clears_by = self.muffled / (beats * BEAT as f32);
    }

    /// The first half of a gesture, now, whatever the beat. One of a kind for
    /// each slot.
    pub(super) fn touch(&mut self, accent: Accent, now: &Now, held: bool, score: &mut Score) {
        let kind = match accent {
            Accent::Shot(color) => color as u16,
            Accent::Echoed(color) => 8 + color as u16,
            Accent::Broken { .. } | Accent::Destroyed(_) | Accent::ShotDown(_) | Accent::Torn(_) => 4,
            Accent::Trigger | Accent::Opened | Accent::Checkpoint => 5,
            Accent::Hit => 6,
            Accent::Moved { .. } | Accent::Chosen => 7,
            Accent::Exchanged { .. } | Accent::Wave | Accent::Completed | Accent::Bomb { .. } | Accent::BombBurst => {
                return;
            }
        };
        if self.touched >> kind & 1 == 1 {
            return;
        }
        self.touched |= 1 << kind;
        // What the player suffers is never softer.
        let room = if accent == Accent::Hit { 1.0 } else { self.room() };
        let mut strike =
            |drum, pitch, velocity: f32, pan| score.strike(Layer::Touch, drum, pitch, velocity * room, pan);
        // As high as the wave is short.
        let up = |color: Color| [9, 2, -5, -12][color as usize];
        match accent {
            // Held fire is felt by its sequence.
            Accent::Shot(color) => {
                let velocity = if held { 0.22 } else { 0.8 };
                strike(Drum::Snap, up(color), velocity, shots::PANS[color as usize]);
            }
            Accent::Echoed(color) => strike(Drum::Snap, up(color) - 5, 0.3, -shots::PANS[color as usize]),
            Accent::Broken { color, size } => strike(Drum::Crack, up(color) - (6.0 * size) as i32, 0.8, 0.0),
            Accent::Destroyed(color) => strike(Drum::Crack, up(color), 0.9, 0.0),
            Accent::ShotDown(color) => strike(Drum::Crack, up(color) + 7, 0.6, 0.0),
            Accent::Torn(color) => strike(Drum::Crack, up(color) - 7, 1.0, 0.0),
            Accent::Trigger => strike(Drum::Snap, -3, 0.9, 0.0),
            Accent::Opened => strike(Drum::Snap, -10, 0.9, 0.0),
            Accent::Checkpoint => strike(Drum::Snap, 5, 0.7, 0.0),
            Accent::Hit => {
                strike(Drum::Thud, 0, 0.65, 0.0);
                strike(Drum::Crack, -9, 1.0, 0.0);
                self.muffle(CHOKE);
            }
            Accent::Moved { up } => {
                // Up and down the chord.
                self.rung = if up { (self.rung + 1).min(6) } else { self.rung.saturating_sub(1) };
                let pitch = now.key.chord_pitch(now.chord, 60, self.rung as i32);
                score.sing(Layer::Touch, Instrument::Arp, pitch, 0.7, 0.05);
            }
            Accent::Chosen => {
                for (k, pitch) in now.voicing.into_iter().enumerate().take(3) {
                    score.sing(Layer::Touch, Instrument::Stab, pitch, 0.7, 0.1);
                    score.last().pan = -0.4 + 0.4 * k as f32;
                }
                self.muffle(DOOR);
            }
            _ => {}
        }
    }

    /// What is left of it to play, on the beat.
    pub(super) fn happen(&mut self, accent: Accent) {
        let figure = |instrument, around, notes, every, velocity, matters| Figure {
            instrument,
            around,
            notes,
            every,
            velocity,
            matters,
        };
        let figure = match accent {
            Accent::Broken { color, size } => return self.burst(Burst::Thing { color, size }),
            Accent::Destroyed(color) => return self.burst(Burst::Enemy(color)),
            Accent::ShotDown(color) => return self.burst(Burst::Ball(color)),
            Accent::Torn(color) => {
                self.torn = Some(color);
                return;
            }
            Accent::Exchanged { from, to } => {
                self.exchanged = Some((from, to));
                return;
            }
            Accent::Hit => {
                self.hit = true;
                return;
            }
            Accent::Wave => {
                self.swell = true;
                return;
            }
            Accent::Opened => {
                self.door = true;
                return;
            }
            Accent::Trigger => figure(Instrument::Ping, 67, &[0, 2, 3], 2, 0.8, 1),
            Accent::Checkpoint => figure(Instrument::Stab, 60, &[0, 1, 2, 3, 3], 2, 0.75, 2),
            Accent::Completed => {
                self.swell = true;
                figure(Instrument::Stab, 60, &[0, 1, 2, 3, 2, 3, 4, 5, 4, 5, 6, 6], 4, 0.85, 4)
            }
            Accent::Shot(_)
            | Accent::Echoed(_)
            | Accent::Moved { .. }
            | Accent::Chosen
            | Accent::Bomb { .. }
            | Accent::BombBurst => return,
        };
        if self.next.is_none_or(|f| f.matters <= figure.matters) {
            self.next = Some(figure);
        }
    }

    /// In line for the roll; more than it holds make the last one larger.
    fn burst(&mut self, burst: Burst) {
        if let Some(place) = self.bursts.iter_mut().find(|b| b.is_none()) {
            *place = Some(burst);
        } else if let Some(Some(Burst::Thing { size, .. })) = self.bursts.last_mut() {
            *size = 1.0;
        }
    }

    /// The ship is lost.
    pub(super) fn lost(&mut self) {
        *self = Self { rung: self.rung, lost: true, ..Self::new() };
    }

    /// The player is back: nothing of its loss is left to play.
    pub(super) fn back(&mut self) {
        *self = Self { rung: self.rung, ..Self::new() };
    }

    pub(super) fn play(&mut self, now: &Now, score: &mut Score) {
        self.touched = 0;
        self.crowd *= CROWD_CLEARS;
        self.muffled = (self.muffled - self.clears_by).max(0.0);
        self.since_hit = (self.since_hit + 1).min(BAR);
        self.since_burst = (self.since_burst + 1).min(BAR);
        if self.since_burst > 2 * BEAT {
            self.chain = 0;
        }
        if std::mem::take(&mut self.lost) {
            score.strike(Layer::Touch, Drum::Thud, -5, 0.6, 0.0);
            score.stop_tape(TAPE_STOPS);
        }
        self.beat_heart(now, score);
        // A bomb gathers: all that breaks waits for it to go off.
        if now.charging || now.fallen() {
            return;
        }
        if now.on(SIXTEENTH) {
            self.act_on_the_beat(now, score);
        }
        let waiting = self.bursts.iter().flatten().count();
        if now.on(SIXTEENTH) || waiting >= ROLL_HURRIES {
            self.play_burst(now, score);
        }
        self.play_figure(now, score);
        self.ring(now, score);
    }

    fn act_on_the_beat(&mut self, now: &Now, score: &mut Score) {
        // Once a bar at most: a beat that always stutters is no beat.
        if std::mem::take(&mut self.hit) && self.since_hit == BAR {
            self.since_hit = 0;
            score.repeat(STUTTER);
        }
        if let Some(color) = self.torn.take() {
            // The beat catches on it, and it falls down the whole range.
            score.repeat((SIXTEENTH, 3));
            score.strike(Layer::Accents, Drum::Clang, -9, 1.0, 0.0);
            score.strike(Layer::Accents, Drum::Crash, 0, 0.7, 0.2);
            let low = now.low(shots::FROM[color as usize], 0);
            score.sing(Layer::Accents, Instrument::Zap, low - 12, 1.0, 4.0 * now.sixteenth);
            score.last().from = low + 24;
            score.last().open = 0.8;
            self.crowd += CROWDS;
        }
        if std::mem::take(&mut self.swell) {
            score.rise(Layer::Accents, 0.7, 8.0 * now.sixteenth);
        }
        if std::mem::take(&mut self.door) {
            // Closed, then wide open with the next bar.
            let left = (BAR - now.slot) as f32;
            self.muffle((DOOR.0, left.max(BEAT as f32) / BEAT as f32));
            score.rise(Layer::Accents, 0.8, left / SIXTEENTH as f32 * now.sixteenth);
            self.lands = true;
        } else if self.lands && now.slot == 0 {
            self.lands = false;
            score.strike(Layer::Accents, Drum::Crash, 0, 0.6, -0.2);
            for (k, pitch) in now.voicing.into_iter().enumerate().take(3) {
                score.sing(Layer::Accents, Instrument::Stab, pitch, 0.8, 1.5 * now.sixteenth);
                score.last().pan = -0.4 + 0.4 * k as f32;
                score.last().open = 0.8;
            }
        }
        if let Some((from, to)) = self.exchanged.take() {
            // From one color's place to the other's.
            let low = |color: Color| now.low(shots::FROM[color as usize], 0);
            score.sing(Layer::Accents, Instrument::Morph, low(to), 0.8 * self.room(), 3.0 * now.sixteenth);
            score.last().from = low(from);
            self.crowd += 0.5 * CROWDS;
        }
    }

    /// How loud a gesture is, among those just played.
    fn room(&self) -> f32 {
        1.0 / (1.0 + self.crowd)
    }

    /// The next of the things that break.
    fn play_burst(&mut self, now: &Now, score: &mut Score) {
        let Some(burst) = self.bursts[0].take() else { return };
        self.bursts.rotate_left(1);
        let room = self.room();
        let (step, pan) =
            (LADDER[self.chain.min(LADDER.len() - 1)], if self.chain.is_multiple_of(2) { -0.35 } else { 0.35 });
        let mut sing = |instrument, pitch: i32, from, velocity, sixteenths: f32| {
            score.sing(Layer::Accents, instrument, pitch, velocity * room, sixteenths * now.sixteenth);
            score.last().from = from;
            score.last().pan = pan;
        };
        let pitch = |color: Color| shots::under_the_top(now.low(shots::FROM[color as usize], step));
        match burst {
            Burst::Enemy(color) => {
                let pitch = pitch(color);
                sing(Instrument::Zap, pitch, pitch + 24, 0.95, 1.0);
                score.strike(Layer::Accents, Drum::Crunch, 0, 0.8 * room, -pan);
            }
            Burst::Thing { color, size } => {
                // The larger, the longer and the lower it falls.
                let (pitch, falls) = (pitch(color), if size > 0.5 { 12 } else { 0 });
                sing(Instrument::Zap, (pitch - falls).max(super::LOWEST), pitch + 12, 0.85, 1.0 + 3.0 * size);
                if size > 0.3 {
                    score.strike(
                        Layer::Accents,
                        Drum::Clang,
                        4 - (12.0 * size) as i32,
                        (0.4 + 0.6 * size) * room,
                        -pan,
                    );
                }
            }
            Burst::Ball(color) => {
                let pitch = shots::under_the_top(pitch(color) + 12);
                sing(Instrument::Ping, pitch, pitch, 0.8, 0.8);
            }
        }
        self.chain += 1;
        self.since_burst = 0;
        self.crowd += CROWDS;
    }

    fn play_figure(&mut self, now: &Now, score: &mut Score) {
        if now.on(SIXTEENTH)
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
        score.sing(Layer::Accents, figure.instrument, pitch, figure.velocity * self.room(), 1.2 * now.sixteenth);
        score.last().pan = if k % 2 == 0 { -0.25 } else { 0.25 };
        score.last().open = 0.1 * k as f32;
        self.under_way = Some((figure, k + 1));
        self.wait = figure.every - 1;
    }

    /// What rings with the waves climbs the scale as it wears, thicker and
    /// thicker, until it gives way.
    fn ring(&mut self, now: &Now, score: &mut Score) {
        let Some(r) = now.moment.ringing.filter(|_| now.moment.scene == crate::moment::Scene::Play) else { return };
        let plays = match r.wear {
            ..0.35 => now.slot % BEAT == BEAT / 2,
            ..0.6 => now.slot % (BEAT / 2) == SIXTEENTH,
            ..0.85 => now.on(SIXTEENTH),
            _ => true,
        };
        if !plays {
            return;
        }
        let step = 7 + (7.0 * r.wear) as i32;
        let pitch = shots::under_the_top(now.low(shots::FROM[r.color as usize], step));
        let velocity = (0.35 + 0.25 * r.wear) * (0.5 + 0.5 * r.strength) * self.room();
        score.sing(Layer::Accents, Instrument::Ring, pitch, velocity, 0.45 * now.sixteenth);
        score.last().open = 1.2 * r.wear - 0.4;
        score.last().pan = -shots::PANS[r.color as usize];
    }

    /// Twice a bar, two soft beats off the kick's, louder as the hull goes.
    fn beat_heart(&self, now: &Now, score: &mut Score) {
        let hull = now.moment.hull;
        if !now.playing() || hull >= HEART_FROM || hull <= 0.0 {
            return;
        }
        let danger = 1.0 - hull / HEART_FROM;
        let velocity = match now.slot % (BAR / 2) {
            6 => 0.6 + 0.4 * danger,
            10 => 0.4 + 0.3 * danger,
            _ => return,
        };
        score.strike(Layer::Accents, Drum::Heart, 0, velocity, 0.0);
    }
}
