// SPDX-License-Identifier: GPL-3.0-or-later
//! The Candle, level 94: nothing beats it, it burns down. Red is a broad breath, and its flame leans away from
//! whoever blows: over the thinnest side of its rim, and the wax runs.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, Flame, FlameLook, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Piece, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Its wax, in three parts: no wave wears it, they are but specks in its drawing.
const WAX: &[&str] = &["first wax", "second wax", "last wax"];

fn strength(_: char) -> f32 {
    300.0
}

const STANDS: [Rect; 3] = [(28, 26, 50, 60), (54, 26, 80, 60), (36, 58, 74, 80)];
const LIES: [Rect; 3] = [(12, 26, 40, 54), (42, 26, 66, 54), (68, 26, 96, 54)];

fn drawn(shape: &'static str, boxes: [Rect; 3], reads: fn(&[&str]) -> Vec<String>) -> Blueprint {
    let role = |k: usize| if k == 2 { Role::Core } else { Role::Limb };
    let wax = (0..3).map(|k| Piece::new(WAX[k], 'r', boxes[k], role(k)));
    let all = (0, 0, usize::MAX, usize::MAX);
    Blueprint {
        in_order: true,
        reads,
        pivots: vec![(54.0, 39.0)],
        ..Blueprint::new(shape, wax.chain([Piece::new("candle", '#', all, Role::Armor)]).collect(), strength)
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-candle/", $file, ".txt"))
    };
}
fn standing(rows: &[&str]) -> Vec<String> {
    with_specks_in(rows, &STANDS.map(|b| ('r', b)))
}
fn lying(rows: &[&str]) -> Vec<String> {
    with_specks_in(rows, &LIES.map(|b| ('r', b)))
}
static HALF: Recipe = Recipe { blueprint: || drawn(shape!("shape-half"), STANDS, standing), ..PLAIN };
static FALLEN: Recipe = Recipe { blueprint: || drawn(shape!("shape-lying"), LIES, lying), ..PLAIN };

pub(crate) static CANDLE: Recipe = Recipe {
    name: "THE CANDLE",
    epithet: "it only has to last",
    blueprint: || drawn(shape!("shape"), STANDS, standing),
    poses: &[(0, &HALF), (0, &FALLEN)],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[BURNS, DROPS, BURNS, FLARES] },
        Stage { standing: 2, pace: 1.0, steps: &[BURNS, DROPS, BURNS, SMOKES, BURNS, FLARES] },
        Stage { standing: 0, pace: 1.0, steps: &[BURNS, SMOKES, BURNS, DROPS] },
    ],
    aside: &[RUNS],
    keeps_aside: true,
    goes_on: true,
    drawn: Some(Side::Bottom),
    room: NO_SHELTER,
    rule: Some(burns_down),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const BURNS: Step = Step { lasts: 380, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
const DROPS: Step = Step { lasts: SHOWS + 2 * APART + 20, moves: Move::Rule(1), warns: true, ..BURNS };
const FLARES: Step = Step { lasts: TALL + 360, moves: Move::Rule(2), warns: true, ..BURNS };
const SMOKES: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..BURNS };
/// The rim gave way.
const RUNS: Step = Step { lasts: 200, moves: Move::Rule(4), ..BURNS };

