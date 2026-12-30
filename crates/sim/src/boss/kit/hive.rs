// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hive, level 87: its hole is always open, for a small step. What is at its end wants a color that the
//! small voice does not have: one sings through the leaves. She who dances before it says where they will fly.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_specks_in};
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;

const WAX: &str = "wax";
const BROOD: &str = "brood";
const CELL: &str = "her majesty's cell";
const OPEN: &[&str] = &[WAX, BROOD, CELL];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 150.0,
        'r' => 220.0,
        _ => 38.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        // What does not show is right behind the end of the hole.
        reads: |rows| with_specks_in(rows, &[('b', BEHIND), ('r', BEHIND), ('g', BEHIND)]),
        pivots: vec![POINT],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(WAX, 'b', ALL, Role::Limb),
                Piece::new(BROOD, 'r', ALL, Role::Limb),
                Piece::new(CELL, 'g', ALL, Role::Core),
                Piece::new("straw", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}
const BEHIND: Rect = (40, 28, 58, 109);
const POINT: (f32, f32) = (49.0, 46.0);

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-hive/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    RED "shape-red";
    GREEN "shape-green";
    HUMS "shape-hums";
    HUMS_RED "shape-hums-red";
    HUMS_GREEN "shape-hums-green";
    COMB "shape-comb";
    COMB_RED "shape-comb-red";
    COMB_GREEN "shape-comb-green";
}
/// By number, the first of three, one for each stage.
const QUIET: usize = 0;
const HUMMING: usize = 3;
const COMB_OUT: usize = 6;

pub(crate) static HIVE: Recipe = Recipe {
    name: "THE HIVE",
    epithet: "she drew you a map",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-hive/shape.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-hive/shape.txt")),
    poses: &[
        (0, &RED),
        (0, &GREEN),
        (0, &HUMS),
        (0, &HUMS_RED),
        (0, &HUMS_GREEN),
        (0, &COMB),
        (0, &COMB_RED),
        (0, &COMB_GREEN),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[RESTS, FAR, RESTS, GUARDS, RESTS, NEAR] },
        Stage { standing: 2, pace: 1.0, steps: &[RESTS, TWO_MAPS, RESTS, NEAR, RESTS, GUARDS] },
        Stage { standing: 0, pace: 1.0, steps: &[RESTS, TWO_MAPS, RESTS, GUARDS, FAR, RESTS, NEAR] },
    ],
    aside: &[PUSHES_OUT],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    along_a_wall: true,
    room: RoomOf {
        larger: true,
        laid: &[
            strip(Laid::Clipped(SHOT_LEVELS[2]), (-11, -5), (-3, 3)),
            strip(Laid::Clipped(SHOT_LEVELS[1]), (3, -5), (11, 3)),
            // Nobody flies in: waves do.
            strip(Laid::Brook, (-1, -12), (1, -10)),
        ],
        ..NO_SHELTER
    },
    rule: Some(dances_the_way),
    besides: Some(|play, tick| Besides::Garden(dance(play, tick))),
    ..PLAIN
};

