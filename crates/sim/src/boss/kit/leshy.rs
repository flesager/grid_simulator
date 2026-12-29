// SPDX-License-Identifier: GPL-3.0-or-later
//! The Leshy, level 75: the master of the wood, as tall as what stands round him. Among his trees he is a
//! giant, and he never leaves them, but for one thing: a light in the open. Take the lantern out of his
//! wood, put it down far from any tree: he comes to blow it out, no taller than the grass.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use std::f32::consts::{PI, TAU};

const LICHEN: &str = "lichen";
const BEARD: &str = "beard";
const COAL: &str = "coal";
const OPEN: &[&str] = &[LICHEN, BEARD, COAL];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 42.0,
        'g' => 30.0,
        _ => 17.0,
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
                Piece::new(LICHEN, 'b', ALL, Role::Limb),
                Piece::new(BEARD, 'g', ALL, Role::Limb),
                Piece::new(COAL, 'r', ALL, Role::Core),
                Piece::new("bark", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

const TALL: (f32, f32) = (55.0, 51.0);
const SMALL: (f32, f32) = (30.0, 28.0);
macro_rules! poses {
    ($($name:ident $at:expr, $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-leshy/", $file, ".txt")), $at),
            ..PLAIN
        };)*
    };
}
poses! {
    BLOWS_GREEN SMALL, "shape-small-blows-green";
    BLOWS_RED SMALL, "shape-small-blows-red";
    LITTLE SMALL, "shape-small";
    LITTLE_GREEN SMALL, "shape-small-green";
    LITTLE_RED SMALL, "shape-small-red";
    WALKS_TALL TALL, "shape";
    WALKS_GREEN TALL, "shape-green";
    WITH_LANTERN TALL, "shape-lantern";
    LAUGH TALL, "shape-laughs";
    LAUGH_GREEN TALL, "shape-laughs-green";
    LAUGH_LANTERN TALL, "shape-laughs-lantern";
    THROW TALL, "shape-throws";
    THROW_GREEN TALL, "shape-throws-green";
    THROW_RED TALL, "shape-throws-red";
}
/// By number, the first of three, one for each stage.
const BLOWING: usize = 0;
const IN_THE_GRASS: usize = 3;
const AMONG_TREES: usize = 6;
const LAUGHING: usize = 9;
const ARM_UP: usize = 12;

pub(crate) static LESHY: Recipe = Recipe {
    name: "THE LESHY",
    epithet: "as tall as what stands round him",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-leshy/shape-small-blows.txt"), SMALL),
    medal: Some(include_str!("../../../../../art/monsters/boss-leshy/shape.txt")),
    poses: &[
        (0, &BLOWS_GREEN),
        (0, &BLOWS_RED),
        (0, &LITTLE),
        (0, &LITTLE_GREEN),
        (0, &LITTLE_RED),
        (0, &WALKS_TALL),
        (0, &WALKS_GREEN),
        (0, &WITH_LANTERN),
        (0, &LAUGH),
        (0, &LAUGH_GREEN),
        (0, &LAUGH_LANTERN),
        (0, &THROW),
        (0, &THROW_GREEN),
        (0, &THROW_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[PROWLS, ROOTS, PROWLS, PINES, PROWLS, LAUGHS] },
        Stage { standing: 2, pace: 1.0, steps: &[PROWLS, PINES, PROWLS, LAUGHS, PROWLS, ROOTS] },
        Stage { standing: 0, pace: 1.0, steps: &[PROWLS, PINES, PROWLS, ROOTS, PROWLS, PINES, PROWLS, LAUGHS] },
    ],
    aside: &[THREW, COMES, BLOWS, GOES_HOME],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        larger: true,
        storm: &[
            strip(Laid::Trunk, (-31, -23), (-27, -19)),
            strip(Laid::Trunk, (-20, -23), (-16, -19)),
            strip(Laid::Trunk, (-9, -23), (-5, -19)),
            strip(Laid::Trunk, (-9, -13), (-5, -9)),
            strip(Laid::Trunk, (-9, 9), (-5, 13)),
            strip(Laid::Trunk, (-9, 19), (-5, 23)),
            strip(Laid::Trunk, (-20, 19), (-16, 23)),
            strip(Laid::Trunk, (-31, 19), (-27, 23)),
            strip(Laid::Hook, (-4, 0), (-3, 1)),
        ],
        ..NO_SHELTER
    },
    rule: Some(is_master_of_the_wood),
    besides: Some(|play, tick| {
        let lies =
            (play.each[0].from > 0 && (play.each[0].from..play.each[0].until).contains(&tick)).then_some(play.prey);
        Besides::PineOnTheGround(lies)
    }),
    ..PLAIN
};

