// SPDX-License-Identifier: GPL-3.0-or-later
//! The Raiju, level 52: the thunder beast, in the cloud over its room. It comes down with the
//! lightning, its claws stuck in the rod: by itself near the player, or on the rod they call it to,
//! and then for longer.

use super::{ASIDE, Do, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Timed};
use super::{Laid, strip};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_hints};
use crate::footprint::Side;

/// What it shows, one after the other, in the same place.
const WEAK: &[&str] = &["back", "underfur", "belly"];

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        // What a drawing does not show of it is a few cells of its head.
        reads: |shape| with_hints(shape, &[(b'g', (17, 65)), (b'b', (26, 66)), (b'r', (35, 65))]),
        pivots: vec![(27.0, 40.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(WEAK[0], 'g', ALL, Role::Limb),
                Piece::new(WEAK[1], 'b', ALL, Role::Limb),
                Piece::new(WEAK[2], 'r', ALL, Role::Core),
                Piece::new("coat", '#', ALL, Role::Armor),
            ],
            |letter| match letter {
                'g' => 26.0,
                'b' => 650.0,
                _ => 700.0,
            },
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-raiju/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    LEAPS_GREEN "shape";
    CLIMBS_GREEN "shape-climbs";
    STUCK_BLUE "shape-stuck-blue";
    LEAPS_BLUE "shape-blue";
    CLIMBS_BLUE "shape-climbs-blue";
    STUCK_RED "shape-stuck-red";
    LEAPS_RED "shape-red";
    CLIMBS_RED "shape-climbs-red";
}
/// The place of each among the drawings of a stage.
const STUCK: usize = 0;
const LEAPING: usize = 1;
const CLIMBING: usize = 2;

pub(crate) static RAIJU: Recipe = Recipe {
    name: "THE RAIJU",
    epithet: "it comes down with the lightning",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-raiju/shape-stuck.txt")),
    poses: &[
        (0, &LEAPS_GREEN),
        (0, &CLIMBS_GREEN),
        (0, &STUCK_BLUE),
        (0, &LEAPS_BLUE),
        (0, &CLIMBS_BLUE),
        (0, &STUCK_RED),
        (0, &LEAPS_RED),
        (0, &CLIMBS_RED),
    ],
    stages: &[
        Stage {
            standing: 3,
            pace: 1.0,
            steps: &[IN_THE_CLOUD, LANDS, PANTS, CROUCHES, LEAPS, CROUCHES, LEAPS, GOES, CLIMBS],
        },
        Stage {
            standing: 2,
            pace: 1.0,
            steps: &[IN_THE_CLOUD, LANDS, PANTS, AIMS_AHEAD, LEAPS, CROUCHES, LEAPS, AIMS_AHEAD, LEAPS, GOES, CLIMBS],
        },
        Stage {
            standing: 0,
            pace: 1.0,
            steps: &[IN_THE_CLOUD, LANDS, PANTS, AIMS_AHEAD, LEAPS, CROUCHES, LEAPS, AIMS_AHEAD, LEAPS, GOES, CLIMBS],
        },
    ],
    aside: &[CAUGHT, AIMS_AHEAD, LEAPS, GOES, CLIMBS],
    keeps_aside: true,
    drawn: Some(Side::Bottom),
    climbs: true,
    one_by_one: true,
    room: RoomOf {
        storm: &[
            strip(Laid::Rod, (-10, -8), (-8, -6)),
            strip(Laid::Rod, (8, -8), (10, -6)),
            strip(Laid::Rod, (8, 6), (10, 8)),
            strip(Laid::Rod, (-10, 6), (-8, 8)),
        ],
        ..NO_SHELTER
    },
    rule: Some(up_and_down),
    ..PLAIN
};

