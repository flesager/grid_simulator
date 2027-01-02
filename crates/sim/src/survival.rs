// SPDX-License-Identifier: GPL-3.0-or-later
//! The survival mode: wave after wave on the field of a land, for the highest score. Every ten
//! waves a boss of that land comes back, one that was beaten in the adventure, in a room of its
//! own: the pit, an arena beside the field, that waits as it was left. Falling ends the game.

use crate::adventure::{LEVELS, LEVELS_A_CHAPTER, boss_of, pit_of};
use crate::arena::{Arena, Events, Input};
use crate::map::Map;
use crate::path_gen;
use crate::rng::Rng;
use crate::tuning::{
    BEAST_POINTS, BOMB_EVERY_WAVES, BOSS_EVERY, BOSS_POINTS, CHAIN_LASTS, CHAIN_MOST, ERMINE_POINTS, FIELD_BACK,
    FIELD_RESTS, FIELD_WAITS, GIFT_RADIUS, MEDAL_SHOWS, MEDAL_WAITS, MENDS_A_WAVE, MENDS_BEFORE_A_BOSS, PLAYER_HULL,
    SHELL_POINTS, SHUTTER_TAKES, SPRAT_POINTS, TOAD_POINTS, WAVE_POINTS, WEASEL_POINTS,
};
use crate::waves::EnemyKind;
use std::thread::JoinHandle;

mod packs;

/// How many lands there are: a chapter of the adventure each.
pub const LANDS: u32 = LEVELS / LEVELS_A_CHAPTER;

/// The lands, from 1.
pub fn lands() -> impl Iterator<Item = u32> {
    1..=LANDS
}

/// What a game of the survival mode is at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Between two waves, until that tick.
    Rest {
        until: u64,
    },
    Wave,
    /// The medal of the boss of this level is in the middle of the field, since that tick: whoever
    /// flies onto it goes down to it.
    Medal {
        level: u32,
        since: u64,
    },
    /// In the pit, with it.
    Pit {
        level: u32,
    },
    /// It is beaten: back to the field at that tick.
    Back {
        until: u64,
    },
}

/// What happened in a tick, besides the arena's events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// A wave began: its number.
    pub wave: Option<u32>,
    /// A wave was cleared, and whether without a wound.
    pub cleared: Option<bool>,
    /// The boss of this level was beaten.
    pub beaten: Option<u32>,
    /// The points won.
    pub points: u32,
    /// A hull point was given back.
    pub mended: bool,
    /// The player is in the other arena from now on.
    pub moved: bool,
    /// It is the wave of a boss, and none of this land was ever beaten: a crowd worth twice as much
    /// instead.
    pub no_boss: bool,
}

/// A game of the survival mode.
pub struct Survival {
    land: u32,
    seed: u64,
    rng: Rng,
    field: Arena,
    /// Where one starts, near its middle, and the medals show: always open.
    home: (f32, f32),
    pit: Option<Arena>,
    /// The next one, being dug while the medal shows.
    digging: Option<JoinHandle<Arena>>,
    phase: Phase,
    /// Ticks since it began, whichever the arena.
    tick: u64,
    wave: u32,
    /// The levels of the land whose boss was beaten in the adventure, and those that came back.
    beaten: Vec<u32>,
    came_back: Vec<u32>,
    score: u32,
    /// How many broke one after the other, and the tick the last one did.
    chain: u32,
    longest: u32,
    broke_at: u64,
    /// Whether the player was hit in this wave.
    hurt: bool,
    /// Since when all those of the wave are out.
    all_out: Option<u64>,
    /// The tick the view is shut at, to go from an arena to the other, and the one it opened at.
    shuts_at: Option<u64>,
    opened_at: u64,
    /// What happened in the last tick.
    tally: Tally,
}

impl Survival {
    /// A game on the field of a land, from 1, drawn from `seed`, for who reached that level of the
    /// adventure. None if there is no such land.
    pub fn new(land: u32, seed: u64, reached_level: u32) -> Option<Self> {
        Some(Self::on(&Self::field_of(land, seed)?, land, seed, reached_level))
    }

