// SPDX-License-Identifier: GPL-3.0-or-later
//! The Gates of Ys, level 59, along a wall: the sea behind three gates. One strains, opens a little,
//! and its water comes down to a rod: struck then, the bolt goes up the water and welds its bar.

use super::{Besides, Does, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};

const BARS: &[&str] = &["green bar", "blue bar", "red bar"];
const LETTERS: [char; 3] = ['g', 'b', 'r'];
const LEAVES: [&str; 3] = ["green gate", "blue gate", "red gate"];
/// How far beside the middle each gate is, in cells.
const BAYS: [f32; 3] = [-80.0, 0.0, 80.0];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 78.0,
        'g' => 130.0,
        _ => 38.0,
    }
}

fn pieces(gate: usize, within: crate::structure::Rect, body: usize) -> [Piece; 2] {
    [
        Piece::new(BARS[gate], LETTERS[gate], within, Role::Core).of_body(body),
        Piece::new(LEAVES[gate], '#', within, Role::Armor).of_body(body),
    ]
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-gates-of-ys/", $file, ".txt"))
    };
}
macro_rules! poses {
    ($($name:ident $gate:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || Blueprint {
            in_order: true,
            reads: |shape| crate::boss::drawing::with_hints(shape, &[(LETTERS[$gate] as u8, (31, 6))]),
            pivots: vec![(32.0, 17.0)],
            ..Blueprint::new(shape!($file), pieces($gate, ALL, 0).into(), strength)
        }, ..PLAIN };)*
    };
}
poses! {
    GREEN_SHUT 0 "shape-green";
    GREEN_BULGES 0 "shape-green-bulges";
    GREEN_WELDED 0 "shape-welded";
    BLUE_SHUT 1 "shape-blue";
    BLUE_BULGES 1 "shape-blue-bulges";
    BLUE_WELDED 1 "shape-welded";
    RED_SHUT 2 "shape-red";
    RED_BULGES 2 "shape-red-bulges";
    RED_WELDED 2 "shape-welded";
}
/// The place of each among the drawings of a gate.
const AJAR: usize = 0;
const SHUT: usize = 1;
const BULGES: usize = 2;
const WELDED: usize = 3;

const WALL: (usize, usize) = (132, 23);

pub(crate) static GATES_OF_YS: Recipe = Recipe {
    name: "THE GATES OF YS",
    epithet: "the sea stands behind them",
    blueprint: || {
        let bay = |k: usize| ((WALL.0 as f32 + BAYS[k]) as usize, WALL.1);
        let within = |k: usize| (bay(k).0 - 32, 0, bay(k).0 + 32, 50);
        let mut all: Vec<Piece> = Vec::new();
        for k in 0..3 {
            let (x0, y0, x1, y1) = within(k);
            all.push(Piece::new(BARS[k], LETTERS[k], (x0, y0, x1, y1), Role::Core).of_body(k + 1));
        }
        for k in 0..3 {
            all.push(Piece::new(LEAVES[k], LEAF[k], within(k), Role::Armor).of_body(k + 1));
        }
        all.push(Piece::new("wall", '#', ALL, Role::Armor));
        Blueprint {
            in_order: true,
            reads: all_ajar,
            pivots: std::iter::once((132.0, 23.0)).chain(BAYS.map(|x| (132.0 + x, 23.0))).collect(),
            ..Blueprint::new(shape!("shape-wall"), all, strength)
        }
    },
    medal: Some(shape!("shape")),
    poses: &[
        (1, &GREEN_SHUT),
        (1, &GREEN_BULGES),
        (1, &GREEN_WELDED),
        (2, &BLUE_SHUT),
        (2, &BLUE_BULGES),
        (2, &BLUE_WELDED),
        (3, &RED_SHUT),
        (3, &RED_BULGES),
        (3, &RED_WELDED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[STRAINS, WAVES, STRAINS, SWELLS] },
        Stage { standing: 2, pace: 1.0, steps: &[STRAINS, WAVES, STRAINS, SWELLS] },
        Stage { standing: 0, pace: 1.0, steps: &[STRAINS_AGAIN, WAVES, STRAINS_AGAIN, SWELLS] },
    ],
    along_a_wall: true,
    in_turn: BARS,
    room: RoomOf {
        // The floor before them, and a rod before each, where it ends.
        storm: &[
            strip(Laid::Dry, (-23, -9), (23, 5)),
            strip(Laid::Rod, (-14, 5), (-12, 7)),
            strip(Laid::Rod, (-1, 5), (1, 7)),
            strip(Laid::Rod, (12, 5), (14, 7)),
        ],
        ..NO_SHELTER
    },
    besides: Some(|play, tick| Besides::Tide(std::array::from_fn(|k| tide(play, k, tick)))),
    rule: Some(hold_the_sea),
    ..PLAIN
};

