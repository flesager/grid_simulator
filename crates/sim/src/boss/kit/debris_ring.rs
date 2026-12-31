// SPDX-License-Identifier: GPL-3.0-or-later
//! The Debris Ring, level 93: something that fell from the sky, and two rings of wrecks that turn round it. One
//! broken alone leaves scraps that go on turning. Broken as one of its own color goes by on the other ring, both
//! come down, on the middle.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, SilenceSight, Wreck, WreckState, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, TAU};

const PARTS: &[&str] = &["dish", "wing of cells", "battery"];

/// Many times those of others: turned to nobody, as it is first drawn, they are but specks.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 1200.0,
        'g' => 1000.0,
        _ => 450.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(33.0, 26.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(PARTS[0], 'b', ALL, Role::Limb),
                Piece::new(PARTS[1], 'g', ALL, Role::Limb),
                Piece::new(PARTS[2], 'r', ALL, Role::Core),
                Piece::new("foil", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-debris-ring/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file)), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    BLIND_GREEN "shape-green";
    BLIND_RED "shape-red";
    LOOKS "shape-turned";
    LOOKS_GREEN "shape-turned-green";
    LOOKS_RED "shape-turned-red";
    STRUCK "shape-hit";
    STRUCK_GREEN "shape-hit-green";
    STRUCK_RED "shape-hit-red";
}
/// Its drawings, the first of three: one for each part that is gone.
const BLIND: usize = 0;
const TURNED: usize = 3;
const HIT: usize = 6;

pub(crate) static DEBRIS_RING: Recipe = Recipe {
    name: "THE DEBRIS RING",
    epithet: "nothing up there ever comes down",
    blueprint: || drawn(shape!("shape")),
    medal: Some(shape!("shape-turned")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[TURNS, SLIPS, TURNS, CALLS] },
        Stage { standing: 2, pace: 1.0, steps: &[TURNS, CALLS, TURNS, LETS_GO, TURNS, SLIPS] },
        Stage { standing: 0, pace: 1.0, steps: &[TURNS, SLIPS, TURNS, LETS_GO, TURNS, CALLS] },
    ],
    aside: &[COMES_DOWN, LOOKS_AT_YOU],
    keeps_aside: true,
    helpless: 1.7,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: PARTS,
    room: NO_SHELTER,
    rule: Some(turns_round),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const TURNS: Step = Step { lasts: 420, moves: Move::Rule(0), does: &[], open: PARTS, warns: false, yields: false };
/// Both rings lean toward one, and back.
const SLIPS: Step = Step { lasts: LEANS + 2 * SLIDE, moves: Move::Rule(1), warns: true, ..TURNS };
const CALLS: Step = Step { lasts: SHOWS + 6, moves: Move::Rule(2), warns: true, ..TURNS };
const LETS_GO: Step = Step { lasts: 300, moves: Move::Rule(3), warns: true, ..TURNS };
/// A pair fell on it.
const COMES_DOWN: Step = Step { lasts: 810, moves: Move::Rule(4), ..TURNS };
const LOOKS_AT_YOU: Step = Step { lasts: 270, moves: Move::Rule(5), ..TURNS };

const SHOWS: u64 = 171;
const LEANS: u64 = 180;
const SLIDE: u64 = 75;
const SLIPS_BY: f32 = 60.0;
/// The wrecks: the first five on the outer ring, the others on the inner one; blue, green, red by number.
const OUTER: usize = 5;
const WRECKS: usize = 8;
const COLORS: [usize; WRECKS] = [0, 1, 2, 0, 1, 2, 0, 1];
const RINGS: [f32; 2] = [90.0, 52.0];
/// How fast each ring turns, in radians a tick.
const SPEEDS: [f32; 2] = [0.004, 0.0075];
/// Two are beside each other nearer than that, in radians.
pub(crate) const BESIDE: f32 = 0.21;
/// How high its color has to be at a wreck, squared, for how many ticks, to break it.
const SUNG: f32 = 0.0022;
const BREAKS: f32 = 130.0;
/// How long scraps go on turning.
const SCRAPS: u64 = 2160;
/// How near a wreck that slips wounds, and how long one is left alone then.
const TOUCHES: f32 = 13.0;
const SPARED: u64 = 150;
const CALL: f32 = 20.0;

