// SPDX-License-Identifier: GPL-3.0-or-later
//! The Phonograph, level 63, in the middle: it turns its horn to whoever fired last, the ship or the
//! late one, and says back what it heard. Its crank is at its back: one fires on one side, goes round
//! without a sound, and lets the late one speak. Hit there, the crank slips, and it plays nothing.

use super::{ASIDE, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, speck, turn};
use crate::footprint::Side;
use std::f32::consts::PI;

const REED: &str = "reed";
const CRANK: &str = "crank";
const DRUM: &str = "drum";
const OPEN: &[&str] = &[REED, CRANK, DRUM];
const CASE: usize = 0;
const HORN: usize = 1;

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 38.0,
        // The drum is as strong as its marks on the lid are small.
        'g' => 54.0,
        _ => 60.0,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-phonograph/", $file, ".txt"))
    };
}

/// Where the point of each is in its drawing, and how far before that of the case the pivot of the horn
/// is.
const POINT: (usize, usize) = (38, 40);
const NECK: (usize, usize) = (27, 14);
const BEFORE: usize = 15;

/// The case without what the horn stands over, and with a speck of what is gone: the same parts in all.
fn case(rows: &[&str]) -> Vec<String> {
    let horns = [rows_of(shape!("shape-horn-swells")), rows_of(shape!("shape-horn"))];
    let is_horn = |x: usize, y: usize| {
        let there = |h: &Vec<&str>| {
            let (x, y) = ((x + NECK.0).checked_sub(POINT.0), (y + NECK.1).checked_sub(POINT.1 + BEFORE));
            let (Some(x), Some(y)) = (x, y) else { return false };
            h.get(y).and_then(|r| r.as_bytes().get(x)).is_some_and(|&c| c != b'.')
        };
        horns.iter().any(there)
    };
    let row = |(y, r): (usize, &&str)| -> String {
        r.chars().enumerate().map(|(x, c)| if is_horn(x, y) { '.' } else { c }).collect()
    };
    let mut all: Vec<String> = rows.iter().enumerate().map(row).collect();
    speck(&mut all, 'g');
    speck(&mut all, 'r');
    all
}

fn horn(rows: &[&str]) -> Vec<String> {
    let mut all: Vec<String> = rows.iter().map(|r| r.to_string()).collect();
    speck(&mut all, 'b');
    all
}

fn of_the_case(within: crate::structure::Rect) -> [Piece; 3] {
    [
        Piece::new(CRANK, 'g', within, Role::Core),
        Piece::new(DRUM, 'r', within, Role::Core),
        Piece::new("case", '#', within, Role::Armor),
    ]
}

fn of_the_horn() -> Vec<Piece> {
    vec![Piece::new(REED, 'b', ALL, Role::Core), Piece::new("horn", '#', ALL, Role::Armor)]
}

macro_rules! cases {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: case,
                pivots: vec![(38.0, 40.0)],
                ..Blueprint::new(shape!($file), of_the_case(ALL).into(), strength)
            },
            ..PLAIN
        };)*
    };
}
macro_rules! horns {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: horn,
                pivots: vec![(27.0, 14.0)],
                ..Blueprint::new(shape!($file), of_the_horn(), strength)
            },
            ..PLAIN
        };)*
    };
}
cases! {
    SLIPPED "shape-slips";
    NO_CRANK "shape-no-crank";
    BARE_DRUM "shape-drum";
}
horns! {
    SWELLS "shape-horn-swells";
    SPENT "shape-horn-spent";
    SPENT_SWELLS "shape-horn-spent-swells";
}

const SIZE: (usize, usize) = (76, 130);
/// The horn is where it is as it plays.
const AT: [(usize, usize); 2] = [POINT, (POINT.0, POINT.1 + BEFORE)];

