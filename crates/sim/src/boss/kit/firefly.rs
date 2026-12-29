// SPDX-License-Identifier: GPL-3.0-or-later
//! The Firefly, level 78: she knows the signal of every kind, and asks each passer-by for theirs. She
//! flashes a few times, slowly: press a key as often, and stop. She comes down to that charming stranger,
//! sits there with her cases open, and wonders.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, Knocking, Talk, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::{KNOCK_EVERY, KNOCK_WAITS};
use std::f32::consts::PI;

const LEFT: &str = "left wing";
const RIGHT: &str = "right wing";
const BACK: &str = "back";
const OPEN: &[&str] = &[LEFT, RIGHT, BACK];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 22.0,
        'g' => 16.0,
        _ => 9.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(37.0, 34.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(LEFT, 'b', ALL, Role::Limb),
                Piece::new(RIGHT, 'g', ALL, Role::Limb),
                Piece::new(BACK, 'r', ALL, Role::Core),
                Piece::new("cases", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-firefly/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    OPEN_GREEN "shape-open-green";
    OPEN_RED "shape-open-red";
    FLIES "shape";
    FLIES_GREEN "shape-green";
    FLIES_RED "shape-red";
    LIT "shape-lit";
    LIT_GREEN "shape-lit-green";
    LIT_RED "shape-lit-red";
    DIVE "shape-dives";
    DIVE_GREEN "shape-dives-green";
    DIVE_RED "shape-dives-red";
    SITS_BLUE "shape-sits-blue";
    SITS_GREEN "shape-sits-green";
    SITS_RED "shape-sits-red";
}
/// By number, the first of three, one for each stage.
const PUZZLED: usize = 0;
const IN_FLIGHT: usize = 3;
const LAMP_LIT: usize = 6;
const DIVING: usize = 9;
const SITTING: usize = 12;

pub(crate) static FIREFLY: Recipe = Recipe {
    name: "THE FIREFLY",
    epithet: "she knows everybody's signal",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-firefly/shape-open.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-firefly/shape-lit.txt")),
    poses: &[
        (0, &OPEN_GREEN),
        (0, &OPEN_RED),
        (0, &FLIES),
        (0, &FLIES_GREEN),
        (0, &FLIES_RED),
        (0, &LIT),
        (0, &LIT_GREEN),
        (0, &LIT_RED),
        (0, &DIVE),
        (0, &DIVE_GREEN),
        (0, &DIVE_RED),
        (0, &SITS_BLUE),
        (0, &SITS_GREEN),
        (0, &SITS_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[HOVERS, SIGNALS, HOVERS, DIVES, HOVERS, SIGNALS, HOVERS, SOWS] },
        Stage { standing: 2, pace: 1.0, steps: &[HOVERS, DIVES, HOVERS, SIGNALS, HOVERS, GATHERS, HOVERS, SIGNALS] },
        Stage { standing: 0, pace: 1.0, steps: &[HOVERS, SIGNALS, HOVERS, DIVES, HOVERS, SIGNALS, HOVERS, GATHERS] },
    ],
    aside: &[LANDS, WONDERS, SITS],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: NO_SHELTER,
    rule: Some(asks_and_counts),
    besides: Some(|play, tick| {
        let asks = FIREFLY.step(*play).is_some_and(|s| s.moves == SIGNALS.moves) && play.from <= tick;
        let (knocks, lit) = play.talk.knocks(play.notes[0] as u32, tick);
        let heard = if let Knocking::Listens { heard } = play.talk.does { heard } else { 0 };
        Besides::Signal(asks.then_some((play.notes[0] as u32, knocks, heard, lit)))
    }),
    ..PLAIN
};

const HOVERS: Step = Step { lasts: 230, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// Four flashes at most, twice in the last stage, then as long as one may take to answer: cut short once
/// she knows.
const SIGNALS: Step = Step { lasts: 8 * KNOCK_EVERY + 4 * KNOCK_WAITS, moves: Move::Rule(1), ..HOVERS };
const DIVES: Step = Step { lasts: 330, moves: Move::Rule(2), warns: true, ..HOVERS };
const SOWS: Step = Step { lasts: 260, moves: Move::Rule(3), warns: true, ..HOVERS };
const GATHERS: Step = Step { lasts: 400, moves: Move::Rule(4), warns: true, ..HOVERS };
const LANDS: Step = Step { lasts: LANDING, moves: Move::Rule(5), warns: true, ..HOVERS };
const WONDERS: Step = Step { lasts: 810, moves: Move::Rule(6), ..HOVERS };
/// After a dive.
const SITS: Step = Step { lasts: 342, moves: Move::Rule(7), ..HOVERS };

const LANDING: u64 = 171;
const SHOWS: u64 = 171;
const LAND_ON: f32 = 44.0;
const DIVE_HALF: f32 = 17.0;
const DIVE_SPEED: f32 = 1.5;
const FLY: f32 = 0.55;
const NEAR: f32 = 84.0;
const SPARK: Shot = Shot { color: 1, speed: 0.7, radius: 4.0, waits: 72, bounces: 0 };

/// `notes[0]`: how many times she flashes; `notes[1]`: whether she already changed her mind. `talk`: her
/// signal, and what she heard back. `runs[0]`: where she is, and dives to; `aimed`: where she lands.
fn asks_and_counts(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let k = arena.first_standing(&[LEFT, RIGHT]);
    let step = FIREFLY.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, IN_FLIGHT);
        arena.puts_a_body(0, play.runs[0].at, play.swings, true);
    }
    let bare = is(6) || is(7);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    if is(6) || is(7) {
        arena.take_the_pose(0, if is(6) { PUZZLED + k } else { SITTING + k });
        if tick + 1 >= play.until {
            arena.take_the_pose(0, IN_FLIGHT + k);
            arena.puts_a_body(0, c, play.swings, true);
            // Up there it would not change its ways by itself.
            play.stage = arena.stage_of(&FIREFLY);
        }
        return;
    }

    if is(1) {
        if since == 0 {
            play.notes = [2 + (arena.somewhere() % 2) as i32 + i32::from(k > 0), 0, 0, 0];
            play.talk = Talk::new(tick);
        }
        let times = play.notes[0] as u32;
        events.knocked += u32::from(play.talk.strikes(times, tick));
        play.talk.hears(times, arena.is_a_key_down(), true, tick);
        match play.talk.does {
            // In the last stage she changes her mind, once: only what she says last counts.
            Knocking::Listens { heard: 0 } if k == 2 && play.notes[1] == 0 => {
                play.notes[0] = 2 + (times as i32 - 1) % 3;
                play.notes[1] = 1;
                play.talk = Talk::new(tick + 1);
            }
            Knocking::Heard => {
                play.aimed = arena.spot_for(0, me);
                arena.strike_there(play.aimed, LAND_ON, LANDING);
                play.goes_on_to(ASIDE, tick, LANDS.lasts);
                return;
            }
            Knocking::Rests => {
                play.until = tick + 1;
                return;
            }
            // While she waits, from the second stage on, she sows.
            Knocking::Listens { .. } if k == 1 && tick == play.talk.since + 40 => arena.ring_from(c, 8, SPARK),
            _ => {}
        }
    }
    if is(2) && since == 0 {
        arena.settle_a_run(play, 0, 40);
        let to = arena.on_to_the_wall(c, play.runs[0].to);
        arena.call_strike(Zone::Lane { from: c, to, half: DIVE_HALF }, SHOWS);
    }
    if is(3) && since == 162 {
        arena.ring_from(c, 10, SPARK);
    }
    if is(4) && since < 270 && since.is_multiple_of(90) {
        arena.strike_the_player(30.0, 60, 180);
    }

    // Where she is, aloft all the while.
    if tick.is_multiple_of(3) {
        let lit = is(1) && play.talk.knocks(play.notes[0] as u32, tick).1;
        let pose = if is(2) {
            DIVING
        } else if lit {
            LAMP_LIT
        } else {
            IN_FLIGHT
        };
        arena.take_the_pose(0, pose + k);
        let (at, wants) = if is(2) {
            let run = play.runs[0];
            let on = if since >= SHOWS { run.on_by(3.0 * DIVE_SPEED).0 } else { c };
            (on, (run.to.1 - run.at.1).atan2(run.to.0 - run.at.0))
        } else if is(5) {
            let left = (LANDING.saturating_sub(since) as f32 / 3.0).max(1.0);
            ((c.0 + (play.aimed.0 - c.0) / left, c.1 + (play.aimed.1 - c.1) / left), to_me)
        } else {
            let far = (me.0 - c.0).hypot(me.1 - c.1).max(1.0);
            // She keeps her distance, and goes round a little.
            let way = if far > NEAR + 8.0 {
                to_me
            } else if far < NEAR - 20.0 {
                to_me + PI
            } else {
                to_me + 1.6
            };
            let by = if is(1) { 1.0 } else { 3.0 } * FLY;
            (arena.spot_for(0, (c.0 + by * way.cos(), c.1 + by * way.sin())), to_me)
        };
        let is_still = is(2) && (play.runs[0].to.0 - at.0).hypot(play.runs[0].to.1 - at.1) < 2.0;
        if !is_still {
            play.swings += turn(play.swings, wants).clamp(-0.12, 0.12);
        }
        play.runs[0].at = at;
        arena.puts_a_body(0, at, play.swings, true);
    }
    if is(5) && tick + 1 >= play.until {
        // On the ground, her front the way she came: one goes round her.
        play.runs[0].at = play.aimed;
        arena.take_the_pose(0, PUZZLED + k);
        arena.puts_a_body(0, play.aimed, play.swings, false);
        play.runs[0].at = arena.point_of(0);
        play.goes_on_to(ASIDE + 1, tick, WONDERS.lasts);
    }
    if is(2) && tick + 1 >= play.until {
        arena.take_the_pose(0, SITTING + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
        play.runs[0].at = arena.point_of(0);
        play.goes_on_to(ASIDE + 2, tick, SITS.lasts);
    }
}