    /// A game on this field of a land.
    fn on(field: &Map, land: u32, seed: u64, reached_level: u32) -> Self {
        let mut field = Arena::from_map(field);
        let mut rng = Rng::new(!seed);
        field.make_a_field(rng.next_u64());
        let last = land * LEVELS_A_CHAPTER;
        let of_the_land = last - LEVELS_A_CHAPTER + 1..=last;
        Self {
            land,
            seed,
            rng,
            home: (field.player().x, field.player().y),
            field,
            pit: None,
            digging: None,
            phase: Phase::Rest { until: FIELD_RESTS },
            tick: 0,
            wave: 0,
            beaten: of_the_land.filter(|&level| level < reached_level && boss_of(level).is_some()).collect(),
            came_back: Vec::new(),
            score: 0,
            chain: 0,
            longest: 0,
            broke_at: 0,
            hurt: false,
            all_out: None,
            shuts_at: None,
            opened_at: 0,
            tally: Tally::default(),
        }
    }

    /// The map of the field a game on that land would have with that seed.
    pub fn field_of(land: u32, seed: u64) -> Option<Map> {
        path_gen::field(land, seed)
    }

    /// The arena the player is in.
    pub fn arena(&self) -> &Arena {
        self.pit.as_ref().unwrap_or(&self.field)
    }

    fn arena_mut(&mut self) -> &mut Arena {
        self.pit.as_mut().unwrap_or(&mut self.field)
    }