const PROWLS: Step = Step { lasts: 260, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const ROOTS: Step = Step { lasts: 330, moves: Move::Rule(1), warns: true, ..PROWLS };
const PINES: Step = Step { lasts: 190, moves: Move::Rule(2), warns: true, ..PROWLS };
const LAUGHS: Step = Step { lasts: 250, moves: Move::Rule(3), warns: true, ..PROWLS };
const THREW: Step = Step { lasts: 460, moves: Move::Rule(4), ..PROWLS };
/// To the light that is not where it should be; then he blows; then home, tall again.
const COMES: Step = Step { lasts: 900, moves: Move::Rule(5), ..PROWLS };
const BLOWS: Step = Step { lasts: 810, moves: Move::Rule(6), ..PROWLS };
const GOES_HOME: Step = Step { lasts: 900, moves: Move::Rule(7), ..PROWLS };

const SHOWS: u64 = 171;
/// His wood, from the middle of the room, and how far he goes about in it.
const HOME: (f32, f32) = (-106.0, 0.0);
const ABOUT: (f32, f32) = (10.0, 44.0);
/// Where the grass begins, and how far from a trunk he is no taller than it.
const GRASS: f32 = 6.0;
const SHADE: f32 = 78.0;
/// How far from the light he stops to blow.
const AT_ARMS_LENGTH: f32 = 45.0;
/// How near a wall he gets, tall and small.
const TALL_HOLDS: f32 = 56.0;
const SMALL_HOLDS: f32 = 34.0;
const WALK: f32 = 0.6;
const RUN: f32 = 0.95;
const LEAF: Shot = Shot { color: 1, speed: 0.7, radius: 4.0, waits: 0, bounces: 0 };

/// `runs[0]`: where he is, and goes; `prey`: where his last pine lies, `each[0]` since when and until when.
/// `notes[0]`: whether the ship took the lantern of his antler, in the last stage.
fn is_master_of_the_wood(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_standing(&[LICHEN, BEARD]);
    let step = LESHY.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    let home = arena.in_its_frame(HOME);
    if play.runs[0].at == (0.0, 0.0) {
        play.runs[0].at = home;
        play.runs[0].to = home;
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, AMONG_TREES);
        arena.puts_a_body(0, home, play.swings, false);
    }
    let bare = is(4) || is(6);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);

    // The lantern: on its hook, on his antler in the last stage, in her hand, or in the grass.
    if arena.lamp_in_hand() {
        play.notes[0] = 1;
    }
    if is(4) && since == 0 {
        // Where he puts it down to throw, at the edge of the grass, on her side.
        let side = if arena.as_in_its_frame(me).1 < 0.0 { -1.0 } else { 1.0 };
        play.aimed = arena.in_its_frame((-14.0, 30.0 * side));
    }
    let is_his = k == 2 && play.notes[0] == 0;
    if is_his {
        if is(4) {
            arena.set_a_lamp_down(play.aimed);
        } else {
            let (sin, cos) = play.swings.sin_cos();
            arena.keep_a_lamp((c.0 - 3.0 * cos + 40.0 * sin, c.1 - 3.0 * sin - 40.0 * cos));
        }
    }
    let light = arena.lamp_on_the_ground().filter(|_| !is_his);
    let lured = light.filter(|&l| arena.as_in_its_frame(l).0 > GRASS - 40.0);

    if let Some(l) = lured.filter(|_| play.aside().is_none()) {
        arena.call_off_the_strikes();
        play.aimed = l;
        play.begins(ASIDE + 1, tick, COMES.lasts);
        return;
    }
    if is(6) {
        arena.take_the_pose(0, BLOWING + k);
        // Taken from under his nose, or blown out: it hangs on its hook again.
        if light.is_none() || tick + 1 >= play.until {
            arena.hang_the_lamps();
            play.notes[0] = 0;
            play.goes_on_to(ASIDE + 3, tick, GOES_HOME.lasts);
        }
        return;
    }

    let tall = arena.as_in_its_frame(c).0 < GRASS || arena.is_near_a_trunk(c, SHADE);
    let pose = match () {
        _ if !tall => IN_THE_GRASS,
        _ if is(3) => LAUGHING,
        _ if is(4) || is(2) => ARM_UP,
        _ => AMONG_TREES,
    };
    if is(5) || is(7) {
        if is(5) {
            let Some(l) = light else {
                play.goes_on_to(ASIDE + 3, tick, GOES_HOME.lasts);
                return;
            };
            let far = (l.0 - c.0).hypot(l.1 - c.1).max(1.0);
            play.aimed = l;
            let to = (l.0 + AT_ARMS_LENGTH * (c.0 - l.0) / far, l.1 + AT_ARMS_LENGTH * (c.1 - l.1) / far);
            // As near as the walls let him.
            play.runs[0].to = arena.within_the_walls(to, if tall { TALL_HOLDS } else { SMALL_HOLDS });
        } else {
            play.runs[0].to = home;
        }
        if tick.is_multiple_of(3) {
            let run = play.runs[0];
            let (at, left) = run.on_by(3.0 * if is(5) && since > 60 { RUN } else { WALK });
            play.runs[0].at = arena.within_the_walls(at, if tall { TALL_HOLDS } else { SMALL_HOLDS });
            let wants =
                if is(5) { (play.aimed.1 - c.1).atan2(play.aimed.0 - c.0) } else { (home.1 - c.1).atan2(home.0 - c.0) };
            play.swings += turn(play.swings, wants).clamp(-0.12, 0.12);
            arena.take_the_pose(0, pose + k);
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
            if left < 3.0 {
                if is(5) && tall {
                    // Its light called a tree: he takes it back, and laughs.
                    arena.hang_the_lamps();
                    play.notes[0] = 0;
                    play.goes_on_to(ASIDE + 3, tick, GOES_HOME.lasts);
                } else if is(5) {
                    play.goes_on_to(ASIDE + 2, tick, BLOWS.lasts);
                } else {
                    play.until = tick + 1;
                }
            }
        }
        return;
    }

    if tick.is_multiple_of(3) {
        let frame = arena.as_in_its_frame(me);
        let to = (HOME.0 + (0.1 * frame.0).clamp(-ABOUT.0, ABOUT.0), (0.5 * frame.1).clamp(-ABOUT.1, ABOUT.1));
        play.runs[0].to = arena.in_its_frame(to);
        if is(0) {
            play.runs[0].at = play.runs[0].on_by(3.0 * WALK).0;
        }
        play.swings += turn(play.swings, to_me).clamp(-0.08, 0.08);
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }
    if is(1) && since.is_multiple_of(72) && since < 216 {
        // Fanned: at her, then on each side.
        let by = [0.0, 0.34, -0.34][(since / 72) as usize];
        let (sin, cos) = (to_me + by).sin_cos();
        let from = (c.0 + 20.0 * cos, c.1 + 20.0 * sin);
        let to = arena.on_to_the_wall(from, (from.0 + 10.0 * cos, from.1 + 10.0 * sin));
        arena.call_strike(Zone::Lane { from, to, half: 15.0 }, SHOWS);
    }
    if is(2) && since == 0 {
        play.prey = arena.player_soon_at(60);
        arena.strike_there(play.prey, 40.0, 180);
        play.each[0] = super::Does { what: 1, from: tick + 180, until: tick + 180 + 720 };
        if k == 1 {
            arena.strike_the_player(40.0, 120, 240);
        }
    }
    if (is(1) || is(2)) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE, tick, THREW.lasts);
    }
    if is(3) && since == 171 {
        for n in 0..14 {
            let angle = n as f32 * TAU / 14.0;
            // A gap behind him.
            if turn(play.swings + PI, angle).abs() > 0.45 {
                let on = |far: f32| (c.0 + far * angle.cos(), c.1 + far * angle.sin());
                arena.throw_there(on(58.0), on(120.0), LEAF);
            }
        }
    }
}