pub(crate) static PHONOGRAPH: Recipe = Recipe {
    name: "THE PHONOGRAPH",
    epithet: "it says back what it is told",
    blueprint: || {
        // Its brass has a letter of its own there: the horn lies over the case.
        let mut pieces: Vec<Piece> = of_the_case(ALL).into();
        pieces.push(Piece::new(REED, 'b', ALL, Role::Core).of_body(HORN));
        pieces.push(Piece::new("horn", BRASS, ALL, Role::Armor).of_body(HORN));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&case(rows), POINT, AT[CASE]);
                let horn: Vec<String> =
                    rows_of(shape!("shape-horn")).iter().map(|r| r.replace('#', &BRASS.to_string())).collect();
                all.lay(&horn, NECK, AT[HORN]);
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape"), pieces, strength)
        }
    },
    poses: &[
        (CASE, &SLIPPED),
        (CASE, &NO_CRANK),
        (CASE, &BARE_DRUM),
        (HORN, &SWELLS),
        (HORN, &SPENT),
        (HORN, &SPENT_SWELLS),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[LISTENS, SAYS, LISTENS, SWINGS, LISTENS, SCRATCHES] },
        Stage { standing: 2, pace: 1.1, steps: &[LISTENS, SAYS, LISTENS, SCRATCHES, LISTENS, SAYS] },
        Stage { standing: 0, pace: 1.0, steps: &[LISTENS, SAYS, LISTENS, SCRATCHES] },
    ],
    aside: &[SLIPS],
    keeps_aside: true,
    goes_on: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf { fair: true, ..NO_SHELTER },
    rule: Some(listens),
    ..PLAIN
};
const BRASS: char = 'h';

