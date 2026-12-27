// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hourglass, level 47: sand runs from one of its bulbs to the other, and rains on that half of
//! its room. Red on its neck sets the trickle: time stands still, what flies hangs in the air, and
//! its hinges are bare.

use super::{
    ASIDE, Bed, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed,
};
use crate::arena::{Arena, Dust, Events, SandState};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece};
use crate::footprint::Side;

const HINGES: [&str; 2] = ["left hinge", "right hinge"];
const SPINDLE: &str = "spindle";
const NECK: &str = "neck";
const RUNNING: &[&str] = &[NECK];
const BARE: &[&str] = &HINGES;
const TURNED: &[&str] = &[HINGES[0], HINGES[1], NECK];
/// Its spindle only comes out once its hinges are gone.
const BARE_IN_THE_END: &[&str] = &[SPINDLE];
const TURNED_IN_THE_END: &[&str] = &[SPINDLE, NECK];

/// Its neck never breaks: what red wore of it is how hot it is.
const TAKES: f32 = 9.0;
const SETS: f32 = 0.6;

/// Its hinges and its spindle are but a few cells on its first drawing, by which this counts.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 250.0,
        'g' => 220.0,
        _ => TAKES,
    }
}

fn pieces(wide: usize) -> Vec<Piece> {
    vec![
        Piece::new(HINGES[0], 'b', (0, 0, wide / 2, 80), Role::Core),
        Piece::new(HINGES[1], 'b', ALL, Role::Core),
        Piece::new(SPINDLE, 'g', ALL, Role::Core),
        Piece::new(NECK, 'r', ALL, Role::Limb),
        Piece::new("frame", '#', ALL, Role::Armor),
    ]
}

/// What is shut in its frame is a few cells of it.
fn with_all_of_it(shape: &[&str]) -> Vec<String> {
    let (wide, high) = (shape[0].len(), shape.len());
    let mut all = Canvas::new((wide, high));
    all.lay(shape, (0, 0), (0, 0));
    let has = |letter: char| shape.iter().any(|row| row.contains(letter));
    if !has('b') {
        for x in [3, wide - 7] {
            all.fill((x, 36), (4, 4), b'#');
            all.fill((x + 1, 37), (2, 2), b'b');
        }
    }
    if !has('g') {
        all.fill((wide / 2 - 2, 9), (4, 4), b'#');
        all.fill((wide / 2 - 1, 10), (2, 2), b'g');
    }
    all.rows()
}

macro_rules! drawn {
    ($($name:ident $file:literal $wide:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || glass(include_str!(
            concat!("../../../../../art/monsters/boss-hourglass/", $file, ".txt")), $wide), ..PLAIN };)*
    };
}
fn glass(shape: &'static str, wide: usize) -> Blueprint {
    let pivots = vec![(wide as f32 / 2.0, 38.0)];
    Blueprint { in_order: true, reads: with_all_of_it, pivots, ..Blueprint::new(shape, pieces(wide), strength) }
}
drawn! {
    RUNS_2 "shape-2" 118;
    RUNS_3 "shape-3" 118;
    RUNS_4 "shape-4" 118;
    SET_1 "shape-set-1" 124;
    SET_2 "shape-set-2" 124;
    SET_3 "shape-set-3" 124;
    SET_4 "shape-set-4" 124;
    TURN_1 "shape-turn-1" 124;
    TURN_4 "shape-turn-4" 124;
    SPINDLE_1 "shape-spindle-1" 118;
    SPINDLE_2 "shape-spindle-2" 118;
    SPINDLE_3 "shape-spindle-3" 118;
    SPINDLE_4 "shape-spindle-4" 118;
    SPINDLE_SET_1 "shape-spindle-set-1" 118;
    SPINDLE_SET_2 "shape-spindle-set-2" 118;
    SPINDLE_SET_3 "shape-spindle-set-3" 118;
    SPINDLE_SET_4 "shape-spindle-set-4" 118;
}
/// Where those of each kind start, the first one being the first of all: by how much sand has run,
/// from 0 to 3; those of its hinges out while it runs have but two.
const RUN: usize = 0;
const SET: usize = 4;
const OUT: usize = 8;
const BEHIND: usize = 10;
const BEHIND_SET: usize = 14;

