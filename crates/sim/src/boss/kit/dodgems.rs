// SPDX-License-Identifier: GPL-3.0-or-later
//! The Dodgems, level 62: four small cars that only know one game. They stop, light their lamps, and
//! run at whoever is the nearer, the ship or the late one, that does not dodge: all at it, they crash
//! into each other, their lids thrown open. The red one always runs at the ship.

use super::{Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use std::f32::consts::TAU;

use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};

const MOTORS: [&str; 4] = ["blue motor", "green motor", "red motor", "second green motor"];
const CARS: [&str; 4] = ["blue car", "green car", "red car", "second green car"];
const OPEN: &[&str] = &MOTORS;
const LETTERS: [char; 4] = ['b', 'g', 'r', 'g'];
const COUNT: usize = 4;
/// The one that always runs at the ship.
const RED: usize = 2;

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 7.5,
        'g' => 11.5,
        _ => 3.2,
    }
}

fn car(k: usize, within: crate::structure::Rect, on: usize) -> [Piece; 2] {
    [
        Piece::new(MOTORS[k], LETTERS[k], within, Role::Core).of_body(on),
        Piece::new(CARS[k], '#', within, Role::Armor).hanging_on(MOTORS[k]).of_body(on),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-dodgems/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $k:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                pivots: vec![(23.0, 28.0)],
                ..Blueprint::new(shape!($file), car($k, ALL, 0).into(), strength)
            },
            ..PLAIN
        };)*
    };
}
poses! {
    BLUE_SHUT 0 "shape";
    BLUE_LIT 0 "shape-lit";
    GREEN_SHUT 1 "shape-green";
    GREEN_LIT 1 "shape-green-lit";
    RED_SHUT 2 "shape-red";
    RED_LIT 2 "shape-red-lit";
    FOURTH_SHUT 3 "shape-fourth";
    FOURTH_LIT 3 "shape-fourth-lit";
}
const LID_OPEN: usize = 0;
const SHUT: usize = 1;
const LIT: usize = 2;

const POINT: (usize, usize) = (23, 28);
const SIZE: (usize, usize) = (160, 130);
const AT: [(usize, usize); COUNT] = [(28, 30), (130, 30), (130, 100), (28, 100)];

