// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hermit Crab, level 39: soft behind, it lives in the houses of others. Three shells, each by
//! a pool. The one it wears worn out, it runs to another, naked: ice before a door shuts it, and it
//! has to knock.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const BELLY: &str = "belly";
/// What is worn of each shell.
const WORN: [&str; 3] = ["whelk", "snail", "cone"];
const HOUSED: &[&str] = &WORN;
const NAKED: &[&str] = &[BELLY, WORN[0], WORN[1], WORN[2]];

/// The drawing of all of them: how wide, how high; the middle of each pool, in blocks from that of
/// the room, and where each body starts on it, the crab first, that is in the second shell.
const SIZE: (usize, usize) = (240, 190);
const POOLS: [(f32, f32); 3] = [(-14.0, -6.0), (14.0, -6.0), (0.0, 9.5)];
/// The points they turn round, in the drawing of each: the crab's, then those of the shells.
const POINTS: [(usize, usize); 4] = [(26, 31), (28, 48), (36, 41), (31, 46)];
/// Where the crab lies on the drawing: it sleeps out of its shell, and goes in as the fight begins.
const CRAB_AT: (usize, usize) = (120, 52);

/// Where the point of a shell is on the drawing.
fn on_the_drawing(shell: usize) -> (usize, usize) {
    let (x, y) = POOLS[shell];
    ((SIZE.0 as f32 / 2.0 + 6.0 * x) as usize, (SIZE.1 as f32 / 2.0 + 6.0 * y) as usize)
}

pub(crate) static HERMIT_CRAB: Recipe = Recipe {
    name: "THE HERMIT CRAB",
    epithet: "at home in the house of another",
    blueprint: || {
        let within = |shell: usize| {
            let ((x, y), (px, py)) = (on_the_drawing(shell), POINTS[shell + 1]);
            (x - px, y - py, x - px + 72, y - py + 68)
        };
        let mut pieces = Vec::new();
        for (k, letter) in ['b', 'r', 'g'].into_iter().enumerate() {
            pieces.push(Piece::new(WORN[k], letter, within(k), Role::Limb).of_body(k + 1));
            let name = ["whelk's rest", "snail's rest", "cone's rest"][k];
            pieces.push(Piece::new(name, '#', within(k), Role::Armor).of_body(k + 1).hanging_on(WORN[k]));
        }
        pieces.push(Piece::new(BELLY, 'g', ALL, Role::Core));
        pieces.push(Piece::new("crab", '#', ALL, Role::Armor));
        let pivots = std::iter::once(CRAB_AT).chain((0..3).map(on_the_drawing));
        let pivots = pivots.map(|(x, y)| (x as f32, y as f32)).collect();
        let shape = include_str!("../../../../../art/monsters/boss-hermit-crab/shape.txt");
        let strength = |letter| if letter == 'g' { 10.0 } else { 8.0 };
        Blueprint { reads: all_of_them, pivots, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-hermit-crab/shape-whelk-crab.txt")),
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[LOOKS, DRAGS, PINCHES, GOES_BACK, TUCKS, RESTS] }],
    aside: &[RUNS, KNOCKS],
    drawn: Some(Side::Bottom),
    room: RoomOf { waters: &[pool(0), pool(1), pool(2)], ..NO_SHELTER },
    only_cores: true,
    rule: Some(moves_house),
    ..PLAIN
};

const fn pool(k: usize) -> Pool {
    Pool { at: POOLS[k], half: (6.5, 6.5), ..POOL }
}

fn all_of_them(crab: &[&str]) -> Vec<String> {
    let mut all = Canvas::new(SIZE);
    all.lay(crab, POINTS[0], CRAB_AT);
    let shells = [
        include_str!("../../../../../art/monsters/boss-hermit-crab/shape-whelk.txt"),
        include_str!("../../../../../art/monsters/boss-hermit-crab/shape-snail.txt"),
        include_str!("../../../../../art/monsters/boss-hermit-crab/shape-cone.txt"),
    ];
    for (k, shell) in shells.into_iter().enumerate() {
        all.lay(&rows_of(shell), POINTS[k + 1], on_the_drawing(k));
    }
    all.rows()
}