const LISTENS: Step = Step { lasts: 380, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// The horn swells, then it says back what it heard, that way.
const SAYS: Step = Step { lasts: 260, moves: Move::Rule(1), warns: true, ..LISTENS };
/// The horn sweeps half of what is round it, on the side where one is.
const SWINGS: Step = Step { lasts: 200, moves: Move::Rule(2), warns: true, ..LISTENS };
const SCRATCHES: Step = Step { lasts: 250, moves: Move::Rule(3), warns: true, ..LISTENS };
/// Its crank has slipped: it turns no more, and plays nothing.
const SLIPS: Step = Step { lasts: 720, moves: Move::Rule(4), ..LISTENS };

const QUICK: Shot = Shot { color: 0, speed: 1.0, radius: 4.0, waits: 0, bounces: 0 };
const SLOW: Shot = Shot { color: 2, speed: 0.5, radius: 12.0, waits: 0, bounces: 0 };
const SCRATCH: Shot = Shot { color: 1, speed: 0.9, radius: 4.0, waits: 0, bounces: 0 };
const SHOWS: u64 = 180;
const LISTENS_FOR: u64 = 320;
const SCRATCHED: u64 = 171;
/// How many ticks a step of its turn takes: half a circle in 1.2 s; half that for the drum.
const TURNS: u64 = 2;
/// How long after the last sound it looks for the ship by itself.
const SILENCE: u64 = 500;
/// What a hit at its back has to take off, in thousandths, for the crank, or the drum, to slip.
const SLIPS_AT: i32 = 30;
/// For how long after a sound of the late one it may slip, if the ship had been silent a while before it.
const ALL_EARS: u64 = 480;
const HUSH: u64 = 100;
/// How much a slip takes off by itself.
const JOLT: f32 = 0.16;
/// Where the horn sweeps: how far from its middle, and how wide.
const SWEEP: (f32, f32) = (44.0, 42.0);
/// How far its mouth is from its middle.
const MOUTH: f32 = 78.0;

/// `prey`: where the last sound came from; `each[0].from`: when; `each[1]`: `from`, the last shot of
/// the ship, `until`, that it is all ears for the late one. `notes`: how many blue shots it heard,
/// how many red ones, since it last spoke; how worn its back was as it last turned.
fn listens(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = PHONOGRAPH.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let slipped = play.aside().is_some();
    let (reed, crank) = (arena.stands(REED), arena.stands(CRANK));
    let drum = !reed && !crank;
    let c = arena.point_of(CASE);

    // Whoever fired last, of the two.
    for shot in events.fired.iter().chain(&events.fired_late) {
        play.prey = (shot.at.0 as f32, shot.at.1 as f32);
        play.each[0].from = tick;
        play.notes[usize::from(shot.wavelength > 40.0)] += 1;
    }
    if !events.fired.is_empty() {
        play.each[1].from = tick;
    }
    if !events.fired_late.is_empty() && tick > play.each[1].from + HUSH {
        play.each[1].until = tick + ALL_EARS;
    }
    if tick > play.each[0].from + SILENCE {
        play.prey = arena.player_soon_at(0);
    }

    // What is at its back.
    let worn = (1000.0 * (arena.wear_of(CRANK) + arena.wear_of(DRUM))) as i32;
    // Only while it is all ears for the other one: who never stops firing is never forgotten.
    let fooled = tick < play.each[1].until;
    if slipped || step.is_none() || !fooled {
        play.notes[2] = worn;
    } else if worn > play.notes[2] + SLIPS_AT {
        play.notes[2] = worn;
        arena.wear_down(if drum { DRUM } else { CRANK }, JOLT, events);
        arena.take_the_pose(CASE, if drum { 3 } else { 1 });
        play.begins(ASIDE, tick, SLIPS.lasts);
        return;
    }

    // It turns as a whole, whatever it is doing.
    if !slipped && step.is_some() && tick.is_multiple_of(if drum { 1 } else { TURNS }) {
        let front = arena.front_of(CASE);
        let off = turn(front, (play.prey.1 - c.1).atan2(play.prey.0 - c.0));
        if off.abs() > 0.03 {
            let by = off.clamp(-STEP, STEP);
            arena.turn_together(&[CASE, HORN], front + by, c, BEFORE as f32);
        }
    }
    // Once more, more or less worn: how it looks.
    if tick.is_multiple_of(6) || since == 0 {
        let swells = is(1) && since < SHOWS + 40;
        let case = if slipped && crank {
            1
        } else if drum {
            3
        } else if !crank {
            2
        } else {
            0
        };
        arena.take_the_pose(CASE, case);
        arena.take_the_pose(HORN, usize::from(swells) + if reed { 0 } else { 2 });
    }
    for (k, there) in [reed, crank, drum].into_iter().enumerate() {
        // Its throat, only while it listens.
        let shut = k == 0 && !(is(0) && since < LISTENS_FOR);
        (play.acts[k], play.bare[k]) = if there && step.is_some() && !shut { (tick, tick + 2) } else { (0, 0) };
    }
    if slipped || step.is_none() {
        return;
    }
    let front = arena.front_of(CASE);
    let ahead = |far: f32, aside: f32| {
        let (sin, cos) = (front + aside).sin_cos();
        (c.0 + far * cos, c.1 + far * sin)
    };
    if is(1) && (SHOWS..=SHOWS + 48).contains(&since) {
        let (blue, red) = (play.notes[0] > 0 || play.notes[1] == 0, play.notes[1] > 0);
        // Three bursts of three, quick; or a large slow one.
        if blue && (since - SHOWS).is_multiple_of(24) {
            for k in -1..=1 {
                let aside = 0.2 * k as f32;
                arena.throw_there(ahead(MOUTH, 0.0), ahead(MOUTH + 60.0, aside), QUICK);
            }
        }
        if red && since == SHOWS + 12 {
            arena.throw_there(ahead(MOUTH, 0.0), ahead(MOUTH + 60.0, 0.0), SLOW);
        }
        if since == SHOWS + 48 {
            (play.notes[0], play.notes[1]) = (0, 0);
        }
    }
    if is(2) && since == 0 {
        let me = arena.player_soon_at(60);
        let far = (me.0 - c.0).hypot(me.1 - c.1).max(1.0);
        let at = (c.0 + SWEEP.0 * (me.0 - c.0) / far, c.1 + SWEEP.0 * (me.1 - c.1) / far);
        arena.strike_there(at, SWEEP.1, SHOWS);
    }
    if is(3) && (since == SCRATCHED || since == SCRATCHED + 60) {
        let second = since > SCRATCHED;
        let me = arena.player_soon_at(30);
        let toward = (me.1 - c.1).atan2(me.0 - c.0);
        for k in 0..if second { 4 } else { 5 } {
            let aside = 0.26 * (k as f32 - if second { 1.5 } else { 2.0 });
            let (sin, cos) = (toward + aside).sin_cos();
            arena.throw_there((c.0 + 50.0 * cos, c.1 + 50.0 * sin), (c.0 + 90.0 * cos, c.1 + 90.0 * sin), SCRATCH);
        }
    }
}
/// How far it turns at once, in radians.
const STEP: f32 = PI / 108.0;