/// Which ring one is on, and its angle on it.
fn place(play: &Play, n: usize) -> (usize, f32) {
    if n < OUTER {
        (0, play.swings + n as f32 * TAU / OUTER as f32)
    } else {
        (1, play.prey.0 + (n - OUTER) as f32 * TAU / (WRECKS - OUTER) as f32)
    }
}

fn spot(play: &Play, n: usize) -> (f32, f32) {
    let ((ring, angle), c) = (place(play, n), play.left);
    (c.0 + RINGS[ring] * angle.cos(), c.1 + RINGS[ring] * angle.sin())
}

/// For how long each was sung to: kept where runs are, two by two.
fn hurt(play: &mut Play, n: usize) -> &mut f32 {
    let at = &mut play.runs[1 + n / 2].at;
    if n.is_multiple_of(2) { &mut at.0 } else { &mut at.1 }
}

const WHOLE: u8 = 0;
const IN_SCRAPS: u8 = 1;
const AWAY: u8 = 2;

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    if play.runs[0].at == (0.0, 0.0) {
        return None;
    }
    let shakes = (DEBRIS_RING.step(*play).map(|s| s.moves) == Some(Move::Rule(3)) && tick < play.from + 162)
        .then_some(play.body);
    let look = |n: usize| {
        let state = match play.each[n].what {
            WHOLE if shakes == Some(n) => WreckState::Shakes,
            WHOLE => WreckState::Whole,
            IN_SCRAPS => WreckState::Scraps,
            _ => return None,
        };
        let (ring, angle) = place(play, n);
        let way = angle + if ring == 1 && play.way < 0 { -FRAC_PI_2 } else { FRAC_PI_2 };
        Some(Wreck { at: spot(play, n), way, color: SHOT_LEVELS[COLORS[n]], state })
    };
    let ties = pairs(play).into_iter().map(|(a, b)| (spot(play, a), spot(play, b))).collect();
    Some(SilenceSight::Debris { wrecks: (0..WRECKS).filter_map(look).collect(), ties })
}

/// Those that go by one of their own color now.
fn pairs(play: &Play) -> Vec<(usize, usize)> {
    let is_whole = |n: usize| play.each[n].what == WHOLE;
    let beside = |a: usize, b: usize| turn(place(play, a).1, place(play, b).1).abs() < BESIDE;
    let all = (0..OUTER).flat_map(|a| (OUTER..WRECKS).map(move |b| (a, b)));
    all.filter(|&(a, b)| COLORS[a] == COLORS[b] && is_whole(a) && is_whole(b) && beside(a, b)).collect()
}

