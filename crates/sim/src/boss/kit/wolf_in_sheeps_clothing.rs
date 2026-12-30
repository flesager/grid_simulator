// SPDX-License-Identifier: GPL-3.0-or-later
//! The Wolf in Sheep's Clothing, level 82: one of the flock is he, and the coats are all the same. They bleat
//! one after the other, all in blue: a sheep has a small step, he has a broad one. Fire at that one.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Stage, Step};
use crate::arena::{Arena, Events, GardenSight, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks};
use crate::footprint::Side;
use crate::structure::Rect;
use crate::tuning::SHOT_LEVELS;
use std::f32::consts::{PI, TAU};

const EAR: &str = "ear";
const BACK: &str = "back";
const BELLY: &str = "belly";
const OPEN: &[&str] = &[EAR, BACK, BELLY];
/// The sheep, by body from 1 on.
const SHEEP: [&str; 5] = ["first sheep", "second sheep", "third sheep", "fourth sheep", "last sheep"];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 34.0,
        'g' => 26.0,
        _ => 15.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-wolf-in-sheeps-clothing/", $file, ".txt"))
    };
}

fn wolf(at: Rect) -> Vec<Piece> {
    vec![
        Piece::new(EAR, 'b', at, Role::Limb),
        Piece::new(BACK, 'g', at, Role::Limb),
        Piece::new(BELLY, 'r', at, Role::Core),
        Piece::new("coat", '#', at, Role::Armor),
    ]
}

macro_rules! he {
    ($($name:ident $at:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, "bgr"),
                pivots: vec![$at],
                ..Blueprint::new(shape!($file), wolf(ALL), strength)
            },
            ..PLAIN
        };)*
    };
}
macro_rules! they {
    ($($name:ident $k:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                pivots: vec![FLEECE],
                ..Blueprint::new(shape!($file), vec![Piece::new(SHEEP[$k], '#', ALL, Role::Armor)], strength)
            },
            ..PLAIN
        };)*
    };
}
const CHEST: (f32, f32) = (34.0, 40.0);
const FLEECE: (f32, f32) = (22.0, 24.0);
he! {
    BARE_GREEN CHEST "shape-bare-green";
    BARE_RED CHEST "shape-bare-red";
    TRIPS CHEST "shape-trips";
    TRIPS_GREEN CHEST "shape-trips-green";
    TRIPS_RED CHEST "shape-trips-red";
    RUNS_OFF CHEST "shape";
    RUNS_OFF_GREEN CHEST "shape-green";
    RUNS_OFF_RED CHEST "shape-red";
    DRESSED FLEECE "shape-sheep";
    DRESSED_STEP FLEECE "shape-sheep-2";
    DRESSED_BLEATS FLEECE "shape-sheep-bleats";
    LIP FLEECE "shape-sheep-lip";
    JUMPS FLEECE "shape-sheep-jumps";
}
they! {
    FIRST_STEP 0 "shape-sheep-2";
    FIRST_BLEATS 0 "shape-sheep-bleats";
    FIRST_BOLTS 0 "shape-sheep-bolts";
    SECOND_STEP 1 "shape-sheep-2";
    SECOND_BLEATS 1 "shape-sheep-bleats";
    SECOND_BOLTS 1 "shape-sheep-bolts";
    THIRD_STEP 2 "shape-sheep-2";
    THIRD_BLEATS 2 "shape-sheep-bleats";
    THIRD_BOLTS 2 "shape-sheep-bolts";
    FOURTH_STEP 3 "shape-sheep-2";
    FOURTH_BLEATS 3 "shape-sheep-bleats";
    FOURTH_BOLTS 3 "shape-sheep-bolts";
    FIFTH_STEP 4 "shape-sheep-2";
    FIFTH_BLEATS 4 "shape-sheep-bleats";
    FIFTH_BOLTS 4 "shape-sheep-bolts";
}
/// His drawings, by number, the first of three for each stage; then those in his coat.
const NAKED: usize = 0;
const TRIPPED: usize = 3;
const WITH_HIS_COAT: usize = 6;
const AS_A_SHEEP: usize = 9;
const BLEATS: usize = 2;
const BOLTS: usize = 3;
const TOOTH: usize = 12;
const LEAPS: usize = 13;