const RESTS: Step = Step { lasts: 380, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// The dance of what is far: a run, that way; the swarm goes there, and comes back.
const FAR: Step = Step { lasts: SHOWS + BACK + 20, moves: Move::Rule(1), warns: true, ..RESTS };
/// Two of them, one after the other.
const TWO_MAPS: Step = Step { lasts: SHOWS + BACK + SECOND + 20, moves: Move::Rule(2), warns: true, ..RESTS };
/// A round: what is near.
const NEAR: Step = Step { lasts: 230, moves: Move::Rule(3), warns: true, ..RESTS };
const GUARDS: Step = Step { lasts: 380, moves: Move::Rule(4), warns: true, ..RESTS };
/// A piece of comb on the board.
const PUSHES_OUT: Step = Step { lasts: 450, moves: Move::Rule(5), ..RESTS };

const SHOWS: u64 = 180;
/// How long after they came by they come back; how long after a map the second one is drawn.
const BACK: u64 = 144;
const SECOND: u64 = 150;
const SWARM: f32 = 23.0;
/// The mouth of its hole, from its point, before it.
const MOUTH: f32 = 46.0;
const ROUND: (f32, f32) = (36.0, 100.0);
const GUARD: Shot = Shot { color: 0, speed: 0.8, radius: 4.5, waits: 20, bounces: 0 };

/// `left`: the mouth of its hole; `runs[0]`, `runs[1]`: from there to where the swarm goes, by map; `each`: the
/// tick each map began.
fn dance(play: &Play, tick: u64) -> Option<GardenSight> {
    let step = HIVE.step(*play).filter(|_| play.left != (0.0, 0.0));
    let since = tick.saturating_sub(play.from);
    let rounds = step.is_some_and(|s| s.moves == Move::Rule(3)) && since < SHOWS;
    let maps = [0, 1].map(|n| (play.each[n], play.runs[n]));
    // Only from what is far do they come back.
    let is_far = step.is_some_and(|s| s.moves == Move::Rule(1));
    let of = |k: usize| (tick.saturating_sub(maps[k].0.from), maps[k].1);
    // Out there in a third of a second, whole; then back.
    let swarm = [0, 1].into_iter().filter(|&k| maps[k].0.from > 0).find_map(|k| {
        let (gone, run) = of(k);
        let share = match gone.checked_sub(SHOWS)? {
            t @ 0..=60 => t as f32 / 60.0,
            t if is_far && (BACK..BACK + 60).contains(&t) => 1.0 - (t - BACK) as f32 / 60.0,
            _ => return None,
        };
        Some((run.at.0 + share * (run.to.0 - run.at.0), run.at.1 + share * (run.to.1 - run.at.1)))
    });
    // The last map she drew that is not flown yet.
    let runs = [1, 0].into_iter().filter(|&k| maps[k].0.from > 0 && of(k).0 < SHOWS).map(|k| maps[k].1);
    let way = runs.map(|run| (run.to.1 - run.at.1).atan2(run.to.0 - run.at.0)).next();
    Some(GardenSight::Dance { mouth: play.left, front: play.swings, way, rounds, swarm })
}

fn dances_the_way(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[WAX, BROOD]);
    let step = HIVE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    play.swings = front;
    let mouth = (c.0 + MOUTH * front.cos(), c.1 + MOUTH * front.sin());
    play.left = mouth;
    let Some(_) = step else { return };

    let map = |arena: &mut Arena, play: &mut Play, n: usize, ahead: u64| {
        let to = arena.on_to_the_wall(mouth, arena.player_soon_at(ahead));
        play.runs[n].at = mouth;
        play.runs[n].to = to;
        play.each[n] = super::Does { what: 1, from: tick, until: 0 };
        arena.call_strike(Zone::Lane { from: mouth, to, half: SWARM }, SHOWS);
    };
    if since == 0 {
        arena.take_the_pose(
            0,
            if is(5) {
                COMB_OUT
            } else if is(0) {
                QUIET
            } else {
                HUMMING
            } + k,
        );
        play.each[0].from = 0;
        play.each[1].from = 0;
    } else if tick.is_multiple_of(9) && !is(5) {
        // What broke meanwhile shows.
        arena.take_the_pose(0, if is(0) { QUIET } else { HUMMING } + k);
    }
    if is(1) || is(2) {
        if since == 0 {
            map(arena, play, 0, 40);
        }
        if is(2) && since == SECOND {
            map(arena, play, 1, 60);
        }
        for n in 0..2 {
            // Back the way they went.
            if is(1) && play.each[n].from > 0 && tick == play.each[n].from + BACK {
                let run = play.runs[n];
                arena.call_strike(Zone::Lane { from: run.at, to: run.to, half: SWARM }, SHOWS);
            }
        }
        if tick + 1 >= play.until {
            play.goes_on_to(ASIDE, tick, PUSHES_OUT.lasts);
        }
        return;
    }
    if is(3) && since == 0 {
        arena.call_strike(Zone::Ring { at: c, inner: ROUND.0, outer: ROUND.1 }, SHOWS);
    }
    if is(4) && since >= 162 && (since - 162).is_multiple_of(40) && since < 162 + 160 {
        let far = (me.0 - mouth.0).hypot(me.1 - mouth.1).max(1.0);
        let n = (since - 162) / 40;
        // One after the other, each where one goes by then.
        let at = arena.player_soon_at(20 * n);
        let from = (mouth.0 + 12.0 * (at.0 - mouth.0) / far, mouth.1 + 12.0 * (at.1 - mouth.1) / far);
        arena.throw_there(from, at, Shot { color: k.min(2), ..GUARD });
    }
}