const HALF: f32 = 32.0;
/// Its legs out: it will drag its shell over them.
const LOOKS: Step = Step {
    lasts: 170,
    moves: Move::Eye { ahead: 30, half: HALF },
    does: &[],
    open: HOUSED,
    warns: true,
    yields: false,
};
const DRAGS: Step = Step { lasts: 600, moves: Move::Dash { speed: 1.2, half: HALF }, warns: false, ..LOOKS };
const RESTS: Step = Step { lasts: 270, moves: Move::Still, warns: false, ..LOOKS };
/// Its claws, where they are: no wall is a shelter.
const PINCHES: Step = Step {
    does: &[
        Timed::first(Do::Aim { ahead: 0, apart: 0.0 }),
        Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: 155 }),
    ],
    ..RESTS
};
/// To its pool, slowly.
const GOES_BACK: Step = Step { lasts: 500, moves: Move::Rule(0), ..RESTS };
const SPINE: Shot = Shot { color: 2, speed: 0.8, radius: 4.0, waits: 40, bounces: 1 };
/// All in, it spins: its spines go everywhere.
const TUCKS: Step = Step {
    lasts: 300,
    does: &[Timed { at: 160, every: 0, does: Do::Ring { count: 8, shot: SPINE, ahead: 60 } }],
    warns: true,
    ..RESTS
};
/// Naked: to the nearest house; before one that ice shuts, it knocks.
const RUNS: Step = Step { lasts: 900, open: NAKED, ..RESTS };
const KNOCKS: Step = Step { lasts: 560, open: NAKED, ..RESTS };
const SCUTTLES: f32 = 0.55;

/// How long until a new shell is washed up (10 s).
const WASHED_UP: i32 = 1800;

/// `notes`: the shell it lives in, or that it runs to; then the tick each shell comes back at.
fn moves_house(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    for shell in 1..4 {
        if arena.has_a_shell(shell) {
            play.notes[shell] = 0;
        } else if play.notes[shell] == 0 {
            play.notes[shell] = tick as i32 + WASHED_UP;
        } else if tick as i32 >= play.notes[shell] && tick.is_multiple_of(30) {
            arena.wash_up(shell);
        }
    }
    if play.notes[0] == 0 {
        // At home, all doors to the middle.
        play.notes[0] = 2;
        (1..4).for_each(|shell| arena.turn_to_the_middle(shell));
    }
    let house = play.notes[0] as usize;
    let begin = |play: &mut Play, step: usize, lasts: u64| {
        play.begins(step, tick, lasts);
    };
    match play.aside() {
        Some(_) if !arena.has_a_shell(house) => {
            // None is left there: to another, or round and round until there is.
            let next = arena.nearest_shell(0);
            play.notes[0] = next.unwrap_or(house) as i32;
            begin(play, ASIDE, RUNS.lasts);
            if next.is_none() {
                arena.lap(play, 0, SCUTTLES, 1.0);
                arena.run_over(0, events);
            }
        }
        Some(0) => {
            let sill = arena.sill_of(house);
            let there = arena.runs_naked(play, sill, SCUTTLES);
            arena.run_over(0, events);
            if there || tick + 1 >= play.until {
                if arena.is_shut_by_ice(house) {
                    begin(play, ASIDE + 1, KNOCKS.lasts);
                } else {
                    moves_in(arena, play, house, tick);
                }
            }
        }
        Some(_) => {
            if tick + 1 >= play.until {
                arena.break_the_ice_before(house);
                moves_in(arena, play, house, tick);
            }
        }
        None if arena.has_a_shell(house) => {
            play.body = house;
            play.warns = 1 | 1 << house;
            if HERMIT_CRAB.step(*play).is_some_and(|step| step.moves == GOES_BACK.moves) {
                if tick == play.from {
                    arena.takes_its_mark(play, house);
                    play.runs[house].to = arena.pool_of(house);
                }
                if arena.run_on(play, house, 0.6, 3) {
                    play.until = tick + 1;
                }
            }
            arena.live_in(house);
        }
        None => {
            // Its house is gone from over it.
            play.body = 0;
            play.notes[0] = arena.nearest_shell(house).unwrap_or(house) as i32;
            begin(play, ASIDE, RUNS.lasts);
        }
    }
}

fn moves_in(arena: &mut Arena, play: &mut Play, house: usize, tick: u64) {
    arena.live_in(house);
    play.body = house;
    // In a moment, it looks for them.
    play.begins(2, tick, RESTS.lasts);
}