pub(crate) static HOURGLASS: Recipe = Recipe {
    name: "THE HOURGLASS",
    epithet: "melt the trickle, and time stands",
    blueprint: || glass(include_str!("../../../../../art/monsters/boss-hourglass/shape.txt"), 118),
    poses: &[
        (0, &RUNS_2),
        (0, &RUNS_3),
        (0, &RUNS_4),
        (0, &SET_1),
        (0, &SET_2),
        (0, &SET_3),
        (0, &SET_4),
        (0, &TURN_1),
        (0, &TURN_4),
        (0, &SPINDLE_1),
        (0, &SPINDLE_2),
        (0, &SPINDLE_3),
        (0, &SPINDLE_4),
        (0, &SPINDLE_SET_1),
        (0, &SPINDLE_SET_2),
        (0, &SPINDLE_SET_3),
        (0, &SPINDLE_SET_4),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[RUNS, STRIKES, RUNS, GROANS, TURNS, OPENS] },
        Stage { standing: 2, pace: 1.0, steps: &[RUNS, STRIKES, GROANS, TURNS, OPENS] },
        Stage { standing: 0, pace: 1.0, steps: &[STRIKES, RUNS, GROANS, TURNS_IN_THE_END, OPENS_IN_THE_END] },
    ],
    aside: &[STANDS, STANDS_IN_THE_END],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    only_cores: true,
    stills: true,
    room: RoomOf { sands: &[RAIN], ..NO_SHELTER },
    rule: Some(runs),
    ..PLAIN
};

/// Where its sand may fall: all of its room but round it, bare at first.
const RAIN: Bed = Bed {
    area: Pool { half: (27.0, 21.0), is_round: false, isle: 0.56, ..POOL },
    dust: Dust::Plain,
    state: SandState::Bare,
};

const GRAIN: Shot = Shot { color: 0, speed: 0.7, radius: 3.5, waits: 50, bounces: 0 };
/// Its grains go all round, then where they are something falls.
const RUNS: Step = Step {
    lasts: 640,
    moves: Move::Rule(0),
    does: &[
        Timed { at: 160, every: 300, does: Do::Ring { count: 9, shot: GRAIN, ahead: 60 } },
        Timed { at: 200, every: 0, does: Do::Aim { ahead: 0, apart: 0.0 } },
        Timed { at: 201, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 165 } },
    ],
    open: RUNNING,
    warns: false,
    yields: false,
};
/// The hour: along it, then across.
const HOUR: Do = Do::Strike { ground: Ground::Lane { half: 17.0, beside: 0.0, across: true }, after: 170 };
const STRIKES: Step = Step {
    lasts: 480,
    does: &[
        Timed::first(HOUR),
        Timed {
            at: 160,
            every: 0,
            does: Do::Strike { ground: Ground::Lane { half: 17.0, beside: 0.0, across: false }, after: 170 },
        },
    ],
    ..RUNS
};
/// Its frame groans; then its ends sweep all round it, half a turn.
const GROANS: Step = Step {
    lasts: 216,
    moves: Move::Rule(1),
    does: &[Timed { at: 50, every: 0, does: Do::Strike { ground: Ground::Under { radius: 66.0 }, after: 165 } }],
    warns: true,
    ..RUNS
};
const HALF_A_TURN: u64 = 180;
const TURNS: Step = Step { lasts: HALF_A_TURN, moves: Move::Rule(2), does: &[], open: TURNED, ..RUNS };
/// All of it still loose.
const OPENS: Step = Step {
    lasts: 540,
    moves: Move::Rule(3),
    open: TURNED,
    does: &[Timed { at: 200, every: 0, does: Do::Ring { count: 9, shot: GRAIN, ahead: 0 } }],
    ..RUNS
};
/// The trickle is set, and time stands.
const STANDS: Step = Step { lasts: 810, moves: Move::Rule(4), does: &[], open: BARE, ..RUNS };
const TURNS_IN_THE_END: Step = Step { open: TURNED_IN_THE_END, ..TURNS };
const OPENS_IN_THE_END: Step = Step { open: TURNED_IN_THE_END, ..OPENS };
const STANDS_IN_THE_END: Step = Step { lasts: 600, open: BARE_IN_THE_END, ..STANDS };
/// Once it cracked, its neck takes no heat for so long.
const COOLS: u64 = 630;

