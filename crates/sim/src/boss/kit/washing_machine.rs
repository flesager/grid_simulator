// SPDX-License-Identifier: GPL-3.0-or-later
//! The Washing Machine, level 91: its floor turns with three heaps of washing on it. It spins well because the
//! three weigh the same. Red dries one: the load is uneven, and it knocks itself over.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, SilenceSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{FRAC_PI_2, TAU};

const PARTS: &[&str] = &["tap", "hose", "motor"];

/// Many times those of others: shut, as it is first drawn, they are but specks, and their size counts.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 700.0,
        'g' => 520.0,
        _ => 200.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(39.0, 34.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(PARTS[0], 'b', ALL, Role::Limb),
                Piece::new(PARTS[1], 'g', ALL, Role::Limb),
                Piece::new(PARTS[2], 'r', ALL, Role::Core),
                Piece::new("tub", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-washing-machine/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || drawn(shape!($file)), ..PLAIN };)*
        const POSES: &[(usize, &Recipe)] = &[$((0, &$name)),*];
    };
}
poses! {
    WASHES_GREEN "shape-green";
    WASHES_RED "shape-red";
    LID "shape-hangs";
    LID_GREEN "shape-hangs-green";
    LID_RED "shape-hangs-red";
    TIPPED "shape-tipped";
    TIPPED_GREEN "shape-tipped-green";
    TIPPED_RED "shape-tipped-red";
}
/// Its drawings, the first of three: one for each part that is gone.
const WASHING: usize = 0;
const LID_OPEN: usize = 3;
const ON_ITS_SIDE: usize = 6;

pub(crate) static WASHING_MACHINE: Recipe = Recipe {
    name: "THE WASHING MACHINE",
    epithet: "nobody has come for the washing",
    blueprint: || drawn(shape!("shape")),
    medal: Some(shape!("shape-hangs")),
    poses: POSES,
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WASHES, SPINS, STOPS] },
        Stage { standing: 2, pace: 1.0, steps: &[WASHES, SPINS, STOPS] },
        Stage { standing: 0, pace: 1.0, steps: &[WASHES, SPINS, STOPS] },
    ],
    aside: &[TIPS, HANGS],
    keeps_aside: true,
    helpless: 1.2,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: PARTS,
    room: NO_SHELTER,
    rule: Some(does_the_washing),
    besides: Some(|play, tick| Besides::Silence(sight(play, tick))),
    ..PLAIN
};

const WASHES: Step = Step { lasts: 540, moves: Move::Rule(0), does: &[], open: PARTS, warns: false, yields: false };
const SPINS: Step = Step { lasts: SHAKES + 360, moves: Move::Rule(1), warns: true, ..WASHES };
const STOPS: Step = Step { lasts: SLAPS + 2, moves: Move::Rule(2), warns: true, ..WASHES };
/// Over, its lid open.
const TIPS: Step = Step { lasts: 810, moves: Move::Rule(3), ..WASHES };
const HANGS: Step = Step { lasts: 306, moves: Move::Rule(4), ..WASHES };

const SHAKES: u64 = 198;
const SLAPS: u64 = 234;
/// How far from the middle the heaps are, how far the floor goes; how fast it turns, in radians a tick, washing
/// and spinning.
const HEAPS: f32 = 72.0;
const RIM: f32 = 104.0;
const TURNS: f32 = 0.0049;
const SPUN: f32 = 0.05;
/// It strikes all that is nearer as it starts to spin, then blows one to the wall; all that is farther as it stops.
const INSIDE: f32 = 62.0;
const OUTSIDE: f32 = 88.0;
const PUSH: f32 = 0.7;
/// How high red has to be at a heap, squared, and for how many ticks, for it to be dry.
const WARM: f32 = 0.004;
const DRIES: f32 = 230.0;
const BUBBLE: Shot = Shot { color: 0, speed: 0.6, radius: 5.0, waits: 0, bounces: 0 };
const SOCK: Shot = Shot { color: 1, speed: 0.8, radius: 5.0, waits: 0, bounces: 0 };

fn heap(c: (f32, f32), turned: f32, n: usize) -> (f32, f32) {
    let way = turned + n as f32 * TAU / 3.0;
    (c.0 + HEAPS * way.cos(), c.1 + HEAPS * way.sin())
}

