// SPDX-License-Identifier: GPL-3.0-or-later
//! The Knife Thrower, level 67: he outlines whoever stands before him, and never touches them. Who does
//! not move has seven knives round them, that he has to come and pull out one by one, bent double, his
//! board tipped up off his back. No lamps: a rest from the late one.

use super::{ASIDE, Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, Stage, Step};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_specks};
use crate::footprint::Side;
use std::f32::consts::TAU;

const JACKET: &str = "back of his jacket";
const SASH: &str = "sash";
const BELT: &str = "belt of knives";
const OPEN: &[&str] = &[JACKET, SASH, BELT];

/// The parts that a drawing does not show are specks there: as strong as if they were whole.
fn strength(letter: char) -> f32 {
    match letter {
        'b' => 24.0,
        'g' => 39.0 * 316.0 / 9.0,
        _ => 9.0 * 330.0 / 9.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![(33.0, 37.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(JACKET, 'b', ALL, Role::Limb),
                Piece::new(SASH, 'g', ALL, Role::Limb),
                Piece::new(BELT, 'r', ALL, Role::Core),
                Piece::new("board", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-knife-thrower/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    WALKS "shape";
    FAN "shape-fan";
    ONE "shape-one";
    THREE "shape-three";
    SPARE "shape-spare";
    BENT_GREEN "shape-bent-green";
    SPARE_GREEN "shape-spare-green";
    BENT_RED "shape-bent-red";
    SPARE_RED "shape-spare-red";
}
/// By number, the first being bent, blue.
const BENT: [usize; 3] = [0, 6, 8];
const SPARES: [usize; 3] = [5, 7, 9];
const UPRIGHT: usize = 1;
const WITH_A_FAN: usize = 2;
const WITH_ONE: usize = 3;
const WITH_THREE: usize = 4;

pub(crate) static KNIFE_THROWER: Recipe = Recipe {
    name: "THE KNIFE THROWER",
    epithet: "do not move",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-knife-thrower/shape-bent.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-knife-thrower/shape.txt")),
    poses: &[
        (0, &WALKS),
        (0, &FAN),
        (0, &ONE),
        (0, &THREE),
        (0, &SPARE),
        (0, &BENT_GREEN),
        (0, &SPARE_GREEN),
        (0, &BENT_RED),
        (0, &SPARE_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[STALKS, OUTLINE, STALKS, APPLE, STALKS, OUTLINE] },
        Stage { standing: 2, pace: 1.0, steps: &[STALKS, APPLE, STALKS, OUTLINE, STALKS, LANES, STALKS, OUTLINE] },
        Stage { standing: 0, pace: 1.0, steps: &[STALKS, OUTLINE, STALKS, LANES, STALKS, APPLE, STALKS, OUTLINE] },
    ],
    aside: &[FETCHES, REACHES],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: NO_SHELTER,
    rule: Some(throws),
    besides: Some(|play, _| {
        Besides::Knives(std::array::from_fn(|k| (play.notes[0] & (1 << k) != 0).then(|| place(play.aimed, k))))
    }),
    ..PLAIN
};

const STALKS: Step = Step { lasts: 200, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// Seven knives, one after the other, round where one stood as he raised his hand.
const OUTLINE: Step = Step { lasts: AIMS + SHOWS + 7 * APART + 30, moves: Move::Rule(1), warns: true, ..STALKS };
/// One, at them.
const APPLE: Step = Step { lasts: SHOWS + 30, moves: Move::Rule(2), warns: true, ..STALKS };
const LANES: Step = Step { lasts: SHOWS + 30, moves: Move::Rule(3), warns: true, ..STALKS };
/// He goes and pulls them out.
const FETCHES: Step = Step { lasts: 1700, moves: Move::Rule(4), ..STALKS };
/// He takes others out of his boot.
const REACHES: Step = Step { lasts: 250, moves: Move::Rule(5), ..STALKS };

const SHOWS: u64 = 180;
const AIMS: u64 = 60;
/// Between two knives of an outline; how far from where one stood they land, and how wide each hits.
const APART: u64 = 26;
const ROUND: f32 = 14.0;
const KNIFE: f32 = 4.5;
const COUNT: usize = 7;
/// How far one may have moved for a knife to stand where he wanted it.
const STILL: f32 = 11.0;
/// So many have to stand for him to go and fetch them; how long each takes him.
const ENOUGH: u32 = 3;
const PULLS: u64 = 160;
/// How fast he walks, and to his knives; how far from one he stops.
const WALK: f32 = 0.45;
const HURRIES: f32 = 1.1;
const NEAR: f32 = 86.0;
/// How far before him the knife he pulls is.
const ARM: f32 = 35.0;
const HEART: f32 = 34.0;
/// Half of a lane, and how far apart two are.
const LANE: (f32, f32) = (12.0, 42.0);

/// Where the knife of this number of an outline lands.
fn place(at: (f32, f32), k: usize) -> (f32, f32) {
    let (sin, cos) = (k as f32 * TAU / COUNT as f32 + 0.3).sin_cos();
    (at.0 + ROUND * cos, at.1 + ROUND * sin)
}

/// `aimed`: where one stood. `notes`: the knives that stand there, a bit for each; the tick he got to
/// them, in `each[0].from`.
fn throws(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let color = match (arena.stands(JACKET), arena.stands(SASH)) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    };
    let step = KNIFE_THROWER.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    let c = arena.point_of(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        arena.take_the_pose(0, UPRIGHT);
    }
    let bends = (is(4) && play.each[0].from > 0) || is(5);
    for k in 0..3 {
        (play.acts[k], play.bare[k]) = if bends { (tick, tick + 2) } else { (0, 0) };
    }
    if step.is_none() {
        return;
    }
    let toward = |at: (f32, f32), far: f32| {
        let long = (c.0 - at.0).hypot(c.1 - at.1).max(1.0);
        (at.0 + far * (c.0 - at.0) / long, at.1 + far * (c.1 - at.1) / long)
    };
    if is(0) {
        if since == 0 {
            arena.take_the_pose(0, UPRIGHT);
        }
        // Up to them, but not on them: then he only turns.
        let far = (me.0 - c.0).hypot(me.1 - c.1);
        play.runs[0].to = arena.spot_for(0, toward(me, NEAR));
        if far > NEAR + 6.0 {
            arena.run_on(play, 0, WALK, 3);
        } else {
            play.runs[0].to = me;
            arena.turn_to_its_way(play, 0, 2);
        }
        return;
    }
    if (is(1) || is(2) || is(3)) && since < 60 {
        play.runs[0].to = me;
        arena.turn_to_its_way(play, 0, 3);
    }
    if is(1) {
        if since == 0 {
            arena.take_the_pose(0, WITH_A_FAN);
        }
        // He takes his time to aim: who stops as he raises his hand has stopped by then.
        if since < AIMS {
            return;
        }
        let since = since - AIMS;
        if since == 0 {
            (play.aimed, play.notes[0]) = (me, 0);
            for k in 0..COUNT {
                let at = place(me, k);
                if arena.is_in_the_room(at) {
                    arena.strike_there(at, KNIFE, SHOWS + k as u64 * APART);
                }
            }
        }
        let k = (since.saturating_sub(SHOWS) / APART) as usize;
        if since >= SHOWS && (since - SHOWS).is_multiple_of(APART) && k < COUNT {
            let still = (me.0 - play.aimed.0).hypot(me.1 - play.aimed.1) < STILL;
            if still && arena.is_in_the_room(place(play.aimed, k)) {
                play.notes[0] |= 1 << k;
            }
        }
        if tick + 1 >= play.until {
            if play.notes[0].count_ones() >= ENOUGH {
                play.each[0].from = 0;
                play.goes_on_to(ASIDE, tick, FETCHES.lasts);
            } else {
                play.notes[0] = 0;
                play.goes_on_to(ASIDE + 1, tick, REACHES.lasts);
            }
        }
        return;
    }
    if is(2) && since == 0 {
        arena.take_the_pose(0, WITH_ONE);
        arena.strike_there(me, HEART, SHOWS);
    }
    if is(3) && since == 0 {
        arena.take_the_pose(0, WITH_THREE);
        let ahead = arena.player_soon_at(30);
        let far = (ahead.0 - c.0).hypot(ahead.1 - c.1).max(1.0);
        let (ux, uy) = ((ahead.0 - c.0) / far, (ahead.1 - c.1) / far);
        for k in [-1.0, 0.0, 1.0] {
            let aside = k * LANE.1;
            let from = (c.0 - aside * uy, c.1 + aside * ux);
            let to = arena.on_to_the_wall(from, (from.0 + 50.0 * ux, from.1 + 50.0 * uy));
            arena.call_strike(Zone::Lane { from, to, half: LANE.0 }, SHOWS);
        }
    }
    if (is(2) || is(3)) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE + 1, tick, REACHES.lasts);
        return;
    }
    if is(5) {
        if since == 0 {
            arena.take_the_pose(0, SPARES[color]);
        }
        if tick + 1 >= play.until {
            arena.take_the_pose(0, UPRIGHT);
        }
        return;
    }
    if is(4) {
        let left: Vec<usize> = (0..COUNT).filter(|k| play.notes[0] & (1 << k) != 0).collect();
        let Some(&k) = left.first() else {
            arena.take_the_pose(0, UPRIGHT);
            play.until = tick + 1;
            return;
        };
        if play.each[0].from == 0 {
            // There first, upright.
            play.runs[0].to = toward(play.aimed, ARM + 2.0);
            if arena.run_on(play, 0, HURRIES, 4) || since > 360 {
                play.each[0].from = tick;
                play.runs[0].to = play.aimed;
                arena.take_the_pose(0, BENT[color]);
            }
            return;
        }
        // From one to the next, without standing up.
        arena.take_the_pose(0, BENT[color]);
        let done = tick - play.each[0].from;
        if done > 0 && done.is_multiple_of(PULLS) {
            play.notes[0] &= !(1 << k);
        }
    }
}