/// Every so many ticks a block of sand falls, two across; at most so many of those of a half are
/// heaps, in shares of them all.
const FALLS_EVERY: u64 = 20;
const MOST: f32 = 0.34;

/// `notes`: how much sand ran, from 0 to 3; the way it runs, 1 or -1; the last block that fell.
/// `acts[0]`: the tick its neck may be hot again from.
fn runs(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = HOURGLASS.step(*play) else {
        play.notes = [0, 1, 0, 0];
        return;
    };
    let since = tick - play.from;
    let level = play.notes[0].clamp(0, 3) as usize;
    let has_hinges = HINGES.iter().any(|h| arena.stands(h));
    let kind = |with: usize, without: usize| if has_hinges { with } else { without };
    let sets = !matches!(step.moves, Move::Rule(4)) && arena.wear_of(NECK) >= SETS;
    if !arena.stands(NECK) {
        // By a bomb: it only sets, too.
        arena.regrow(play, NECK);
    }
    if tick < play.acts[0] {
        arena.mend_it(NECK);
    } else if sets {
        events.melted_sand += 1;
        arena.mend_it(NECK);
        let (aside, step) = if has_hinges { (ASIDE, STANDS) } else { (ASIDE + 1, STANDS_IN_THE_END) };
        play.goes_on_to(aside, tick, step.lasts);
        arena.take_the_pose(0, kind(SET, BEHIND_SET) + level);
        return;
    }
    // The half it runs to: that of the full bulb in the end.
    let (at, front) = (arena.point_of(0), arena.front_of(0));
    // The right of its drawing, on the map.
    let right = (front.sin(), -front.cos());
    let falls_to = play.notes[1] as f32;
    let there = |p: (f32, f32)| ((p.0 - at.0) * right.0 + (p.1 - at.1) * right.1) * falls_to > 0.0;
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                arena.take_the_pose(0, kind(RUN, BEHIND) + level);
            }
            if since > 0 && since.is_multiple_of(step.lasts / 2) {
                play.notes[0] = (play.notes[0] + play.notes[1]).clamp(0, 3);
                arena.take_the_pose(0, kind(RUN, BEHIND) + play.notes[0] as usize);
            }
            if since.is_multiple_of(FALLS_EVERY) {
                play.notes[2] = arena.rain_a_block(there, MOST, play.notes[2]);
            }
        }
        Move::Rule(1) if since == 0 => {
            // The last of it.
            play.notes[0] = if play.notes[1] > 0 { 3 } else { 0 };
            arena.take_the_pose(0, kind(RUN, BEHIND) + play.notes[0] as usize);
        }
        Move::Rule(2) => {
            if since == 0 {
                let out = if play.notes[0] == 0 { OUT } else { OUT + 1 };
                arena.take_the_pose(0, if has_hinges { out } else { BEHIND + level });
                play.notes[3] = 0;
            }
            // So many steps of its drawing by now.
            let done = (since + 1) as i32 * 120 / HALF_A_TURN as i32;
            if done > play.notes[3] {
                arena.turn_further(0, (done - play.notes[3]) as i64, events);
                play.notes[3] = done;
            }
            if tick + 1 >= play.until {
                // The heaps pour away on that side; it runs the other way.
                arena.turn_the_sand(SandState::Bare, |_| true);
                play.notes[1] = -play.notes[1];
            }
        }
        Move::Rule(4) if tick + 1 >= play.until => {
            events.shattered += 1;
            play.acts[0] = tick + COOLS;
            arena.take_the_pose(0, kind(RUN, BEHIND) + level);
        }
        _ => {}
    }
}
