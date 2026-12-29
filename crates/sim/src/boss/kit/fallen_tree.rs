// SPDX-License-Identifier: GPL-3.0-or-later
//! The Tree that Fell, level 71, and nobody heard it: its pine comes down on the ship, and nothing
//! happens. Fire at its crown as it lies: now it fell, for good, and pulls its stump over.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Piece, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use std::f32::consts::{PI, TAU};

const FIRST: &str = "root";
const SECOND: &str = "sapwood";
const HEART: &str = "heartwood";
const OPEN: &[&str] = &[FIRST, SECOND, HEART];
const ALL_OF_IT: Rect = (0, 0, 98, 55);

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 28.0,
        'g' => 20.0,
        _ => 11.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks_in(rows, &[('b', ALL_OF_IT), ('g', ALL_OF_IT), ('r', ALL_OF_IT)]),
        pivots: vec![(49.0, 26.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(FIRST, 'b', ALL_OF_IT, Role::Limb),
                Piece::new(SECOND, 'g', ALL_OF_IT, Role::Limb),
                Piece::new(HEART, 'r', ALL_OF_IT, Role::Core),
                Piece::new("stump", '#', ALL_OF_IT, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-fallen-tree/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    TIPPED_GREEN "shape-tipped-green";
    TIPPED_RED "shape-tipped-red";
    UPRIGHT "shape";
    STRAINS_BLUE "shape-strains";
    STRAINS_GREEN "shape-strains-green";
    STRAINS_RED "shape-strains-red";
}
const TIPPED: usize = 0;
const STANDS: usize = 3;
const STRAINING: usize = 4;

pub(crate) static FALLEN_TREE: Recipe = Recipe {
    name: "THE TREE THAT FELL",
    epithet: "and nobody heard it",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-fallen-tree/shape-tipped.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-fallen-tree/shape.txt")),
    poses: &[
        (0, &TIPPED_GREEN),
        (0, &TIPPED_RED),
        (0, &UPRIGHT),
        (0, &STRAINS_BLUE),
        (0, &STRAINS_GREEN),
        (0, &STRAINS_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[FALLS, RESTS, ROOTS, RESTS, FALLS, RESTS, CONES, RESTS] },
        Stage { standing: 2, pace: 1.0, steps: &[FALLS_AGAIN, RESTS, ROOTS, RESTS, FALLS_AGAIN, RESTS, CONES, RESTS] },
        Stage { standing: 0, pace: 1.0, steps: &[FALLS_ROUND, RESTS, ROOTS, RESTS, FALLS_ROUND, RESTS, CONES, RESTS] },
    ],
    aside: &[FELL, STRAINS],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: NO_SHELTER,
    rule: Some(falls_unheard),
    besides: Some(|play, tick| Besides::Pine {
        way: play.swings,
        falls: pine_of(play, tick),
        heard: play.aside() == Some(0),
    }),
    ..PLAIN
};

/// It leans, falls, lies there, gets up again; then once more, from the second stage on.
const FALLS: Step = Step { lasts: A_FALL, moves: Move::Rule(0), does: &[], open: OPEN, warns: true, yields: false };
const FALLS_AGAIN: Step = Step { lasts: 2 * A_FALL, moves: Move::Rule(1), ..FALLS };
/// Like the hand of a clock.
const FALLS_ROUND: Step = Step { lasts: 3 * A_FALL, moves: Move::Rule(2), ..FALLS };
const CONES: Step = Step { lasts: 200, moves: Move::Rule(3), ..FALLS };
const ROOTS: Step = Step { lasts: 380, moves: Move::Rule(4), ..FALLS };
const RESTS: Step = Step { lasts: 190, moves: Move::Rule(5), warns: false, ..FALLS };
const FELL: Step = Step { lasts: 900, moves: Move::Rule(6), warns: false, ..FALLS };
const STRAINS: Step = Step { lasts: 280, moves: Move::Rule(7), warns: false, ..FALLS };

const LEANS: u64 = 180;
const LIES: u64 = 324;
const RISES: u64 = 60;
const A_FALL: u64 = LEANS + LIES + RISES;
/// The pine, from its joint: where it begins and ends, half its width; the middle of its crown, and how
/// near to that a shot has to go by.
const PINE: (f32, f32, f32) = (12.0, 105.0, 22.0);
const CROWN: (f32, f32) = (82.0, 24.0);
/// From one place of the clock to the next, in radians.
const AN_HOUR: f32 = 0.7;
/// The cones begin beyond who is that near: a root for them.
const TOO_NEAR: f32 = 64.0;
const CONE: Shot = Shot { color: 0, speed: 0.7, radius: 4.0, waits: 0, bounces: 0 };

/// How far down the pine is: 0 upright, 1 on the ground; none while it stands.
fn pine_of(play: &Play, tick: u64) -> Option<f32> {
    if play.aside() == Some(0) {
        return Some(1.0);
    }
    let falls = FALLEN_TREE.step(*play).is_some_and(|s| matches!(s.moves, Move::Rule(0..=2)));
    (falls && play.from <= tick).then(|| {
        let since = (tick - play.from) % A_FALL;
        if since < LEANS {
            (since as f32 / LEANS as f32).powi(3)
        } else if since < LEANS + LIES {
            1.0
        } else {
            1.0 - (since - LEANS - LIES) as f32 / RISES as f32
        }
    })
}

/// `swings`: the way the pine falls, in radians.
fn falls_unheard(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let k = arena.first_standing(&[FIRST, SECOND]);
    let step = FALLEN_TREE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (me, c) = (arena.player_soon_at(0), arena.point_of(0));
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        arena.take_the_pose(0, STANDS);
    }
    let c = if play.runs[0].at == (0.0, 0.0) { c } else { play.runs[0].at };
    let bare = is(6) || is(7);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    if is(6) || is(7) {
        if since == 0 {
            // Its cut to the pine, all that is left behind; or the next part, between two roots.
            arena.take_the_pose(0, if is(6) { TIPPED + k } else { STRAINING + k });
            arena.puts_a_body(0, c, if is(6) { play.swings } else { to_me }, false);
        } else if is(6) && tick.is_multiple_of(9) {
            arena.take_the_pose(0, TIPPED + k);
        }
        if tick + 1 >= play.until {
            arena.take_the_pose(0, STANDS);
        }
        return;
    }
    if is(0) || is(1) || is(2) {
        let (nth, on) = (since / A_FALL, since % A_FALL);
        if on == 0 {
            play.swings = if is(2) && nth > 0 { play.swings + AN_HOUR * play.way as f32 } else { to_me };
            if is(2) && nth == 0 {
                let soon = arena.player_soon_at(60);
                play.way = if turn(to_me, (soon.1 - c.1).atan2(soon.0 - c.0)) < 0.0 { -1 } else { 1 };
            }
        }
        if (LEANS..LEANS + LIES).contains(&on) {
            let (sin, cos) = play.swings.sin_cos();
            let crown = (c.0 + CROWN.0 * cos, c.1 + CROWN.0 * sin);
            let calls = events.fired.iter().any(|shot| {
                let (dx, dy) = (crown.0 - shot.at.0 as f32, crown.1 - shot.at.1 as f32);
                let along = dx * shot.aim.0 + dy * shot.aim.1;
                along > 0.0 && (dy * shot.aim.0 - dx * shot.aim.1).abs() < CROWN.1
            });
            if calls {
                let on = |far: f32| (c.0 + far * cos, c.1 + far * sin);
                // Now it falls on whoever stands there.
                arena.call_strike(Zone::Lane { from: on(PINE.0), to: on(PINE.1), half: PINE.2 }, 2);
                play.begins(ASIDE, tick + 1, FELL.lasts);
                return;
            }
        }
        if tick + 1 >= play.until {
            play.goes_on_to(ASIDE + 1, tick, STRAINS.lasts);
        }
        return;
    }
    if is(3) && since == 0 && (me.0 - c.0).hypot(me.1 - c.1) < TOO_NEAR {
        arena.strike_the_player(28.0, 50, 171);
    }
    if is(3) && since == 162 {
        // A gap behind its lean.
        for n in 0..12 {
            let angle = n as f32 * TAU / 12.0 + 0.26;
            if turn(play.swings + PI, angle).abs() > 0.5 {
                let on = |far: f32| (c.0 + far * angle.cos(), c.1 + far * angle.sin());
                arena.throw_there(on(52.0), on(120.0), CONE);
            }
        }
    }
    if is(4) && since.is_multiple_of(90) && since < 270 {
        arena.strike_the_player(28.0, 50, 171);
    }
}