fn sight(play: &Play, tick: u64) -> Option<SilenceSight> {
    let c = play.runs[0].at;
    let step = WASHING_MACHINE.step(*play)?.moves;
    let since = tick.saturating_sub(play.from) as f32;
    (c != (0.0, 0.0)).then(|| SilenceSight::Washing {
        at: c,
        turned: play.swings,
        heaps: [0, 1, 2].map(|n| (heap(c, play.swings, n), (play.runs[n].to.0 / DRIES).min(1.0))),
        spins: if step == Move::Rule(1) { (since / SHAKES as f32).min(1.0) } else { 0.0 },
    })
}

/// `runs[0].at`: its middle; `runs[..3].to.0`: for how long each heap was warm; `swings`: how far the floor turned;
/// `notes[0]`: whether the load is uneven.
fn does_the_washing(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&PARTS[..2]);
    let step = WASHING_MACHINE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let c = arena.middle_of_the_lair();
    if play.runs[0].at == (0.0, 0.0) {
        play.runs[0].at = c;
        arena.puts_a_body(0, c, FRAC_PI_2, false);
    }
    play.lays_bare(PARTS.len(), is(3) || is(4), tick);
    if step.is_none() {
        return;
    }
    let me = arena.player_soon_at(0);
    let dry = (0..3).filter(|&n| play.runs[n].to.0 >= DRIES).count();
    let way = if k == 1 { -1.0 } else { 1.0 };

    if is(3) || is(4) {
        if since == 0 && is(3) {
            // To the front it falls; its parts hang out on the side one is on.
            arena.take_the_pose(0, ON_ITS_SIDE + k);
            arena.puts_a_body_as(0, c, FRAC_PI_2, me.0 < c.0);
        }
        if tick.is_multiple_of(3) {
            arena.take_the_pose(0, if is(3) { ON_ITS_SIDE } else { LID_OPEN } + k);
        }
        if is(4) && play.stage > 0 && since > 0 && since.is_multiple_of(72) && since <= 216 {
            arena.throw_at_the_player(SOCK);
        }
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&WASHING_MACHINE);
            if is(3) {
                // It fills up, and everything is wet again.
                (0..3).for_each(|n| play.runs[n].to.0 = 0.0);
            }
            arena.take_the_pose(0, WASHING + k);
            arena.puts_a_body(0, c, FRAC_PI_2, false);
        }
        return;
    }

    for n in 0..3 {
        if play.runs[n].to.0 < DRIES && arena.sung_there(heap(c, play.swings, n), (15.0, 15.0), SHOT_LEVELS[2]) > WARM {
            play.runs[n].to.0 += 1.0;
        }
    }
    let hops = is(1) && play.notes[0] == 1;
    if is(0) {
        play.swings += way * TURNS;
        arena.turns_round(c, way * TURNS, RIM);
        if since == 200 {
            // A gap that goes on with the floor.
            for n in 0..10 {
                let out = play.swings + 0.6 + n as f32 * TAU / 10.0;
                if turn(play.swings, out).abs() > 0.65 {
                    arena.throw_out(c, out, 36.0, BUBBLE);
                }
            }
        }
        if play.stage == 2 && since == 360 {
            play.until = tick + 1;
        }
    }
    if is(1) {
        if since == 0 {
            play.notes[0] = i32::from(dry == 1 || dry == 2);
            if play.notes[0] == 0 {
                arena.call_strike(Zone::Disc { at: c, radius: INSIDE }, SHAKES);
            }
        }
        play.swings += way * TURNS.max(SPUN * (since as f32 / SHAKES as f32).min(1.0));
        if play.notes[0] == 1 && since >= SHAKES {
            play.notes[0] = 0;
            play.goes_on_to(ASIDE, tick, TIPS.lasts);
            return;
        }
        if since >= SHAKES {
            arena.pushes_out(c, PUSH);
        }
    }
    if is(2) {
        if since == 0 {
            arena.call_strike(Zone::Ring { at: c, inner: OUTSIDE, outer: 400.0 }, SLAPS);
        }
        if since >= SLAPS {
            arena.take_the_pose(0, LID_OPEN + k);
            play.goes_on_to(ASIDE + 1, tick, HANGS.lasts);
            return;
        }
    }
    if tick.is_multiple_of(3) {
        arena.take_the_pose(0, WASHING + k);
        // A knock, two, three.
        let jumps = if hops && since % 60 < 12 { 3.0 } else { 0.0 };
        arena.puts_a_body(0, (c.0 + jumps, c.1), FRAC_PI_2, false);
    }
}
