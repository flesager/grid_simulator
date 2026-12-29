// SPDX-License-Identifier: GPL-3.0-or-later
//! The Star-nosed Mole, level 77: it feels the ship through the ground, and digs to the hole nearest to her.
//! Shut the hole before it, and it bumps its nose; it cannot turn in there, and backs out by the hole it came
//! from: be at that one.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_specks};
use crate::footprint::Side;

const LEFT: &str = "left hand";
const RIGHT: &str = "right hand";
const STAR: &str = "star";
const OPEN: &[&str] = &[LEFT, RIGHT, STAR];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 14.0,
        'g' => 11.0,
        _ => 6.0,
    }
}

fn drawn(shape: &'static str, pivot: (f32, f32)) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks(rows, "bgr"),
        pivots: vec![pivot],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(LEFT, 'b', ALL, Role::Limb),
                Piece::new(RIGHT, 'g', ALL, Role::Limb),
                Piece::new(STAR, 'r', ALL, Role::Core),
                Piece::new("fur", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $at:expr, $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!(
                "../../../../../art/monsters/boss-star-nosed-mole/", $file, ".txt"
            )), $at),
            ..PLAIN
        };)*
    };
}
const HEAD: (f32, f32) = (35.0, 30.0);
const BEHIND: (f32, f32) = (36.0, 35.0);
poses! {
    BACKS_GREEN BEHIND, "shape-backs-green";
    BACKS_RED BEHIND, "shape-backs-red";
    OUT HEAD, "shape";
    OUT_GREEN HEAD, "shape-green";
    OUT_RED HEAD, "shape-red";
    THROW HEAD, "shape-throws";
    THROW_GREEN HEAD, "shape-throws-green";
    THROW_RED HEAD, "shape-throws-red";
}
/// By number, the first of three, one for each stage.
const BACKING: usize = 0;
const HEAD_OUT: usize = 3;
const HANDS_BACK: usize = 6;

pub(crate) static STAR_NOSED_MOLE: Recipe = Recipe {
    name: "THE STAR-NOSED MOLE",
    epithet: "twenty-two fingers for a nose",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-star-nosed-mole/shape-backs.txt"), BEHIND),
    medal: Some(include_str!("../../../../../art/monsters/boss-star-nosed-mole/shape-red.txt")),
    poses: &[
        (0, &BACKS_GREEN),
        (0, &BACKS_RED),
        (0, &OUT),
        (0, &OUT_GREEN),
        (0, &OUT_RED),
        (0, &THROW),
        (0, &THROW_GREEN),
        (0, &THROW_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SEEKS, CAVES] },
        Stage { standing: 2, pace: 1.0, steps: &[SEEKS, CAVES] },
        Stage { standing: 0, pace: 1.0, steps: &[SEEKS, CAVES] },
    ],
    aside: &[COMES_UP, IS_OUT, GOES_BACK, BACKED_OUT],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        storm: &[
            strip(Laid::Trunk, (-16, -12), (-8, -4)),
            strip(Laid::Trunk, (8, -12), (16, -4)),
            strip(Laid::Trunk, (8, 4), (16, 12)),
            strip(Laid::Trunk, (-16, 4), (-8, 12)),
        ],
        ..NO_SHELTER
    },
    rule: Some(digs_to_the_ship),
    besides: Some(|play, tick| {
        let is_under = !matches!(play.aside(), Some(1 | 3)) && play.step != usize::MAX;
        Besides::Ridge {
            at: is_under.then_some(play.runs[0].at),
            bumped: play.aside() == Some(2) && tick < play.from + 90,
        }
    }),
    ..PLAIN
};