/// Where each lies at first in the drawing of them all: he, then they.
const SIZE: (usize, usize) = (202, 92);
const PLACES: [(usize, usize); 6] = [(34, 40), (86, 24), (132, 24), (178, 24), (86, 70), (132, 70)];

pub(crate) static WOLF_IN_SHEEPS_CLOTHING: Recipe = Recipe {
    name: "THE WOLF IN SHEEP'S CLOTHING",
    epithet: "a coat is not a step",
    blueprint: || {
        let mut pieces = wolf((0, 0, 64, SIZE.1));
        for (k, &(x, y)) in PLACES[1..].iter().enumerate() {
            pieces.push(Piece::new(SHEEP[k], '#', (x - 22, y - 24, x + 22, y + 22), Role::Armor).of_body(k + 1));
        }
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&with_specks(rows, "bgr"), PLACES[0], PLACES[0]);
                let sheep = rows_of(shape!("shape-sheep"));
                PLACES[1..].iter().for_each(|&at| all.lay(&sheep, (22, 24), at));
                all.rows()
            },
            pivots: PLACES.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            away: &[SHEEP[3], SHEEP[4]],
            ..Blueprint::new(shape!("shape-bare"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-trips")),
    poses: &[
        (0, &BARE_GREEN),
        (0, &BARE_RED),
        (0, &TRIPS),
        (0, &TRIPS_GREEN),
        (0, &TRIPS_RED),
        (0, &RUNS_OFF),
        (0, &RUNS_OFF_GREEN),
        (0, &RUNS_OFF_RED),
        (0, &DRESSED),
        (0, &DRESSED_STEP),
        (0, &DRESSED_BLEATS),
        (0, &LIP),
        (0, &JUMPS),
        (1, &FIRST_STEP),
        (1, &FIRST_BLEATS),
        (1, &FIRST_BOLTS),
        (2, &SECOND_STEP),
        (2, &SECOND_BLEATS),
        (2, &SECOND_BOLTS),
        (3, &THIRD_STEP),
        (3, &THIRD_BLEATS),
        (3, &THIRD_BOLTS),
        (4, &FOURTH_STEP),
        (4, &FOURTH_BLEATS),
        (4, &FOURTH_BOLTS),
        (5, &FIFTH_STEP),
        (5, &FIFTH_BLEATS),
        (5, &FIFTH_BOLTS),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[GRAZE, RUN, GRAZE, JUMP] },
        Stage { standing: 2, pace: 1.0, steps: &[GRAZE, CROWD, RUN, GRAZE, JUMP] },
        Stage { standing: 0, pace: 1.0, steps: &[GRAZE, RUN, GRAZE, CROWD, JUMP] },
    ],
    aside: &[BARED, TRIP, RUN_ABOUT],
    keeps_aside: true,
    helpless: 2.0,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: NO_SHELTER,
    rule: Some(hides_among_them),
    besides: Some(|play, _| Besides::Garden((play.aside() == Some(0)).then_some(GardenSight::Coat { at: play.left }))),
    ..PLAIN
};