/// The leaves of a gate have letters of their own while all is one drawing: they are all white.
const LEAF: [char; 3] = ['1', '2', '3'];

fn all_ajar(wall: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((264, 50));
    all.lay(wall, WALL, WALL);
    for (k, gate) in
        [shape!("shape-green-ajar"), shape!("shape-blue-ajar"), shape!("shape-red-ajar")].into_iter().enumerate()
    {
        let letter = LEAF[k];
        let gate: Vec<String> = rows_of(gate).iter().map(|row| row.replace(['#', 'o'], &letter.to_string())).collect();
        all.lay(&gate, (32, 17), ((WALL.0 as f32 + BAYS[k]) as usize, WALL.1));
    }
    all.rows()
}

/// A gate bulges, then its water comes.
const STRAINS: Step = Step { lasts: 1000, moves: Move::Rule(0), does: &[], open: BARS, warns: false, yields: false };
const STRAINS_AGAIN: Step = Step { lasts: 760, ..STRAINS };
/// Over the top, where one is.
const WAVES: Step = Step { lasts: 420, moves: Move::Rule(1), ..STRAINS };
/// From wall to wall, but before the gate that is quiet.
const SWELLS: Step = Step { lasts: 560, moves: Move::Rule(2), ..STRAINS };

/// How long a gate bulges, stays open, and stays so once it was struck.
const BULGE: u64 = 252;
const OPEN: [u64; 3] = [900, 900, 540];
const HELD: u64 = 720;
/// How fast its water comes, in cells per tick, from where to where; half as wide as it is; how hard
/// it shoves.
const COMES: f32 = 0.9;
const FLOOR: (f32, f32) = (-54.0, 30.0);
const TONGUE: f32 = 30.0;
const SHOVES: f32 = 0.45;
/// What a bolt takes off a bar.
const WELDS: f32 = 0.45;
const PLANK: Shot = Shot { color: 2, speed: 0.8, radius: 6.0, waits: 10, bounces: 0 };

/// What a gate does (`Play::each`).
const STRAINING: u8 = 1;
const POURING: u8 = 2;
const STRUCK: u8 = 3;

/// How near a gate is to open, from 0 to 1; 2 while it is.
fn tide(play: &Play, gate: usize, tick: u64) -> f32 {
    let does = play.each[gate];
    match does.what {
        STRAINING => (tick.saturating_sub(does.from) as f32 / BULGE as f32).min(1.0),
        POURING | STRUCK => 2.0,
        _ => 0.0,
    }
}

