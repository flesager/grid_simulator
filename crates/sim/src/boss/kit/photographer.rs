// SPDX-License-Identifier: GPL-3.0-or-later
//! The Spirit Photographer, level 68: a camera on three legs, that has looked for a ghost all its life.
//! Its frame follows the ship, then stops; who is alone in it is struck. Two of them, the ship and the
//! late one, are too many for one plate: it cracks, and the cloth falls off its back.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_specks};
use crate::footprint::Side;
use crate::tuning::LATE_HUSHED;

const PLATE: &str = "plate holder";
const SHUTTER: &str = "shutter";
const LENS: &str = "lens";
const OPEN: &[&str] = &[PLATE, SHUTTER, LENS];

/// The parts that a drawing does not show are specks there: as strong as if they were whole.
fn strength(letter: char) -> f32 {
    match letter {
        'g' => 20.0,
        'b' => 3.4 * 240.0 / 9.0,
        _ => 1.0 * 378.0 / 9.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(38.0, 33.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(PLATE, 'g', ALL, Role::Limb),
                Piece::new(SHUTTER, 'b', ALL, Role::Limb),
                Piece::new(LENS, 'r', ALL, Role::Core),
                Piece::new("camera", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!(
                "../../../../../art/monsters/boss-spirit-photographer/", $file, ".txt"
            ))),
            ..PLAIN
        };)*
    };
}
poses! {
    GREEN "shape";
    GREEN_LIFTED "shape-lifted";
    GREEN_LEFT "shape-fold-left";
    GREEN_RIGHT "shape-fold-right";
    GREEN_BACK "shape-fold-back";
    BLUE_FALLEN "shape-blue-fallen";
    BLUE "shape-blue";
    BLUE_LIFTED "shape-blue-lifted";
    BLUE_LEFT "shape-blue-fold-left";
    BLUE_RIGHT "shape-blue-fold-right";
    BLUE_BACK "shape-blue-fold-back";
    RED_OPEN "shape-red-open";
    RED "shape-red";
    RED_LEFT "shape-red-fold-left";
    RED_RIGHT "shape-red-fold-right";
    RED_BACK "shape-red-fold-back";
}
/// By number, for each of its three stages: its cloth fallen, down, lifted; then with one leg up.
const FALLEN: [usize; 3] = [0, 5, 11];
const DOWN: [usize; 3] = [1, 6, 12];
const LIFTED: [usize; 3] = [2, 7, 11];
const LEGS: [usize; 3] = [3, 8, 13];

pub(crate) static PHOTOGRAPHER: Recipe = Recipe {
    name: "THE SPIRIT PHOTOGRAPHER",
    epithet: "one at a time, please",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-spirit-photographer/shape-fallen.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-spirit-photographer/shape.txt")),
    poses: &[
        (0, &GREEN),
        (0, &GREEN_LIFTED),
        (0, &GREEN_LEFT),
        (0, &GREEN_RIGHT),
        (0, &GREEN_BACK),
        (0, &BLUE_FALLEN),
        (0, &BLUE),
        (0, &BLUE_LIFTED),
        (0, &BLUE_LEFT),
        (0, &BLUE_RIGHT),
        (0, &BLUE_BACK),
        (0, &RED_OPEN),
        (0, &RED),
        (0, &RED_LEFT),
        (0, &RED_RIGHT),
        (0, &RED_BACK),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WALKS, PORTRAIT, WALKS, SMOKES, WALKS, PORTRAIT, WALKS, FOLDS] },
        Stage { standing: 2, pace: 1.0, steps: &[WALKS, PORTRAIT, WALKS, FOLDS, WALKS, PORTRAIT, WALKS, SMOKES] },
        Stage { standing: 0, pace: 1.0, steps: &[WALKS, PORTRAIT, WALKS, SMOKES, WALKS, PORTRAIT, WALKS, FOLDS] },
    ],
    aside: &[CRACKED, CHANGES],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf { fair: true, ..NO_SHELTER },
    rule: Some(takes_pictures),
    besides: Some(|play, tick| {
        let follows = PHOTOGRAPHER.step(*play).is_some_and(|s| s.moves == PORTRAIT.moves);
        Besides::Frame(follows && (play.from..play.from + FOLLOWS).contains(&tick))
    }),
    ..PLAIN
};