const GRAZE: Step = Step { lasts: 930, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// Side by side, from wall to wall; one place is free.
const RUN: Step = Step { lasts: GATHERS + SHOWS + 200, moves: Move::Rule(1), warns: true, ..GRAZE };
/// Round where one is, and closer.
const CROWD: Step = Step { lasts: 300, moves: Move::Rule(2), warns: true, ..GRAZE };
const JUMP: Step = Step { lasts: SHOWS + 6, moves: Move::Rule(3), warns: true, ..GRAZE };
/// The coat flew off.
const BARED: Step = Step { lasts: 810, moves: Move::Rule(4), ..GRAZE };
/// Over the hem of it.
const TRIP: Step = Step { lasts: 320, moves: Move::Rule(5), ..GRAZE };
const RUN_ABOUT: Step = Step { lasts: 330, moves: Move::Rule(6), ..GRAZE };

const SHOWS: u64 = 171;
const GATHERS: u64 = 140;
/// One bleats every so many ticks; for how long its mouth is open; how high the ring is, how many waves.
const BLEATS_EVERY: u64 = 155;
const MOUTH_OPEN: u64 = 60;
const RING: f32 = 4.0;
/// How long one has to fire at him, or at a sheep, in ticks.
const ENOUGH: i32 = 144;
const AMBLES: f32 = 0.45;
const RUNS: f32 = 1.4;
const FREE: f32 = 44.0;
const LANDS: f32 = 40.0;
/// Places in the room, as shares of its half: more than there are of them.
const SPOTS: [(f32, f32); 8] =
    [(-0.72, -0.62), (0.0, -0.66), (0.72, -0.62), (0.74, 0.1), (0.7, 0.68), (0.0, 0.66), (-0.7, 0.68), (-0.74, 0.1)];

/// `runs`: where each of the six is, and goes; `notes[0]`: the turn of their places; `notes[1]`: how long he was
/// fired at, `acts[3..]` each sheep; `each`: the tick each bleated; `left`: his coat, or the middle of a crowd;
/// `aimed`: the free place, from where to where down the room.
fn hides_among_them(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_left(&[EAR, BACK]);
    let step = WOLF_IN_SHEEPS_CLOTHING.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    let count = if play.stage == 0 { 4 } else { 6 };
    if play.runs[0].at == (0.0, 0.0) {
        for b in 0..6 {
            play.runs[b].at = arena.point_of(b);
            play.runs[b].to = play.runs[b].at;
        }
        arena.take_the_pose(0, AS_A_SHEEP);
    }
    let bare = is(4) || is(5);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let (m, (wide, high)) = (arena.middle_of_the_lair(), arena.size_of_the_lair());

    if since == 0 && (is(0) || is(6)) {
        // Each to a place of its own; nobody keeps the one it had.
        play.notes[0] = (play.notes[0] + 1 + (arena.somewhere() % 6) as i32) % 8;
        for b in 0..count {
            let (x, y) = SPOTS[(b * 5 + play.notes[0] as usize) % 8];
            play.runs[b].to = (m.0 + 0.5 * wide * x, m.1 + 0.5 * high * y);
        }
    }

    if is(4) || is(5) {
        arena.take_the_pose(0, if is(4) { NAKED } else { TRIPPED } + k);
        if tick + 1 >= play.until {
            play.stage = arena.stage_of(&WOLF_IN_SHEEPS_CLOTHING);
            play.goes_on_to(ASIDE + 2, tick, RUN_ABOUT.lasts);
        }
        return;
    }

    // Fired at for long enough: he is told by his coat no more; a sheep bolts, through who did it.
    if is(0) {
        let far = |b: usize| (play.runs[b].at.0 - me.0).hypot(play.runs[b].at.1 - me.1);
        let shot = (0..count).filter(|&b| arena.is_fired_at(play.runs[b].at, 17.0));
        let shot = shot.min_by(|&a, &b| far(a).total_cmp(&far(b)));
        play.notes[1] = (play.notes[1] + if shot == Some(0) { 1 } else { -1 }).max(0);
        for b in 1..count {
            let felt = &mut play.acts[b + 2];
            *felt = if shot == Some(b) { *felt + 1 } else { felt.saturating_sub(1) };
            if *felt >= ENOUGH as u64 {
                *felt = 0;
                arena.strike_the_player(24.0, 40, SHOWS);
                play.runs[b].to = (2.0 * m.0 - play.runs[b].at.0, 2.0 * m.1 - play.runs[b].at.1);
                play.each[b].until = tick + 120;
            }
        }
        if play.notes[1] >= ENOUGH {
            play.notes[1] = 0;
            let at = arena.within_the_walls(play.runs[0].at, 40.0);
            play.runs[0].at = at;
            let to_me = (me.1 - at.1).atan2(me.0 - at.0);
            play.left = arena.within_the_walls((at.0 - 52.0 * to_me.cos(), at.1 - 52.0 * to_me.sin()), 18.0);
            arena.take_the_pose(0, NAKED + k);
            arena.puts_a_body(0, at, to_me, false);
            play.begins(ASIDE, tick + 1, BARED.lasts);
            return;
        }
        if since % BLEATS_EVERY == 30 {
            // One after the other, in an order nobody knows.
            let b = ((since / BLEATS_EVERY) as usize * if count == 6 { 5 } else { 3 } + play.notes[0] as usize) % count;
            play.each[b].from = tick;
            let way = arena.front_of(b);
            let mouth = (b, way);
            // In the last stage their colors say nothing any more.
            let red = k == 2 && (arena.somewhere() >> 3).is_multiple_of(2);
            let color = SHOT_LEVELS[if red { 2 } else { 0 }];
            if b == 0 {
                arena.sing_a_ring(mouth, SHOT_LEVELS[2], color, (RING, 2.0));
            } else {
                arena.sing_a_ring(mouth, SHOT_LEVELS[0], color, (RING, 3.0));
            }
        }
    }

    let left = (play.until - tick).max(1) as f32;
    let mut speeds = [AMBLES; 6];
    if is(0) {
        // One stops to bleat: walking on, it would tread on what it sings.
        let bleats = |b: usize| play.each[b].from > 0 && tick < play.each[b].from + MOUTH_OPEN;
        (0..6).filter(|&b| bleats(b)).for_each(|b| speeds[b] = 0.0);
    }
    if is(6) {
        // All there at the same time.
        for (b, speed) in speeds.iter_mut().enumerate().take(count) {
            let run = play.runs[b];
            *speed = ((run.to.0 - run.at.0).hypot(run.to.1 - run.at.1) / left).min(2.0);
        }
    }
    if is(1) {
        // From the wall that is the farther from the ship.
        let side = if since == 0 { if me.0 > m.0 { -1.0 } else { 1.0 } } else { play.way as f32 };
        let (top, start) = (m.1 - 0.5 * high, m.0 + side * (0.5 * wide - 26.0));
        let row = (high - FREE) / count as f32;
        if since == 0 {
            play.way = side as i64;
            let mut free = (arena.somewhere() % (count as u64 + 1)) as usize;
            // Never where one is already.
            let is_there = |free: usize| (me.1 - top - free as f32 * row - FREE / 2.0).abs() < FREE / 2.0 + 8.0;
            if is_there(free) {
                free = (free + 2) % (count + 1);
            }
            play.aimed = (top + free as f32 * row, top + free as f32 * row + FREE);
            for b in 0..count {
                let n = (b * if count == 6 { 5 } else { 3 } + play.notes[0] as usize) % count;
                let y = top + (n as f32 + 0.5) * row + if n >= free { FREE } else { 0.0 };
                play.runs[b].to = (start, y);
            }
        }
        if since < GATHERS {
            let left = (GATHERS - since) as f32;
            for (b, speed) in speeds.iter_mut().enumerate().take(count) {
                let run = play.runs[b];
                *speed = (run.to.0 - run.at.0).hypot(run.to.1 - run.at.1) / left;
            }
        } else {
            speeds = [if since >= GATHERS + SHOWS { RUNS } else { 0.0 }; 6];
        }
        if since == GATHERS {
            let end = m.0 - side * 0.5 * wide;
            for (low, up) in [(top, play.aimed.0), (play.aimed.1, top + high)] {
                if up - low > 4.0 {
                    let y = (low + up) / 2.0;
                    let from = (m.0 + side * 0.5 * wide, y);
                    arena.call_strike(Zone::Lane { from, to: (end, y), half: (up - low) / 2.0 }, SHOWS);
                }
            }
            for b in 0..count {
                play.runs[b].to.0 = end + side * 26.0;
            }
        }
        let over = since > GATHERS + SHOWS && (play.runs[0].at.0 - play.runs[0].to.0).abs() < 2.0;
        if over || tick + 1 >= play.until {
            trips(arena, play, me, k, tick);
            return;
        }
    }
    if is(2) {
        if since == 0 {
            play.left = me;
            play.swings = (m.1 - me.1).atan2(m.0 - me.0);
            arena.call_strike(Zone::Disc { at: me, radius: 46.0 }, 200);
        }
        let close = 74.0 - 34.0 * (since as f32 / 200.0).min(1.0);
        for b in 0..count {
            let round = play.swings + 0.45 + (b as f32 + 0.5) * (TAU - 0.9) / count as f32;
            let at = (play.left.0 + close * round.cos(), play.left.1 + close * round.sin());
            play.runs[b].to = arena.within_the_walls(at, 24.0);
        }
        speeds = [1.5; 6];
    }
    if is(3) {
        if since == 0 {
            let at = arena.within_the_walls(arena.player_soon_at(50), 36.0);
            play.left = play.runs[0].at;
            play.runs[0].to = at;
            arena.strike_there(at, LANDS, SHOWS);
        }
        // In the air for the last fifth of a second.
        let share = (since.saturating_sub(SHOWS - 36) as f32 / 36.0).min(1.0);
        let (from, to) = (play.left, play.runs[0].to);
        play.runs[0].at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
        speeds = [0.0; 6];
        if tick + 1 >= play.until {
            trips(arena, play, me, k, tick);
            return;
        }
    }

    for (b, &speed) in speeds.iter().enumerate().take(count).filter(|(_, s)| **s > 0.0) {
        play.runs[b].at = play.runs[b].on_by(speed).0;
    }
    if !tick.is_multiple_of(3) {
        return;
    }
    let trot = (tick / 21 % 2) as usize;
    for (b, &speed) in speeds.iter().enumerate().take(count) {
        let run = play.runs[b];
        let (dx, dy) = (run.to.0 - run.at.0, run.to.1 - run.at.1);
        let now = if arena.has_a_body(b) { arena.front_of(b) } else { PI / 2.0 };
        // The way it goes; the ship, once it is about to run or to jump, or goes round it.
        let wants = match () {
            _ if is(2) => (play.left.1 - run.at.1).atan2(play.left.0 - run.at.0),
            _ if is(3) && b == 0 => (run.to.1 - run.at.1).atan2(run.to.0 - run.at.0),
            _ if is(1) && since >= GATHERS - 40 => {
                if play.way > 0 {
                    PI
                } else {
                    0.0
                }
            }
            _ if dx.hypot(dy) > 4.0 => dy.atan2(dx),
            _ => now,
        };
        let way = now + turn(now, wants).clamp(-0.2, 0.2);
        let mouth = play.each[b].from > 0 && tick < play.each[b].from + MOUTH_OPEN;
        let moves = dx.hypot(dy) > 4.0 && speed > 0.0;
        if b == 0 {
            let pose = match () {
                _ if is(6) && since < 130 => WITH_HIS_COAT + k,
                _ if is(3) && since >= SHOWS - 36 => LEAPS,
                _ if is(3) => TOOTH,
                _ if mouth => AS_A_SHEEP + BLEATS,
                _ => AS_A_SHEEP + if moves { trot } else { 0 },
            };
            arena.take_the_pose(0, pose);
        } else if arena.has_a_body(b) {
            let bolts = tick < play.each[b].until;
            arena.take_the_pose(
                b,
                if bolts {
                    BOLTS
                } else if mouth {
                    BLEATS
                } else if moves {
                    trot
                } else {
                    0
                },
            );
        }
        arena.puts_a_body(b, run.at, way, false);
    }
}

/// Over the hem of his coat, where he is, his front to the ship.
fn trips(arena: &mut Arena, play: &mut Play, me: (f32, f32), k: usize, tick: u64) {
    let at = arena.within_the_walls(play.runs[0].at, 38.0);
    play.runs[0].at = at;
    arena.take_the_pose(0, TRIPPED + k);
    arena.puts_a_body(0, at, (me.1 - at.1).atan2(me.0 - at.0), false);
    play.goes_on_to(ASIDE + 1, tick, TRIP.lasts);
}