pub(crate) static DODGEMS: Recipe = Recipe {
    name: "THE DODGEMS",
    epithet: "they only know one game",
    blueprint: || {
        let around = |(x, y): (usize, usize)| (x - POINT.0, y - POINT.1, x - POINT.0 + 46, y - POINT.1 + 53);
        Blueprint {
            in_order: true,
            reads: |blue| {
                let mut all = Canvas::new(SIZE);
                all.lay(blue, POINT, AT[0]);
                all.lay(&rows_of(shape!("shape-green-open")), POINT, AT[1]);
                all.lay(&rows_of(shape!("shape-red-open")), POINT, AT[2]);
                all.lay(&rows_of(shape!("shape-fourth-open")), POINT, AT[3]);
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(
                shape!("shape-open"),
                (0..COUNT).flat_map(|k| car(k, around(AT[k]), k)).collect(),
                strength,
            )
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (0, &BLUE_SHUT),
        (0, &BLUE_LIT),
        (1, &GREEN_SHUT),
        (1, &GREEN_LIT),
        (2, &RED_SHUT),
        (2, &RED_LIT),
        (3, &FOURTH_SHUT),
        (3, &FOURTH_LIT),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[ROUND, STOPS, RUNS, SPARKS] },
        Stage { standing: 0, pace: 1.0, steps: &[ROUND, STOPS, RUNS, SPARKS] },
    ],
    in_turn: OPEN,
    room: RoomOf { fair: true, ..NO_SHELTER },
    rule: Some(plays_the_game),
    ..PLAIN
};

/// Round the floor, one behind the other.
const ROUND: Step = Step { lasts: 430, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// They stop, and turn their lamps on whom they will run at: one sees their ways.
const STOPS: Step = Step { lasts: WARNS, moves: Move::Pack { half: LANE }, warns: true, ..ROUND };
const RUNS: Step = Step { lasts: 560, moves: Move::Pack { half: LANE }, ..ROUND };
const SPARKS: Step = Step { lasts: 290, moves: Move::Rule(2), ..ROUND };

const WARNS: u64 = 171;
const LANE: f32 = 16.0;
/// How fast they go round.
const ROLLS: f32 = 0.85;
/// How long a round takes, in ticks, and how far from the walls it is.
const LAP: f32 = 960.0;
const OFF_THE_WALL: f32 = 36.0;
/// How fast they run; how much later the red one does.
const RACES: f32 = 1.15;
const LATER: u64 = 90;
/// How far from the place where they crash each stops: their noses touch.
const NOSES: f32 = 38.0;
/// How little the late one has to move for them to take it for the ship, in cells.
const STANDS: f32 = 22.0;
/// How far that place is from the walls at least: one has to get behind them.
const FROM_THE_WALL: f32 = 72.0;
/// How near that place two of them have to be for it to be a crash.
const CRASHES: f32 = 50.0;
/// How long a lid is open after a crash, or against a wall; what a crash takes off each.
const CRASHED: u64 = 760;
const STUNNED: u64 = 330;
const BUMP: f32 = 0.12;
/// A spark off the wire: how wide, how long it shows, and how much later the next one falls.
const SPARK: (f32, u64, u64) = (34.0, 162, 60);

/// What each of them does by itself: `Play::each`, `what` being one of these.
const ROLLING: u8 = 0;
const WAITING: u8 = 1;
const RACING: u8 = 2;
const DAZED: u8 = 3;

/// `notes`: which of them run at the late one, a bit for each; whether they crashed this time.
/// `aimed`: where it will be then. `each`: what each does, `until` that it is dazed for.
fn plays_the_game(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let there: Vec<usize> = (0..COUNT).filter(|&b| arena.has_a_body(b)).collect();
    let step = DODGEMS.step(*play).filter(|_| play.from <= tick);
    let since = tick.saturating_sub(play.from);
    for b in 0..COUNT {
        (play.acts[b], play.bare[b]) =
            if play.each[b].what == DAZED && tick < play.each[b].until { (tick, tick + 2) } else { (0, 0) };
        if play.each[b].what == DAZED && tick >= play.each[b].until {
            play.each[b].what = ROLLING;
            if there.contains(&b) {
                arena.take_the_pose(b, SHUT);
            }
        }
    }
    let Some(step) = step else {
        if tick == play.from {
            there.iter().for_each(|&b| arena.take_the_pose(b, SHUT));
        }
        return;
    };
    let stops = step.warns;
    let races = matches!(step.moves, Move::Pack { .. }) && !stops;
    if stops && since == 0 {
        chooses(arena, play, &there);
    }
    play.warns = there.iter().filter(|&&b| matches!(play.each[b].what, WAITING | RACING)).map(|&b| 1 << b).sum();
    // All of them faster, once two are gone.
    let pace = if there.len() < 3 { 1.15 } else { 1.0 };
    for &b in &there {
        match play.each[b].what {
            ROLLING if !stops && !races && tick.is_multiple_of(2) => {
                if play.runs[b].at == (0.0, 0.0) || since == 0 {
                    arena.takes_its_mark(play, b);
                }
                // Each at its place of the round, a quarter of it from the next one.
                let (wide, high) = arena.size_of_the_lair();
                let angle = tick as f32 / LAP * TAU + b as f32 * TAU / COUNT as f32;
                let (cx, cy) = arena.middle_of_the_lair();
                let (sin, cos) = angle.sin_cos();
                play.runs[b].to = (cx + (wide / 2.0 - OFF_THE_WALL) * cos, cy + (high / 2.0 - OFF_THE_WALL) * sin);
                arena.run_on(play, b, 2.0 * ROLLS, 5);
            }
            // Its game was cut short.
            WAITING if !stops && !races => {
                play.each[b].what = ROLLING;
                arena.take_the_pose(b, SHUT);
            }
            WAITING if stops => arena.turn_to_its_way(play, b, 4),
            WAITING if races && (b != RED || since >= LATER) => {
                play.each[b].what = RACING;
            }
            RACING => {
                let arrived = arena.run_on(play, b, RACES * pace, 3);
                arena.run_over(b, events);
                if arrived {
                    // At the wall, or where the others are to be.
                    let crowd = play.notes[0] & (1 << b) != 0;
                    let lasts = if crowd { CRASHED } else { STUNNED };
                    play.each[b] = super::Does { what: DAZED, from: tick, until: tick + lasts };
                    arena.take_the_pose(b, LID_OPEN);
                    if crowd {
                        play.runs[b].to = play.aimed;
                    }
                }
            }
            // Its nose to the others'.
            DAZED if play.notes[0] & (1 << b) != 0 && tick < play.each[b].from + 40 => {
                arena.turn_to_its_way(play, b, 4)
            }
            _ => {}
        }
    }
    // Two of them at least, at one place.
    if races && play.notes[1] == 0 {
        let far = |b: usize| {
            let at = arena.point_of(b);
            (at.0 - play.aimed.0).hypot(at.1 - play.aimed.1)
        };
        let crashed: Vec<usize> = there
            .iter()
            .copied()
            .filter(|&b| play.notes[0] & (1 << b) != 0 && play.each[b].what == DAZED && far(b) < CRASHES)
            .collect();
        let coming = there.iter().any(|&b| play.notes[0] & (1 << b) != 0 && play.each[b].what != DAZED);
        if !coming && play.notes[0] != 0 {
            play.notes[1] = 1;
            // With nobody left to run into, it spins there as long.
            let last = there.iter().filter(|&&b| b != RED).count() < 2;
            if crashed.len() > 1 || (last && !crashed.is_empty()) {
                for &b in &crashed {
                    play.each[b].until = tick + CRASHED;
                    arena.wear_down(MOTORS[b], BUMP, events);
                }
            } else {
                // Alone where it is: it only stands there, a little.
                for &b in &there {
                    if play.notes[0] & (1 << b) != 0 {
                        play.each[b].until = tick + STUNNED;
                    }
                }
            }
        }
    }
    // Nobody runs any more: on to the next game sooner.
    if races && since > LATER + 60 && there.iter().all(|&b| !matches!(play.each[b].what, WAITING | RACING)) {
        let open = there.iter().filter(|&&b| play.each[b].what == DAZED).map(|&b| play.each[b].until).max();
        play.until = play.until.min(open.unwrap_or(tick) + 1).max(tick + 1);
    }
    if step.moves == Move::Rule(2) && (since == 0 || since == SPARK.2) {
        arena.strike_the_player(SPARK.0, 60, SPARK.1);
    }
}

/// Each of those that play this time settles whom it runs at: the nearer of the two, but for the red
/// one; and its way there.
fn chooses(arena: &mut Arena, play: &mut Play, there: &[usize]) {
    (play.notes[0], play.notes[1]) = (0, 0);
    let ship = arena.player_soon_at(20);
    let at_rest: Vec<usize> = there.iter().copied().filter(|&b| play.each[b].what == ROLLING).collect();
    // Where the late one is as they get there, with room for them all round it: it does not dodge.
    // One that flies by does not fool them: only where it stands for a while.
    let stands = |l: &(f32, f32)| {
        let then = [30, 60, 90].map(|k| arena.late_soon_at(WARNS + k));
        then.into_iter().all(|p| p.is_some_and(|p| (p.0 - l.0).hypot(p.1 - l.1) < STANDS))
    };
    let late = arena.late_soon_at(WARNS + 60).filter(stands).map(|l| arena.within_the_walls(l, FROM_THE_WALL));
    play.aimed = late.unwrap_or(ship);
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    // The last of them is no longer so sure: the red one may be fooled too.
    let alone = there.len() == 1;
    let mut fooled: Vec<(usize, f32)> = Vec::new();
    for b in at_rest {
        arena.takes_its_mark(play, b);
        let at = play.runs[b].at;
        match late.filter(|&l| (b != RED || alone) && far(l, at) < far(ship, at)) {
            Some(l) => fooled.push((b, (at.1 - l.1).atan2(at.0 - l.0))),
            None => arena.settle_a_run(play, b, 60),
        }
        play.each[b].what = WAITING;
        arena.take_the_pose(b, LIT);
    }
    // They come from where they are, but no two to one place.
    fooled.sort_by(|a, b| a.1.total_cmp(&b.1));
    let apart = TAU / fooled.len().max(2) as f32;
    let first =
        fooled.iter().enumerate().map(|(k, f)| f.1 - k as f32 * apart).sum::<f32>() / fooled.len().max(1) as f32;
    for (k, &(b, _)) in fooled.iter().enumerate() {
        let (sin, cos) = (first + k as f32 * apart).sin_cos();
        play.notes[0] |= 1 << b;
        play.runs[b].to = (play.aimed.0 + NOSES * cos, play.aimed.1 + NOSES * sin);
    }
}