    /// The land, from 1, and the seed it is drawn from.
    pub fn land(&self) -> u32 {
        self.land
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The level it looks and sounds as: that of the boss in the pit, else the last of the land.
    pub fn level(&self) -> u32 {
        match self.phase {
            Phase::Pit { level } => level,
            _ if self.pit.is_some() => *self.came_back.last().expect("one is in its pit"),
            _ => self.land * LEVELS_A_CHAPTER,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// Ticks since the game began, whichever the arena.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The wave under way, or the last one (0 before the first).
    pub fn wave(&self) -> u32 {
        self.wave
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    /// How many times what breaks now counts, and how much of the time to go on with it is left,
    /// from 1 to 0.
    pub fn chain(&self) -> (u32, f32) {
        let left = 1.0 - (self.tick - self.broke_at) as f32 / CHAIN_LASTS as f32;
        if self.chain == 0 || left <= 0.0 { (1, 0.0) } else { ((self.chain + 1).min(CHAIN_MOST), left) }
    }

    /// The most that broke in a row.
    pub fn longest_chain(&self) -> u32 {
        self.longest
    }

    /// How many bosses of the land may come back, and the levels of those beaten in this game.
    pub fn bosses(&self) -> (usize, &[u32]) {
        let now = usize::from(matches!(self.phase, Phase::Pit { .. }));
        (self.beaten.len(), &self.came_back[..self.came_back.len() - now])
    }

    /// Where the medal of the next boss is, and its level, if it shows.
    pub fn medal(&self) -> Option<((f32, f32), u32)> {
        match self.phase {
            Phase::Medal { level, .. } if self.pit.is_none() => Some((self.home, level)),
            _ => None,
        }
    }

    /// How shut the view is, from 0 to 1: it is on the way from an arena to the other.
    pub fn shutter(&self) -> f32 {
        let share = |ticks: u64| 1.0 - (ticks as f32 / SHUTTER_TAKES as f32).min(1.0);
        match self.shuts_at {
            Some(at) => share(at.saturating_sub(self.tick)),
            None if self.opened_at > 0 => share(self.tick - self.opened_at),
            None => 0.0,
        }
    }

    /// Gives the player that many bombs.
    pub fn set_bombs(&mut self, bombs: u32) {
        self.arena_mut().set_bombs(bombs);
    }

    pub fn is_over(&self) -> bool {
        self.arena().is_over()
    }

    /// Goes straight to this wave, that comes next (to look at it without all those before).
    pub fn skip_to(&mut self, wave: u32) {
        self.wave = wave.max(1) - 1;
    }

    /// The medal of a boss that comes back shows at once (to try it without the waves before): false
    /// if none was beaten.
    pub fn skip_to_the_boss(&mut self) -> bool {
        if self.beaten.is_empty() {
            return false;
        }
        self.wave = self.wave.max(1).next_multiple_of(BOSS_EVERY);
        self.call_the_boss();
        true
    }

    /// What happened in the last tick, besides the arena's events.
    pub fn tally(&self) -> &Tally {
        &self.tally
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> Events {
        self.tick += 1;
        let mut tally = Tally::default();
        let events = self.play_a_tick(input, &mut tally);
        self.tally = tally;
        events
    }

    fn play_a_tick(&mut self, input: Input, tally: &mut Tally) -> Events {
        if let Some(at) = self.shuts_at {
            // Nothing moves while it shuts.
            if self.tick >= at {
                (self.shuts_at, self.opened_at) = (None, self.tick);
                self.change_arena();
                tally.moved = true;
            }
            return Events::default();
        }
        let was_over = self.is_over();
        let mut events = self.arena_mut().step(input);
        let before = self.score;
        // What still breaks once the game is over is for nothing.
        if !was_over {
            self.count(&events);
        }
        if !self.is_over() {
            self.go_on(&mut events, tally);
        }
        tally.points = self.score - before;
        events
    }

    /// Counts what broke.
    fn count(&mut self, events: &Events) {
        if events.hit {
            (self.hurt, self.chain) = (true, 0);
        }
        if self.pit.is_some() {
            return;
        }
        for &i in &events.broken {
            let Some((kind, false)) = self.field.who_is(i) else { continue };
            if events.bombed.contains(&i) {
                self.chain = 0;
                self.score += points(kind);
                continue;
            }
            let (times, _) = self.chain();
            self.chain = if times > 1 { self.chain + 1 } else { 1 };
            (self.longest, self.broke_at) = (self.longest.max(self.chain), self.tick);
            self.score += points(kind) * times * if self.counts_double() { 2 } else { 1 };
        }
    }

    /// Whether this wave is one of those that stand for a boss, that no one beat yet.
    fn counts_double(&self) -> bool {
        self.wave > 0 && self.wave.is_multiple_of(BOSS_EVERY) && self.beaten.is_empty()
    }

    /// From a wave to a rest, to a boss and back.
    fn go_on(&mut self, events: &mut Events, tally: &mut Tally) {
        match self.phase {
            Phase::Rest { until } if self.tick >= until => {
                self.begin_a_wave(tally);
                events.wave = tally.wave;
            }
            Phase::Rest { .. } => {}
            Phase::Wave => {
                if self.field.is_the_wave_over() {
                    self.clear_the_wave(events, tally);
                } else if self.field.are_all_out() {
                    // Nobody makes it last: the next one, or the boss, comes whoever is left.
                    let since = *self.all_out.get_or_insert(self.tick);
                    if self.tick < since + FIELD_WAITS {
                        return;
                    }
                    if self.wave.is_multiple_of(BOSS_EVERY) && !self.beaten.is_empty() {
                        self.call_the_boss();
                    } else {
                        self.begin_a_wave(tally);
                        events.wave = tally.wave;
                    }
                }
            }
            Phase::Medal { level, since } => {
                let (p, at) = (self.field.player(), self.home);
                let is_on_it = (p.x - at.0).hypot(p.y - at.1) < GIFT_RADIUS;
                let shown = self.tick - since;
                if shown >= MEDAL_WAITS || (is_on_it && shown >= MEDAL_SHOWS) {
                    self.came_back.push(level);
                    self.shuts_at = Some(self.tick + SHUTTER_TAKES);
                }
            }
            Phase::Pit { level } => {
                if self.arena().boss().is_none_or(|b| b.is_beaten()) {
                    self.score += BOSS_POINTS * self.wave;
                    tally.beaten = Some(level);
                    self.phase = Phase::Back { until: self.tick + FIELD_BACK };
                }
            }
            Phase::Back { until } if self.tick >= until => self.shuts_at = Some(self.tick + SHUTTER_TAKES),
            Phase::Back { .. } => {}
        }
    }

    fn begin_a_wave(&mut self, tally: &mut Tally) {
        self.wave += 1;
        let packs = packs::packs(self.wave, self.land, &mut self.rng);
        self.field.deal_a_wave(&packs, packs::tempo(self.wave));
        (self.phase, self.hurt, self.all_out) = (Phase::Wave, false, None);
        tally.wave = Some(self.wave);
        tally.no_boss = self.counts_double();
    }

    fn clear_the_wave(&mut self, events: &mut Events, tally: &mut Tally) {
        self.field.heap_up_again();
        self.score += WAVE_POINTS * self.wave;
        tally.cleared = Some(!self.hurt);
        if !self.hurt {
            self.score += WAVE_POINTS * self.wave;
            self.mend(MENDS_A_WAVE, tally);
        }
        if self.wave.is_multiple_of(BOSS_EVERY) && !self.beaten.is_empty() {
            self.mend(MENDS_BEFORE_A_BOSS, tally);
            self.call_the_boss();
            return;
        }
        if self.wave.is_multiple_of(BOMB_EVERY_WAVES) {
            events.bomb_won |= self.field.win_a_bomb();
        }
        self.phase = Phase::Rest { until: self.tick + FIELD_RESTS };
    }

    /// The medal of a boss shows, and its pit is dug meanwhile: it takes a while, that would show.
    fn call_the_boss(&mut self) {
        let level = self.who_comes_back();
        self.phase = Phase::Medal { level, since: self.tick };
        self.digging = Some(std::thread::spawn(move || pit_of(level)));
    }

    /// Gives hull points back, never above what it was.
    fn mend(&mut self, points: u32, tally: &mut Tally) {
        let missing = PLAYER_HULL.saturating_sub(self.field.player().hull());
        let points = points.min(missing);
        self.field.add_hull(points);
        tally.mended |= points > 0;
    }

    /// The level whose boss comes back after this wave: the first ones of the land, then the next
    /// ones, its last one the fourth time; then those that did not come yet.
    fn who_comes_back(&mut self) -> u32 {
        let new: Vec<u32> = self.beaten.iter().copied().filter(|l| !self.came_back.contains(l)).collect();
        let all = if new.is_empty() { self.beaten.clone() } else { new };
        let row = |level: u32| match (level - 1) % LEVELS_A_CHAPTER {
            0..=3 => 1,
            4..=6 => 2,
            7..=8 => 3,
            _ => 4u32,
        };
        // Past the fourth, any.
        let turn = self.wave / BOSS_EVERY;
        let nearest = all.iter().map(|&l| row(l).abs_diff(turn)).min().expect("some were beaten");
        let of_the_row = |l: &u32| turn > 4 || row(*l).abs_diff(turn) == nearest;
        let of_the_row: Vec<u32> = all.into_iter().filter(of_the_row).collect();
        of_the_row[self.rng.below(of_the_row.len())]
    }

    /// Down to the pit, or back to the middle of the field.
    fn change_arena(&mut self) {
        if let Some(pit) = self.pit.take() {
            let home = self.home;
            self.field.take_over(&pit, Some(home));
            self.phase = Phase::Rest { until: self.tick + FIELD_RESTS };
            return;
        }
        let level = *self.came_back.last().expect("one was called");
        let dug = self.digging.take().and_then(|pit| pit.join().ok());
        let mut pit = dug.unwrap_or_else(|| pit_of(level));
        pit.take_over(&self.field, None);
        self.pit = Some(pit);
        self.phase = Phase::Pit { level };
    }
}

/// What one of them is worth.
fn points(kind: EnemyKind) -> u32 {
    match kind {
        EnemyKind::Ship => SPRAT_POINTS,
        EnemyKind::Shielded | EnemyKind::Egg(_) => SHELL_POINTS,
        EnemyKind::Beast => BEAST_POINTS,
        EnemyKind::Toad => TOAD_POINTS,
        EnemyKind::Ermine => ERMINE_POINTS,
        EnemyKind::Generator | EnemyKind::Weasel | EnemyKind::Hand | EnemyKind::Child | EnemyKind::Jerboa => {
            WEASEL_POINTS
        }
    }
}

#[cfg(test)]
mod tests;
