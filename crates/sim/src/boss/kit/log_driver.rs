// SPDX-License-Identifier: GPL-3.0-or-later
//! The Log Driver, level 79: he runs on the floating logs, and never got his feet wet. The river is asleep, its
//! logs are gone; somebody calls them, and out he comes. Be quiet while he is on the river: there is no
//! log any more, he looks at his feet, and in he goes.

use super::{ASIDE, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks};
use crate::footprint::Side;
use crate::tuning::{WOOD_DEAF, WOOD_STAYS};

const SASH: &str = "sash";
const SHIRT: &str = "shirt";
const BOOTS: &str = "boots";
const OPEN: &[&str] = &[SASH, SHIRT, BOOTS];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 44.0,
        'g' => 32.0,
        _ => 18.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        // His boots are mirrors as long as they are dry: read as what else is hard on him.
        reads: |rows| {
            let dry: Vec<String> = rows.iter().map(|r| r.replace('m', "#")).collect();
            with_specks(&dry.iter().map(String::as_str).collect::<Vec<_>>(), "bgr")
        },
        pivots: vec![(40.0, 36.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(SASH, 'b', ALL, Role::Limb),
                Piece::new(SHIRT, 'g', ALL, Role::Limb),
                Piece::new(BOOTS, 'r', ALL, Role::Core),
                Piece::new("coat and pole", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-log-driver/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    WATER_GREEN "shape-water-green";
    WATER_RED "shape-water-red";
    DANCES "shape";
    DANCES_GREEN "shape-green";
    DANCES_RED "shape-red";
    POLE "shape-pole";
    POLE_GREEN "shape-pole-green";
    POLE_RED "shape-pole-red";
    ROLL "shape-rolls";
    ROLL_GREEN "shape-rolls-green";
    ROLL_RED "shape-rolls-red";
    STAMP "shape-stamps";
    STAMP_GREEN "shape-stamps-green";
    STAMP_RED "shape-stamps-red";
    LOOK "shape-looks";
    LOOK_GREEN "shape-looks-green";
    LOOK_RED "shape-looks-red";
    WIPE "shape-wipes";
    WIPE_GREEN "shape-wipes-green";
    WIPE_RED "shape-wipes-red";
}
/// By number, the first of three, one for each stage.
const IN_THE_WATER: usize = 0;
const ON_HIS_FEET: usize = 3;
const POLE_UP: usize = 6;
const FOOT_OUT: usize = 9;
const JUMPS: usize = 12;
const LOOKS_DOWN: usize = 15;
const WIPES_HIS_BROW: usize = 18;

pub(crate) static LOG_DRIVER: Recipe = Recipe {
    name: "THE LOG DRIVER",
    epithet: "he never got his feet wet",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-log-driver/shape-water.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-log-driver/shape.txt")),
    poses: &[
        (0, &WATER_GREEN),
        (0, &WATER_RED),
        (0, &DANCES),
        (0, &DANCES_GREEN),
        (0, &DANCES_RED),
        (0, &POLE),
        (0, &POLE_GREEN),
        (0, &POLE_RED),
        (0, &ROLL),
        (0, &ROLL_GREEN),
        (0, &ROLL_RED),
        (0, &STAMP),
        (0, &STAMP_GREEN),
        (0, &STAMP_RED),
        (0, &LOOK),
        (0, &LOOK_GREEN),
        (0, &LOOK_RED),
        (0, &WIPE),
        (0, &WIPE_GREEN),
        (0, &WIPE_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WAITS, ROLLS, DANCE, STAMPS, DANCE, SWINGS, DANCE] },
        Stage { standing: 2, pace: 1.0, steps: &[WAITS, SWINGS, DANCE, ROLLS, DANCE, STAMPS, DANCE] },
        Stage { standing: 0, pace: 1.0, steps: &[WAITS, STAMPS, DANCE, ROLLS, DANCE, SWINGS, DANCE] },
    ],
    aside: &[LOOKS, SWIMS, WIPES],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    back: 110.0,
    in_turn: OPEN,
    room: RoomOf {
        larger: true,
        storm: &[
            strip(Laid::Brook, (-32, -10), (-12, 10)),
            strip(Laid::Brook, (-7, -10), (7, 10)),
            strip(Laid::Brook, (12, -10), (32, 10)),
            strip(Laid::Log, (-12, -10), (-7, -4)),
            strip(Laid::Log, (-12, -4), (-7, 4)),
            strip(Laid::Log, (-12, 4), (-7, 10)),
            strip(Laid::Log, (7, -10), (12, -4)),
            strip(Laid::Log, (7, -4), (12, 4)),
            strip(Laid::Log, (7, 4), (12, 10)),
        ],
        ..NO_SHELTER
    },
    rule: Some(runs_on_the_logs),
    ..PLAIN
};

/// On his bank, until there is a log to step on.
const WAITS: Step = Step { lasts: 460, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const DANCE: Step = Step { lasts: 170, moves: Move::Rule(1), ..WAITS };
const ROLLS: Step = Step { lasts: SHOWS + 60, moves: Move::Rule(2), warns: true, ..WAITS };
const SWINGS: Step = Step { lasts: 210, moves: Move::Rule(3), warns: true, ..WAITS };
const STAMPS: Step = Step { lasts: 240, moves: Move::Rule(4), warns: true, ..WAITS };
/// At his feet: there is no log.
const LOOKS: Step = Step { lasts: 90, moves: Move::Rule(5), ..WAITS };
const SWIMS: Step = Step { lasts: 810, moves: Move::Rule(6), ..WAITS };
const WIPES: Step = Step { lasts: 330, moves: Move::Rule(7), ..WAITS };

const SHOWS: u64 = 171;
/// Where the middles of his two roads are, across, and where he stands on his bank, and on the middle log.
const ROADS: [f32; 2] = [-57.0, 57.0];
const BANK: f32 = -104.0;
const ON_THE_LOG: f32 = -18.0;
const RUN: f32 = 1.1;
/// How long he swims back, at the end of an opening.
const SWIMS_BACK: u64 = 100;
/// Farther down than that he is over the river.
const THE_RIVER: f32 = -56.0;
const LOG_HALF: f32 = 22.0;
/// In the last stage he goes back to his bank after so long a silence, unless a log bears the ship.
const WARY: u64 = 150;
const SPLASH: Shot = Shot { color: 0, speed: 0.7, radius: 4.0, waits: 0, bounces: 0 };
const PEBBLE: Shot = Shot { color: 0, speed: 0.9, radius: 3.5, waits: 0, bounces: 0 };

/// `runs[0]`: where he is, and goes; `notes[0]`: the road he takes; `notes[1]`: whether he is on the river.
fn runs_on_the_logs(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let k = arena.first_standing(&[SASH, SHIRT]);
    let step = LOG_DRIVER.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.runs[0].to = play.runs[0].at;
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, ON_HIS_FEET);
    }
    let bare = is(6) || is(7);
    play.lays_bare(3, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    let on = |arena: &Arena, road: i32| arena.in_its_frame((ROADS[road as usize], ON_THE_LOG));
    let under = |arena: &Arena, road: i32| arena.in_its_frame((ROADS[road as usize], 0.0));

    if is(5) || is(6) {
        arena.take_the_pose(0, if is(6) { IN_THE_WATER + k } else { LOOKS_DOWN + k });
        if is(6) && tick + SWIMS_BACK >= play.until {
            // To his own bank, before he gets out.
            let left = play.until.saturating_sub(tick).max(1) as f32;
            let to = arena.in_its_frame((arena.as_in_its_frame(c).0, BANK));
            play.runs[0].to = to;
            play.runs[0].at = (c.0 + (to.0 - c.0) / left, c.1 + (to.1 - c.1) / left);
            if tick.is_multiple_of(3) || left <= 1.0 {
                arena.puts_a_body(0, play.runs[0].at, play.swings, false);
            }
        } else if is(6) && tick.is_multiple_of(9) {
            // He turns to whoever looks at him, slowly: his boots go round with him.
            play.swings += turn(play.swings, to_me).clamp(-0.05, 0.05);
            arena.puts_a_body(0, c, play.swings, false);
        }
        if tick + 1 >= play.until {
            if is(5) {
                play.goes_on_to(ASIDE + 1, tick, SWIMS.lasts);
            } else {
                // Out, dripping.
                play.notes[1] = 0;
                arena.take_the_pose(0, ON_HIS_FEET + k);
            }
        }
        return;
    }

    // Whether the log he is on, or would step on, is there.
    // The one that only the ship keeps up does not bear him too: nobody called it for so long.
    let is_called = arena.quiet_for() <= WOOD_STAYS + WOOD_DEAF;
    let is_there = |arena: &Arena, road: i32| is_called && arena.is_borne_at(under(arena, road));
    if play.notes[1] == 0 {
        let x = arena.as_in_its_frame(me).0;
        let near = i32::from(x > 0.0);
        let road = if is_there(arena, near) { near } else { 1 - near };
        if is_there(arena, road) {
            play.notes = [road, 1, 0, 0];
            play.runs[0].to = on(arena, road);
        } else {
            play.runs[0].to = arena.in_its_frame((ROADS[near as usize], BANK));
        }
    } else if !is_there(arena, play.notes[0]) {
        // No log: down he goes, if he is over the water by now.
        if arena.as_in_its_frame(c).1 > THE_RIVER {
            arena.call_off_the_strikes();
            play.runs[0].at = on(arena, play.notes[0]);
            arena.puts_a_body(0, play.runs[0].at, play.swings, false);
            play.begins(ASIDE, tick, LOOKS.lasts);
            return;
        }
        play.notes[1] = 0;
    } else if k == 2 && arena.quiet_for() > WARY && !arena.is_ship_on_a_log() && !is(7) {
        play.runs[0].to = arena.in_its_frame((ROADS[play.notes[0] as usize], BANK));
        if (play.runs[0].to.0 - c.0).hypot(play.runs[0].to.1 - c.1) < 4.0 {
            play.notes[1] = 0;
        }
    } else if !is(7) {
        // Out again, if somebody calls.
        play.runs[0].to = on(arena, play.notes[0]);
    }

    if tick.is_multiple_of(3) {
        if !is(7) {
            play.runs[0].at = play.runs[0].on_by(3.0 * RUN).0;
        }
        play.swings += turn(play.swings, to_me).clamp(-0.1, 0.1);
        let pose = match () {
            _ if is(2) => FOOT_OUT,
            _ if is(3) => POLE_UP,
            _ if is(4) => JUMPS,
            _ if is(7) => WIPES_HIS_BROW,
            _ => ON_HIS_FEET,
        };
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, false);
    }
    if is(0) && play.notes[1] == 0 && since % 360 == 200 {
        arena.fan_from_a_body(0, (3, 0.3), PEBBLE, 30);
    }
    if is(0) && play.notes[1] == 1 && since > 60 {
        play.until = play.until.min(tick + 60);
    }
    if is(2) && since == 0 {
        let from = (c.0 + 30.0 * to_me.cos(), c.1 + 30.0 * to_me.sin());
        let to = arena.on_to_the_wall(c, arena.player_soon_at(40));
        arena.call_strike(Zone::Lane { from, to, half: LOG_HALF }, SHOWS);
    }
    if is(2) && tick + 1 >= play.until {
        play.goes_on_to(ASIDE + 2, tick, WIPES.lasts);
    }
    if is(3) && since == 0 {
        arena.strike_there((c.0 + 38.0 * to_me.cos(), c.1 + 38.0 * to_me.sin()), 44.0, 165);
    }
    if is(4) && since == 180 {
        arena.ring_from(c, 12, SPLASH);
    }
}