const SHOWS: u64 = 171;
const TALL: u64 = 180;
const APART: u64 = 90;
/// How many ticks each part of its wax burns by itself (33 s), how often it is counted, and how much of a part
/// runs down at once.
const BURNING: f32 = 6000.0;
const EVERY: u64 = 12;
const RUN: f32 = 0.2;
/// How high red has to be at the wick, squared; how near the notch the flame has to lean, in radians, for how
/// many ticks; how near one has to be.
const BLOWN: f32 = 0.0016;
const OVER: f32 = 0.44;
const ENOUGH: f32 = 330.0;
const NEAR: f32 = 112.0;
/// Blue makes it small for so long (4 s), once in so many ticks.
const SMALL: u64 = 720;
const AGAIN: u64 = 2160;
/// The wind of the North leans it by so much, one way then the other, every 8 s.
const LEANT: f32 = 0.8;
const WIND: u64 = 1440;
const WALKS: f32 = TAU / 7200.0;
const ROLLS: f32 = TAU / 4320.0;
/// From its middle to each end, once it lies.
const END: f32 = 53.0;
const FLARE: f32 = 78.0;
const DROP: f32 = 28.0;
/// Hot wax lies there for so long, and wounds who stays in it for that long.
const HOT: u64 = 540;
const SCALDS: i32 = 162;
const PUFF: Shot = Shot { color: 0, speed: 0.65, radius: 5.0, waits: 0, bounces: 0 };

/// Which way the wind leans the flame: none before its second stage.
fn wind(play: &Play, tick: u64) -> f32 {
    match play.stage {
        1 => {
            if (tick / WIND).is_multiple_of(2) {
                LEANT
            } else {
                -LEANT
            }
        }
        _ => 0.0,
    }
}

/// Its wicks, from its middle: one, or one at each end.
fn wicks(play: &Play) -> [Option<(f32, f32)>; 2] {
    let c = play.runs[0].at;
    let end = |by: f32| Some((c.0 + by * play.swings.cos(), c.1 + by * play.swings.sin()));
    match play.stage {
        0 => [Some((c.0, c.1 - 12.0)), None],
        1 => [Some((c.0, c.1 - 5.0)), None],
        _ => [end(END), end(-END)],
    }
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    if play.runs[0].at == (0.0, 0.0) {
        return None;
    }
    let step = CANDLE.step(*play).map(|s| s.moves);
    let since = tick.saturating_sub(play.from);
    let look = match step {
        Some(Move::Rule(2)) if since < TALL => FlameLook::Tall,
        Some(Move::Rule(2)) => FlameLook::Low,
        _ if tick < play.each[0].until => FlameLook::Low,
        _ => FlameLook::Burns,
    };
    let flame = |k: usize| {
        let at = wicks(play)[k]?;
        let leans = (play.notes[1] == k as i32 + 1).then_some(play.prey.0);
        Some(Flame { at, leans, look })
    };
    let pools =
        play.runs[1..4].iter().zip(&play.each[1..4]).filter(|(_, p)| p.from > 0 && (p.from..p.until).contains(&tick));
    Some(SilenceSight::Candle {
        flames: [flame(0), flame(1)],
        notch: (play.stage < 2).then_some(play.swings),
        melts: (play.prey.1 / ENOUGH).min(1.0),
        runs: step == Some(Move::Rule(4)),
        pools: pools.map(|(r, _)| r.at).collect(),
        wind: wind(play, tick),
    })
}