/// Under the ground, until it is at the hole it goes to.
const SEEKS: Step = Step { lasts: 1400, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
/// The ground caves in, from where it is to the wall, through the ship.
const CAVES: Step = Step { lasts: 230, moves: Move::Rule(1), warns: true, ..SEEKS };
const COMES_UP: Step = Step { lasts: SHOWS + 1, moves: Move::Rule(2), warns: true, ..SEEKS };
const IS_OUT: Step = Step { lasts: 330, moves: Move::Rule(3), ..SEEKS };
const GOES_BACK: Step = Step { lasts: 900, moves: Move::Rule(4), ..SEEKS };
const BACKED_OUT: Step = Step { lasts: 810, moves: Move::Rule(5), ..SEEKS };

const SHOWS: u64 = 180;
/// Its holes, from the middle of its room, each next to the one before.
pub(crate) const HOLES: [(f32, f32); 4] = [(-72.0, -48.0), (72.0, -48.0), (72.0, 48.0), (-72.0, 48.0)];
const DIGS: f32 = 0.85;
/// Backward it is slower.
const BACKWARD: f32 = 0.55;
const BURST: f32 = 50.0;
const LUMP: Shot = Shot { color: 0, speed: 0.8, radius: 5.0, waits: 0, bounces: 0 };

/// `runs[0]`: where it is, and the hole it digs to; `notes`: the hole it comes from, the one it is at or goes to
/// next, whether it already feinted.
fn digs_to_the_ship(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_standing(&[LEFT, RIGHT]);
    let step = STAR_NOSED_MOLE.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let (me, middle) = (arena.player_soon_at(0), arena.middle_of_the_lair());
    let hole = |n: i32| {
        let (x, y) = HOLES[n.rem_euclid(4) as usize];
        (middle.0 + x, middle.1 + y)
    };
    let nearest = |but: Option<i32>| {
        let far = |n: &i32| (hole(*n).0 - me.0).hypot(hole(*n).1 - me.1);
        (0..4).filter(|n| but != Some(*n)).min_by(|a, b| far(a).total_cmp(&far(b))).expect("four holes")
    };
    let bare = is(3) || is(5);
    play.lays_bare(3, bare, tick);
    let Some(_) = step else { return };
    if play.runs[0].at == (0.0, 0.0) {
        // It goes under where it is, by the hole that is the farthest from the ship.
        let far = |n: &i32| (hole(*n).0 - me.0).hypot(hole(*n).1 - me.1);
        let first = (0..4).max_by(|a, b| far(a).total_cmp(&far(b))).expect("four holes");
        play.notes = [first, first, 0, 0];
        play.runs[0].at = hole(first);
        play.runs[0].to = hole(first);
        arena.send_away(0);
    }

    if is(0) {
        let run = play.runs[0];
        let (at, left) = run.on_by(DIGS);
        play.runs[0].at = at;
        if left > DIGS {
            return;
        }
        let here = play.notes[1];
        let to = nearest(None);
        if here != to || play.notes[0] == here {
            // One hole on, by the shorter side; from the one it just left, any way.
            let by = (to - here).rem_euclid(4);
            let next = if by == 3 { here - 1 } else { here + 1 };
            play.notes[0] = here;
            play.notes[1] = next.rem_euclid(4);
            play.runs[0].to = hole(play.notes[1]);
            return;
        }
        play.begins(ASIDE, tick, COMES_UP.lasts);
        arena.strike_there(hole(here), BURST, SHOWS);
        return;
    }
    if is(1) && since == 0 {
        let c = play.runs[0].at;
        arena.call_strike(
            Zone::Lane { from: c, to: arena.on_to_the_wall(c, arena.player_soon_at(40)), half: 17.0 },
            171,
        );
    }
    if is(2) {
        let at = hole(play.notes[1]);
        // The slab is there, or comes: it bumps its nose, and the ground is still.
        if arena.is_shut_by_a_trunk(at) {
            arena.call_off_the_strikes();
            play.notes[2] = 0;
            play.runs[0].to = hole(play.notes[0]);
            play.begins(ASIDE + 2, tick, GOES_BACK.lasts);
            return;
        }
        if k == 1 && play.notes[2] == 0 && since == SHOWS / 2 {
            // A feint: on to the next one that is near.
            arena.call_off_the_strikes();
            play.notes[2] = 1;
            let to = nearest(Some(play.notes[1]));
            let by = (to - play.notes[1]).rem_euclid(4);
            let next = if by == 3 { play.notes[1] - 1 } else { play.notes[1] + 1 };
            play.notes[0] = play.notes[1];
            play.notes[1] = next.rem_euclid(4);
            play.runs[0].to = hole(play.notes[1]);
            play.step = 0;
            play.until = tick + SEEKS.lasts;
            return;
        }
        if tick + 1 >= play.until {
            play.notes[2] = 0;
            arena.take_the_pose(0, HEAD_OUT + k);
            arena.puts_a_body(0, at, (me.1 - at.1).atan2(me.0 - at.0), false);
            play.goes_on_to(ASIDE + 1, tick, IS_OUT.lasts);
        }
        return;
    }
    if is(3) {
        let c = hole(play.notes[1]);
        if since == 12 || k == 2 && since == 60 {
            arena.take_the_pose(0, HANDS_BACK + k);
            arena.fan_from_a_body(0, (5, 0.3), LUMP, 20);
        }
        if since == 40 {
            arena.take_the_pose(0, HEAD_OUT + k);
        }
        if k == 2 && since == 100 {
            // Its star sweeps round, on the ship's side.
            let way = (me.1 - c.1).atan2(me.0 - c.0);
            arena.strike_there((c.0 + 46.0 * way.cos(), c.1 + 46.0 * way.sin()), 40.0, 165);
        }
    }
    if is(4) {
        let (at, left) = play.runs[0].on_by(BACKWARD);
        play.runs[0].at = at;
        if left <= BACKWARD {
            // Out it comes, behind first, whatever lies on that hole.
            let from = hole(play.notes[1]);
            arena.open_a_trunk(at);
            arena.take_the_pose(0, BACKING + k);
            arena.puts_a_body(0, at, (from.1 - at.1).atan2(from.0 - at.0), false);
            play.begins(ASIDE + 3, tick, BACKED_OUT.lasts);
        }
        return;
    }
    if (is(3) || is(5)) && tick + 1 >= play.until {
        // It is there for whom it feels next.
        let here = if is(5) { play.notes[0] } else { play.notes[1] };
        play.notes = [here, here, 0, 0];
        play.runs[0].at = hole(here);
        play.runs[0].to = hole(here);
        arena.send_away(0);
    }
}
