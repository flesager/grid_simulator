// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sphinx, level 92: she asks what one learned on the way, in pictures only. Be on the right answer when the
//! time is up: somebody knew.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Answer, Arena, Events, Question, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use std::f32::consts::{FRAC_PI_2, TAU};

const PARTS: &[&str] = &["stone", "wing", "plate"];

/// Many times those of others: lying, as she is first drawn, they are but specks.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 540.0,
        'g' => 430.0,
        _ => 200.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(46.0, 49.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(PARTS[0], 'b', ALL, Role::Limb),
                Piece::new(PARTS[1], 'g', ALL, Role::Limb),
                Piece::new(PARTS[2], 'r', ALL, Role::Core),
                Piece::new("iron", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-sphinx/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file)), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    LIES_GREEN "shape-green";
    LIES_RED "shape-red";
    PAW_UP "shape-paw";
    PAW_GREEN "shape-paw-green";
    PAW_RED "shape-paw-red";
    UP "shape-leaps";
    UP_GREEN "shape-leaps-green";
    UP_RED "shape-leaps-red";
    OUT "shape-beats";
    OUT_GREEN "shape-beats-green";
    OUT_RED "shape-beats-red";
    MOUTH "shape-yawns";
    MOUTH_GREEN "shape-yawns-green";
    MOUTH_RED "shape-yawns-red";
    SAT "shape-sits";
    SAT_GREEN "shape-sits-green";
    SAT_RED "shape-sits-red";
}
/// Her drawings, the first of three: one for each part that is gone.
const LYING: usize = 0;
const PAW: usize = 3;
const LEAPING: usize = 6;
const WINGS: usize = 9;
const YAWNING: usize = 12;
const SITTING: usize = 15;

pub(crate) static SPHINX: Recipe = Recipe {
    name: "THE SPHINX",
    epithet: "what did you learn on the way?",
    blueprint: || drawn(shape!("shape")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[RESTS, ASKS, RESTS, LEAPS] },
        Stage { standing: 2, pace: 1.0, steps: &[RESTS, ASKS, RESTS, BEATS, RESTS, ASKS, RESTS, LEAPS] },
        Stage { standing: 0, pace: 1.0, steps: &[RESTS, ASKS, RESTS, LEAPS, RESTS, ASKS, RESTS, BEATS] },
    ],
    aside: &[SITS_UP, YAWNS, LIFTS_A_PAW],
    keeps_aside: true,
    helpless: 1.2,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: PARTS,
    room: NO_SHELTER,
    rule: Some(asks),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const RESTS: Step = Step { lasts: 200, moves: Move::Rule(0), does: &[], open: PARTS, warns: false, yields: false };
const ASKS: Step = Step { lasts: 1080, moves: Move::Rule(1), ..RESTS };
const LEAPS: Step = Step { lasts: SPRINGS + 110, moves: Move::Rule(2), warns: true, ..RESTS };
const BEATS: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..RESTS };
/// Somebody knew.
const SITS_UP: Step = Step { lasts: 810, moves: Move::Rule(4), ..RESTS };
const YAWNS: Step = Step { lasts: 360, moves: Move::Rule(5), ..RESTS };
/// Nobody did.
const LIFTS_A_PAW: Step = Step { lasts: SHOWS + 6, moves: Move::Rule(6), warns: true, ..RESTS };

const SHOWS: u64 = 171;
const SPRINGS: u64 = 180;
/// How far from her, and from one another, the answers are; how near the middle of one one has to be.
const AWAY: f32 = 84.0;
const ON_IT: f32 = 22.0;
const PAW_HALF: f32 = 22.0;
const LANDS: f32 = 30.0;
const SINKS: f32 = 26.0;
const DART: Shot = Shot { color: 0, speed: 0.8, radius: 3.5, waits: 0, bounces: 0 };
const FEATHER: Shot = Shot { color: 1, speed: 0.75, radius: 4.0, waits: 0, bounces: 0 };
/// What turns the first picture of each pair into the second: the small voice, both at once, the big one.
const ANSWERS: [usize; 16] = [0, 2, 2, 0, 2, 0, 0, 2, 2, 0, 0, 2, 2, 0, 2, 1];
/// The only pair for both voices comes that much more often than any other.
const EXTRA: usize = 4;
/// The orders the three answers may lie in.
const ORDERS: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

/// Which of the three is the right one, as they are listed.
fn right(play: &Play) -> usize {
    match play.stage {
        0 => play.notes[0] as usize % 3,
        1 => ANSWERS[(play.notes[0] as usize % (ANSWERS.len() + EXTRA)).min(ANSWERS.len() - 1)],
        _ => 2,
    }
}

/// Where the answers lie: in the order they are listed.
pub(crate) fn answers(play: &Play) -> [(f32, f32); 3] {
    let order = ORDERS[play.notes[1] as usize % 6];
    [0, 1, 2].map(|n| {
        let way = play.swings + (order[n] as f32 - 1.0) * TAU / 6.0;
        (play.left.0 + AWAY * way.cos(), play.left.1 + AWAY * way.sin())
    })
}