/// `notes`: the gate that opened last, from 1.
fn hold_the_sea(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = GATES_OF_YS.step(*play).filter(|_| play.from <= tick);
    let standing: Vec<usize> = (0..3).filter(|&k| arena.stands(BARS[k])).collect();
    for k in 0..3 {
        arena.take_the_pose(
            k + 1,
            match play.each[k].what {
                _ if !standing.contains(&k) => WELDED,
                STRAINING => BULGES,
                POURING | STRUCK => AJAR,
                _ => SHUT,
            },
        );
    }
    let Some(step) = step else { return };
    let since = tick - play.from;
    let me = arena.as_in_its_frame(arena.player_soon_at(60));
    match step.moves {
        Move::Rule(0) if since == 0 && !standing.is_empty() => {
            let mut opens: Vec<usize> = match standing.len() {
                // Both, and the water runs from one to the other.
                2 => standing.clone(),
                1 => vec![standing[0]],
                // Not the last one again.
                _ => vec![(play.notes[0].max(0) as usize + arena.somewhere() as usize % 2) % 3],
            };
            play.notes[0] = opens[0] as i32 + 1;
            // One that is still open, for it was struck, stays so.
            opens.retain(|&k| play.each[k].what == 0);
            for k in opens {
                play.each[k] = Does { what: STRAINING, from: tick, until: tick + BULGE };
            }
        }
        Move::Rule(1) if since == 0 => {
            for x in [me.0, me.0 - 72.0, me.0 + 72.0] {
                let y = me.1.clamp(-70.0, 92.0);
                arena.strike_there(arena.in_its_frame((x, y)), 32.0, 180);
            }
        }
        Move::Rule(2) if since == 0 => {
            // Never where one is already: one has to move.
            let here =
                (0..3).min_by(|&a, &b| (BAYS[a] - me.0).abs().total_cmp(&(BAYS[b] - me.0).abs())).expect("three");
            let quiet = BAYS[(here + 1 + arena.somewhere() as usize % 2) % 3];
            let (wide, high) = arena.size_of_the_lair();
            let (half, down) = (wide / 2.0, high / 2.0);
            for (x0, x1) in [(-half, quiet - 22.0), (quiet + 22.0, half)] {
                let x = (x0 + x1) / 2.0;
                // From the very wall: nobody hides between two gates.
                let (from, to) = (arena.in_its_frame((x, -down)), arena.in_its_frame((x, down)));
                arena.call_strike(Zone::Lane { from, to, half: (x1 - x0) / 2.0 }, 396);
            }
        }
        _ => {}
    }
    let open = OPEN[play.stage.min(2)];
    for k in 0..3 {
        let does = play.each[k];
        let x = BAYS[k];
        let gone = tick.saturating_sub(does.from) as f32 * COMES;
        // Its own water; and along the wall, to the other one.
        let two = standing.len() == 2 && standing.contains(&k);
        let is_under = |p: (f32, f32)| {
            ((p.0 - x).abs() < TONGUE && p.1 < FLOOR.0 + gone)
                || (two && p.1 < FLOOR.0 + 18.0 && (p.0 - x).abs() < gone + TONGUE)
        };
        match does.what {
            STRAINING if tick >= does.until => {
                play.each[k] = Does { what: POURING, from: tick, until: tick + open };
                (play.acts[k], play.bare[k]) = (tick, tick + open);
                let from = arena.in_its_frame((x, FLOOR.0));
                let to = arena.in_its_frame((x, FLOOR.1 + 20.0));
                arena.blow_there(Zone::Lane { from, to, half: TONGUE }, SHOVES, open);
                for off in [-20.0, 0.0, 20.0] {
                    let (at, end) =
                        (arena.in_its_frame((x + off, FLOOR.0 + 8.0)), arena.in_its_frame((x + 1.6 * off, 90.0)));
                    arena.throw_there(at, end, PLANK);
                }
            }
            POURING | STRUCK => {
                if does.what == POURING && tick.is_multiple_of(6) {
                    arena.wet_its_floor(true, is_under);
                }
                let sill = arena.in_its_frame((x, FLOOR.0 + 3.0));
                if does.what == POURING && arena.lightning_near(sill, 12.0) {
                    arena.wear_down(BARS[k], WELDS, events);
                    play.each[k] = Does { what: STRUCK, from: tick, until: tick + HELD };
                    play.bare[k] = tick + HELD;
                    dry_before(arena, x);
                    arena.calm_the_lair();
                } else if tick >= does.until {
                    play.each[k] = Does::default();
                    play.bare[k] = tick;
                    if does.what == POURING {
                        dry_before(arena, x);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The water before a gate drains away, and what runs along the wall.
fn dry_before(arena: &mut Arena, x: f32) {
    arena.wet_its_floor(false, |p| (p.0 - x).abs() < TONGUE + 4.0 || p.1 < FLOOR.0 + 18.0);
}