/// `runs[0].at`: where it is; `runs[1..5].at`: how hurt each wreck is; `each`: whether it is whole, in scraps, or
/// away, and until when; `swings`, `prey.0`: how far the outer ring turned, and the inner one; `left`: the middle of
/// both; `aimed`: which way they slip; `prey.1`: until when one is spared; `way`: which way the inner one turns.
fn turns_round(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let k = arena.first_left(&PARTS[..2]);
    let step = DEBRIS_RING.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let c = arena.middle_of_the_lair();
    if play.runs[0].at == (0.0, 0.0) {
        play.runs[0].at = c;
        play.left = c;
        play.way = 1;
        arena.puts_a_body(0, c, FRAC_PI_2, false);
    }
    play.lays_bare(PARTS.len(), is(4) || is(5), tick);
    play.swings += SPEEDS[0];
    play.prey.0 += play.way as f32 * SPEEDS[1];
    for does in &mut play.each {
        if does.what != WHOLE && tick >= does.until {
            *does = Default::default();
        }
    }
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);

    if is(4) || is(5) {
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, if is(4) { HIT } else { TURNED } + k);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&DEBRIS_RING);
            // In the end the inner ring turns the other way.
            play.way = if play.stage == 2 { -1 } else { 1 };
            if is(4) {
                // The water brings up new ones.
                play.each = Default::default();
                (0..WRECKS).for_each(|n| *hurt(play, n) = 0.0);
            }
            arena.take_the_pose(0, BLIND + k);
            arena.puts_a_body(0, c, FRAC_PI_2, false);
        }
        return;
    }

    let together = pairs(play);
    for n in 0..WRECKS {
        if play.each[n].what != WHOLE {
            continue;
        }
        let at = spot(play, n);
        let sung = arena.sung_there(at, (9.0, 9.0), SHOT_LEVELS[COLORS[n]]) > SUNG;
        let worn = hurt(play, n);
        *worn = if sung { *worn + 1.0 } else { (*worn - 0.2).max(0.0) };
        if *worn < BREAKS {
            continue;
        }
        *worn = 0.0;
        if let Some(&(a, b)) = together.iter().find(|p| p.0 == n || p.1 == n) {
            for n in [a, b] {
                (play.each[n].what, play.each[n].until) = (AWAY, tick + SCRAPS);
            }
            arena.call_off_the_strikes();
            arena.take_the_pose(0, HIT + k);
            arena.puts_a_body(0, c, to_me, false);
            play.left = c;
            play.goes_on_to(ASIDE, tick, COMES_DOWN.lasts);
            return;
        }
        (play.each[n].what, play.each[n].until) = (IN_SCRAPS, tick + SCRAPS);
    }

    if is(1) {
        if since == 0 {
            play.aimed = (to_me.cos(), to_me.sin());
        }
        // A lean, to say so; then there, and back.
        let share = match since {
            t if t < LEANS => 0.08 * (t as f32 / LEANS as f32),
            t if t < LEANS + SLIDE => (t - LEANS) as f32 / SLIDE as f32,
            t => 1.0 - (t - LEANS - SLIDE) as f32 / SLIDE as f32,
        };
        play.left = (c.0 + SLIPS_BY * share * play.aimed.0, c.1 + SLIPS_BY * share * play.aimed.1);
        let hits = |n: usize| {
            let (x, y) = spot(play, n);
            play.each[n].what != AWAY && (x - me.0).hypot(y - me.1) < TOUCHES
        };
        if since >= LEANS && tick as f32 >= play.prey.1 && (0..WRECKS).any(hits) {
            play.prey.1 = (tick + SPARED) as f32;
            arena.strike_the_player_down(play.aimed, events);
        }
    }
    if is(2) && since == 0 {
        arena.take_the_pose(0, TURNED + k);
        arena.puts_a_body(0, c, to_me, false);
        let to = arena.on_to_the_wall(c, arena.player_soon_at(30));
        arena.call_strike(Zone::Lane { from: c, to, half: CALL }, SHOWS);
    }
    if is(3) {
        if since == 0 {
            let far = |n: &usize| (spot(play, *n).0 - me.0).hypot(spot(play, *n).1 - me.1);
            let whole = (0..OUTER).filter(|&n| play.each[n].what == WHOLE);
            let Some(n) = whole.max_by(|a, b| far(a).total_cmp(&far(b))) else {
                play.until = tick + 1;
                return;
            };
            play.body = n;
        }
        let n = play.body;
        if since == 162 && play.each[n].what == WHOLE {
            let (at, way) = (spot(play, n), place(play, n).1 + FRAC_PI_2);
            let shot = Shot { color: COLORS[n], speed: 1.1, radius: 9.0, waits: 0, bounces: 1 };
            arena.throw_out(at, way, 2.0, shot);
            (play.each[n].what, play.each[n].until) = (AWAY, tick + 1200);
        }
    }
    if tick + 1 >= play.until && (is(1) || is(2)) {
        play.left = c;
        arena.take_the_pose(0, TURNED + k);
        arena.puts_a_body(0, c, to_me, false);
        play.goes_on_to(ASIDE + 1, tick, LOOKS_AT_YOU.lasts);
        return;
    }
    if tick.is_multiple_of(9) && !is(2) {
        arena.take_the_pose(0, BLIND + k);
    }
}