/// A glow in the cloud, that drifts to the player.
const IN_THE_CLOUD: Step = Step { lasts: 420, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
/// It comes down by itself, on the rod nearest to them, that sparks before.
const FALLS: u64 = 180;
const LANDS: Step = Step { lasts: FALLS + 2, moves: Move::Rule(1), ..IN_THE_CLOUD };
const PANTS: Step = Step {
    lasts: 300,
    moves: Move::Rule(2),
    does: &[Timed::first(Do::Fan { count: 5, spread: 0.35, shot: SPARK, ahead: 100 })],
    open: WEAK,
    ..IN_THE_CLOUD
};
/// Called there: its claws are deep in the rod.
const CAUGHT: Step = Step { lasts: 720, does: &[], ..PANTS };
/// Then through where they are, to the wall.
const CROUCHES: Step = Step { lasts: 156, moves: Move::Eye { ahead: 30, half: 17.0 }, warns: true, ..IN_THE_CLOUD };
/// Where they will be, if they go on round.
const AIMS_AHEAD: Step = Step { moves: Move::Eye { ahead: 150, half: 17.0 }, ..CROUCHES };
const LEAPS: Step = Step { lasts: 300, moves: Move::Dash { speed: 1.5, half: 17.0 }, ..IN_THE_CLOUD };
/// Up the nearest rod.
const GOES: Step = Step { lasts: 420, moves: Move::Rule(3), ..IN_THE_CLOUD };
const CLIMBS: Step = Step {
    lasts: 180,
    moves: Move::Rule(4),
    does: &[Timed { at: 170, every: 0, does: Do::Ring { count: 5, shot: SPARK, ahead: 0 } }],
    open: WEAK,
    ..IN_THE_CLOUD
};
const SPARK: Shot = Shot { color: 0, speed: 0.9, radius: 4.0, waits: 40, bounces: 0 };

/// How far out from a rod its point is, once its claws are in it, in cells; how wide it lands.
const OUT: f32 = 44.0;
const LANDS_ON: f32 = 34.0;
/// For how long it shows, at the least, where it comes down.
const WARNS: u64 = 144;
/// How far from a rod it has room to turn, and how long it takes to get there from one.
const CLEAR: f32 = 58.0;
const LETS_GO: u64 = 30;

/// `notes`: the rod it comes down on, or climbs, from 1; the last one it was called to.
fn up_and_down(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let Some(step) = RAIJU.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let c = arena.middle_of_the_lair();
    let rods = arena.rods_of_the_lair();
    if rods.is_empty() {
        return;
    }
    // Where it holds a rod: its back to the outside of the room.
    let by = |k: usize| {
        let (x, y) = rods[k].at;
        let far = (x - c.0).hypot(y - c.1).max(1.0);
        (x + OUT * (x - c.0) / far, y + OUT * (y - c.1) / far)
    };
    let nearest = |to: (f32, f32)| {
        let far = |k: &usize| (rods[*k].at.0 - to.0).hypot(rods[*k].at.1 - to.1);
        (0..rods.len()).min_by(|a, b| far(a).total_cmp(&far(b))).expect("a rod")
    };
    let drawings = 3 * play.stage;
    let last = play.stage + 1 == RAIJU.stages.len();
    // Torn off the rod it was called to, it is no less angry: one leap, then up again.
    let is_over = match step.moves {
        Move::Dash { speed, .. } => {
            let run = play.runs[0];
            since > 0 && (run.to.0 - run.at.0).hypot(run.to.1 - run.at.1) <= 1.1 * speed
        }
        _ => tick + 1 >= play.until,
    };
    if let (true, Some(k @ 0..=2)) = (is_over, play.aside()) {
        play.goes_on_to(ASIDE + k + 1, tick, RAIJU.aside[k + 1].lasts);
        return;
    }
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                arena.goes_aloft(0);
                arena.take_the_pose(0, drawings + STUCK);
            }
            let me = arena.player_soon_at(60);
            arena.drift_aloft(0, me, 0.5);
            // Called: it goes to one, but not twice running to the same one in the end; and never where
            // lightning is about to fall, for one could not get away.
            let is_in_time = |k: usize| rods[k].falls && rods[k].since + WARNS <= FALLS;
            let called = (0..rods.len()).find(|&k| is_in_time(k) && !(last && play.notes[1] == k as i32 + 1));
            if let Some(k) = called.filter(|_| play.notes[0] == 0) {
                play.notes = [k as i32 + 1, k as i32 + 1, 0, 0];
                arena.strike_there(by(k), LANDS_ON, FALLS - rods[k].since);
                play.until = tick + 2 * FALLS;
            }
            if play.notes[0] > 0 {
                let k = play.notes[0] as usize - 1;
                arena.drift_aloft(0, rods[k].at, 2.0);
                if rods[k].struck {
                    play.notes[0] = 0;
                    arena.lands_facing(0, by(k), rods[k].at);
                    play.goes_on_to(ASIDE, tick, CAUGHT.lasts);
                } else if !rods[k].falls {
                    // Called off: it can be called again.
                    play.notes[0] = 0;
                }
            }
        }
        Move::Rule(1) => {
            if since == 0 {
                let k = nearest(arena.player_soon_at(120));
                play.notes[2] = k as i32;
                arena.strike_there(by(k), LANDS_ON, FALLS);
            }
            let k = play.notes[2] as usize;
            arena.drift_aloft(0, rods[k].at, 1.2);
            if since == FALLS {
                arena.lands_facing(0, by(k), rods[k].at);
            }
        }
        Move::Eye { .. } | Move::Dash { .. } if since == 0 => arena.take_the_pose(0, drawings + LEAPING),
        // Off the rod it held first: it has no room to turn beside it.
        Move::Eye { .. } if since < LETS_GO => {
            let rod = rods[nearest(arena.point_of(0))].at;
            let at = arena.point_of(0);
            if (at.0 - rod.0).hypot(at.1 - rod.1) < CLEAR {
                arena.backs_away(play, 0, rod, 0.9);
            }
        }
        // Another one may stand on its way.
        Move::Eye { .. } if since == LETS_GO => arena.stop_before_what_stands(play, 0),
        Move::Rule(3) => {
            if since == 0 {
                arena.takes_its_mark(play, 0);
                let at = arena.point_of(0);
                play.notes[2] = nearest(at) as i32;
            }
            let k = play.notes[2] as usize;
            play.runs[0].to = by(k);
            if arena.run_on(play, 0, 1.1, 5) {
                arena.look_at(0, rods[k].at);
                match play.aside() {
                    Some(_) => play.goes_on_to(ASIDE + 4, tick, CLIMBS.lasts),
                    None => play.until = tick + 1,
                }
            }
        }
        Move::Rule(4) if since == 0 => arena.take_the_pose(0, drawings + CLIMBING),
        Move::Rule(2) if play.stage > 0 || since == 0 => arena.take_the_pose(0, drawings + STUCK),
        _ => {}
    }
}