const WALKS: Step = Step { lasts: 260, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// The frame follows, then stops, then the picture is taken.
const PORTRAIT: Step = Step { lasts: FOLLOWS + SHOWS + 12, moves: Move::Rule(1), warns: true, ..WALKS };
const SMOKES: Step = Step { lasts: 200, moves: Move::Rule(2), warns: true, ..WALKS };
/// Three legs, one after the other.
const FOLDS: Step = Step { lasts: 380, moves: Move::Rule(3), warns: true, ..WALKS };
/// Two on one plate.
const CRACKED: Step = Step { lasts: 900, moves: Move::Rule(4), ..WALKS };
/// Nobody on it: it changes its plate.
const CHANGES: Step = Step { lasts: 324, moves: Move::Rule(5), ..WALKS };

const FOLLOWS: u64 = 144;
const SHOWS: u64 = 171;
/// Half of the frame; of a leg's lane; the smoke of the tray.
const FRAME: f32 = 42.0;
const LEG: f32 = 14.0;
const SMOKE: f32 = 36.0;
const BETWEEN_LEGS: u64 = 90;
const WALK: f32 = 0.4;
const NEAR: f32 = 96.0;
/// How far before its point the frame begins.
const BEFORE: f32 = 38.0;

/// The frame it is about to take a picture in, or follows the ship with: for who draws it.
pub(crate) fn frame(arena: &Arena) -> Zone {
    let (c, front) = (arena.point_of(0), arena.front_of(0));
    let from = (c.0 + BEFORE * front.cos(), c.1 + BEFORE * front.sin());
    let to = arena.on_to_the_wall(from, (from.0 + 40.0 * front.cos(), from.1 + 40.0 * front.sin()));
    Zone::Lane { from, to, half: FRAME }
}

/// `notes[0]`: how many it had on its last plate, one more.
fn takes_pictures(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = match (arena.stands(PLATE), arena.stands(SHUTTER)) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    };
    let step = PHOTOGRAPHER.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (me, c) = (arena.player_soon_at(0), arena.point_of(0));
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        arena.take_the_pose(0, DOWN[0]);
    }
    let bare = is(4) || is(5);
    for n in 0..3 {
        (play.acts[n], play.bare[n]) = if bare { (tick, tick + 2) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    if is(4) || is(5) {
        arena.take_the_pose(0, if is(4) { FALLEN[k] } else { LIFTED[k] });
        if tick + 1 >= play.until {
            arena.take_the_pose(0, DOWN[k]);
        }
        return;
    }
    if is(0) {
        // One leg after the other.
        arena.take_the_pose(
            0,
            if (since / 45).is_multiple_of(2) { DOWN[k] } else { LEGS[k] + (since / 90 % 3) as usize },
        );
        let far = (me.0 - c.0).hypot(me.1 - c.1);
        if far > NEAR + 6.0 {
            let to = (me.0 + NEAR * (c.0 - me.0) / far, me.1 + NEAR * (c.1 - me.1) / far);
            play.runs[0].to = arena.spot_for(0, to);
            arena.run_on(play, 0, WALK, 2);
        } else {
            play.runs[0].to = me;
            arena.turn_to_its_way(play, 0, 1);
        }
        return;
    }
    if is(1) {
        if since == 0 {
            arena.take_the_pose(0, DOWN[k]);
        }
        if since < FOLLOWS {
            play.runs[0].to = me;
            arena.turn_to_its_way(play, 0, 3);
        }
        if since == FOLLOWS {
            arena.call_strike(frame(arena), SHOWS);
        }
        if since + 1 == FOLLOWS + SHOWS {
            // Who is in it, as the shutter opens.
            let zone = frame(arena);
            let late = arena.late_soon_at(1).filter(|&l| zone.depth(l) > 0.0);
            let ship = zone.depth(me) > 0.0;
            let two = late.is_some_and(|l| (l.0 - me.0).hypot(l.1 - me.1) > LATE_HUSHED);
            play.notes[0] = 1 + i32::from(ship) + i32::from(ship && two);
            if play.notes[0] == 3 {
                arena.call_off_the_strikes();
            }
        }
        if tick + 1 >= play.until {
            match play.notes[0] {
                3 => play.goes_on_to(ASIDE, tick, CRACKED.lasts),
                1 => play.goes_on_to(ASIDE + 1, tick, CHANGES.lasts),
                _ => {}
            }
            play.notes[0] = 0;
        }
        return;
    }
    if is(2) && since == 0 {
        arena.take_the_pose(0, DOWN[k]);
        arena.strike_the_player(SMOKE, 60, 162);
    }
    if is(3) && since.is_multiple_of(BETWEEN_LEGS) && since < 3 * BETWEEN_LEGS {
        let n = (since / BETWEEN_LEGS) as usize;
        arena.take_the_pose(0, LEGS[k] + n);
        let ahead = arena.player_soon_at(60);
        let far = (ahead.0 - c.0).hypot(ahead.1 - c.1).max(1.0);
        let from = (c.0 + 30.0 * (ahead.0 - c.0) / far, c.1 + 30.0 * (ahead.1 - c.1) / far);
        arena.call_strike(Zone::Lane { from, to: arena.on_to_the_wall(from, ahead), half: LEG }, 162);
    }
}