/// `runs[0].at`: its middle; `runs[1..4].at`: where drops fell; `each[0]`: until when it is small; `each[1..4]`: from
/// when to when each drop is hot; `swings`: the way of its notch, or, once it lies, of itself; `prey`: the way its
/// flame leans, and for how long over the notch; `notes[1]`: which flame is blown at; `notes[2]`: how long one has
/// stood in hot wax.
fn burns_down(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = CANDLE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let c = arena.middle_of_the_lair();
    if play.runs[0].at == (0.0, 0.0) {
        play.runs[0].at = c;
        play.swings = 0.6;
        arena.puts_a_body(0, c, FRAC_PI_2, false);
    }
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let stage = arena.stage_of(&CANDLE);
    if stage != play.stage {
        play.stage = stage;
        play.prey.1 = 0.0;
        if stage == 2 {
            play.swings = 0.3;
        }
        arena.take_the_pose(0, stage);
        arena.puts_a_body(0, c, if stage == 2 { play.swings + FRAC_PI_2 } else { FRAC_PI_2 }, false);
    }
    let is_small = tick < play.each[0].until;
    if tick.is_multiple_of(EVERY) {
        let slow = if is_small { 0.5 } else { 1.0 };
        arena.wear_it(WAX[stage], slow * EVERY as f32 / BURNING);
    }

    // The flame leans away from who blows; blue makes it small.
    let wicks = wicks(play);
    let near = |w: &(f32, f32)| (w.0 - me.0).hypot(w.1 - me.1);
    let k = (0..2).filter(|&k| wicks[k].is_some()).min_by(|&a, &b| {
        let far = |k: usize| wicks[k].as_ref().map_or(f32::MAX, near);
        far(a).total_cmp(&far(b))
    });
    play.notes[1] = 0;
    let wick = k.and_then(|k| wicks[k].map(|w| (k, w)));
    if let Some((k, w)) = wick.filter(|_| !is(4)) {
        let to_it = (me.1 - w.1).atan2(me.0 - w.0);
        let away = to_it + PI + wind(play, tick);
        // What gets there, right before its dish, or before the end it burns at.
        let before = if stage == 2 { 16.0 } else { 54.0 };
        let there = (w.0 + before * to_it.cos(), w.1 + before * to_it.sin());
        let hears = |arena: &Arena, color: f32| arena.sung_there(there, (9.0, 9.0), color) > BLOWN;
        let is_blown = hears(arena, SHOT_LEVELS[2]) && near(&w) < NEAR;
        if is_blown {
            play.notes[1] = k as i32 + 1;
            play.prey.0 = away;
            // Over the notch; or, once it lies, along it.
            let over = if stage == 2 { play.swings + if k == 0 { PI } else { 0.0 } } else { play.swings };
            if turn(over, away).abs() < OVER {
                play.prey.1 += 1.0;
            }
        } else {
            play.prey.1 = (play.prey.1 - 0.15).max(0.0);
        }
        if play.prey.1 >= ENOUGH {
            play.prey.1 = 0.0;
            arena.wear_it(WAX[stage], RUN);
            // The next thin place is a third of a turn further.
            if stage < 2 {
                play.swings += TAU / 3.0;
            }
            play.goes_on_to(ASIDE, tick, RUNS.lasts);
            return;
        }
        if tick >= play.each[0].until + AGAIN - SMALL && hears(arena, SHOT_LEVELS[0]) {
            play.each[0].until = tick + SMALL;
        }
    }

    // Who stays in hot wax.
    let hot = |n: usize| {
        (play.each[n].from..play.each[n].until).contains(&tick)
            && (play.runs[n].at.0 - me.0).hypot(play.runs[n].at.1 - me.1) < DROP - 6.0
    };
    let is_in = (1..4).any(|n| play.each[n].from > 0 && hot(n));
    play.notes[2] = if is_in { play.notes[2] + 1 } else { 0 };
    if play.notes[2] >= SCALDS {
        play.notes[2] = 0;
        arena.strike_the_player_down((0.0, 1.0), events);
    }

    if is(1) && since.is_multiple_of(APART) && since <= 2 * APART && !is_small {
        let n = 1 + (since / APART) as usize;
        play.runs[n].at = arena.player_soon_at(if n == 1 { 0 } else { 50 });
        arena.strike_there(play.runs[n].at, DROP, SHOWS);
        (play.each[n].from, play.each[n].until) = (tick + SHOWS, tick + SHOWS + HOT);
    }
    if is(2) && since == 0 {
        arena.call_strike(Zone::Disc { at: c, radius: FLARE }, TALL);
    }
    if is(3) && since == 162 && !is_small {
        for n in 0..10 {
            let way = play.swings + n as f32 * TAU / 10.0;
            arena.throw_out(c, way, 46.0, PUFF);
        }
    }
    if stage == 1 {
        play.swings += WALKS;
    }
    if stage == 2 {
        play.swings += ROLLS;
        if tick.is_multiple_of(6) {
            arena.puts_a_body(0, c, play.swings + FRAC_PI_2, false);
        }
    }
}