/// The place of the right one.
#[cfg(test)]
pub(crate) fn answer(play: &Play) -> (f32, f32) {
    answers(play)[right(play)]
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    let is_asking = SPHINX.step(*play).map(|s| s.moves) == Some(Move::Rule(1)) && play.from <= tick;
    if !is_asking {
        return None;
    }
    let of = |n: usize| match play.stage {
        0 => Answer::Beast { which: n, is_cut: n == right(play) },
        1 => Answer::Wave(n),
        _ => Answer::Echo(n),
    };
    let question = match play.stage {
        0 => Question::Piece(right(play)),
        1 => Question::Pair((play.notes[0] as usize % (ANSWERS.len() + EXTRA)).min(ANSWERS.len() - 1)),
        _ => Question::Who,
    };
    let places = answers(play);
    let left = (play.until - tick) as f32 / ASKS.lasts as f32;
    Some(SilenceSight::Riddle {
        slate: (play.left.0 + 42.0 * play.swings.cos(), play.left.1 + 42.0 * play.swings.sin()),
        front: play.swings,
        question,
        answers: [0, 1, 2].map(|n| (places[n], of(n))),
        left,
    })
}

/// `runs[0].at`: where she is; `left`: her place by the wall; `swings`: the way her front is there; `notes[0]`: the
/// question; `notes[1]`: how the answers lie; `aimed`: where she leaps.
fn asks(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&PARTS[..2]);
    let step = SPHINX.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        // By the wall that is the farther.
        let (m, (_, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());
        let side = if me.1 > m.1 { -1.0 } else { 1.0 };
        play.left = (m.0, m.1 + side * (0.5 * high - 46.0));
        play.swings = -side * FRAC_PI_2;
        play.runs[0].at = play.left;
        play.notes[0] = (arena.somewhere() % 97) as i32;
        arena.puts_a_body(0, play.left, play.swings, false);
    }
    play.lays_bare(PARTS.len(), is(4) || is(5), tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    if is(4) || is(5) {
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, if is(4) { SITTING } else { YAWNING } + k);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&SPHINX);
            arena.take_the_pose(0, LYING + k);
        }
        return;
    }
    if is(6) {
        if since == 0 {
            arena.take_the_pose(0, PAW + k);
            let to = arena.on_to_the_wall(c, arena.player_soon_at(40));
            arena.call_strike(Zone::Lane { from: c, to, half: PAW_HALF }, SHOWS);
        }
        if tick + 1 >= play.until {
            arena.take_the_pose(0, YAWNING + k);
            play.goes_on_to(ASIDE + 1, tick, YAWNS.lasts);
        }
        return;
    }
    if is(1) {
        if since == 0 {
            // None twice in a fight.
            play.notes[0] += 7;
            play.notes[1] = (arena.somewhere() % 6) as i32;
        }
        if since % 360 == 300 && since < 1000 {
            for by in [-0.24, 0.0, 0.24] {
                let way = (me.1 - c.1).atan2(me.0 - c.0) + by;
                arena.throw_out(c, way, 50.0, DART);
            }
        }
        if tick + 1 >= play.until {
            let places = answers(play);
            let on = (0..3).find(|&n| (places[n].0 - me.0).hypot(places[n].1 - me.1) < ON_IT);
            if on == Some(right(play)) {
                arena.take_the_pose(0, SITTING + k);
                play.goes_on_to(ASIDE, tick, SITS_UP.lasts);
                return;
            }
            if let Some(n) = on {
                arena.strike_there(places[n], SINKS, SHOWS);
            }
            play.goes_on_to(ASIDE + 2, tick, LIFTS_A_PAW.lasts);
            return;
        }
    }
    if is(2) {
        if since == 0 {
            play.aimed = arena.within_the_walls(arena.player_soon_at(50), 48.0);
            arena.strike_there(play.aimed, LANDS, SPRINGS);
            arena.take_the_pose(0, LEAPING + k);
        }
        // There, for a moment, and back.
        let share = match since {
            t if t < SPRINGS - 40 => 0.0,
            t if t < SPRINGS => (t + 40 - SPRINGS) as f32 / 40.0,
            t if t < SPRINGS + 50 => 1.0,
            t => 1.0 - ((t - SPRINGS - 50) as f32 / 50.0).min(1.0),
        };
        let (from, to) = (play.left, play.aimed);
        play.runs[0].at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
        if since + 45 >= SPRINGS && tick.is_multiple_of(3) || share == 0.0 && since > SPRINGS {
            arena.puts_a_body(0, play.runs[0].at, play.swings, share > 0.0 && share < 1.0);
        }
        if tick + 1 >= play.until {
            play.runs[0].at = play.left;
            arena.puts_a_body(0, play.left, play.swings, false);
        }
        return;
    }
    if is(3) {
        if since == 0 {
            arena.take_the_pose(0, WINGS + k);
        }
        if since == SHOWS {
            for n in 0..12 {
                let way = play.swings + (n as f32 + 0.5) * TAU / 12.0;
                if turn(play.swings + 0.9, way).abs() > 0.32 {
                    arena.throw_out(c, way, 48.0, FEATHER);
                }
            }
        }
        return;
    }
    if tick.is_multiple_of(9) {
        arena.take_the_pose(0, LYING + k);
    }
}
