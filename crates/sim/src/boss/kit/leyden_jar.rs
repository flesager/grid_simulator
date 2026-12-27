// SPDX-License-Identifier: GPL-3.0-or-later
//! The Leyden Jar, level 58: it walks, its chain drags behind it, and it fills with lightning until it
//! bursts out all round. With its foot and its chain in the same water, it empties through itself: one
//! rains on a hollow it has to cross.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, with_hints};
use crate::footprint::Side;

const GLASS: &[&str] = &["blue spark", "green spark", "red spark"];

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        // What a drawing does not show of it is a few cells of its tin.
        reads: |shape| with_hints(shape, &[(b'b', (33, 40)), (b'g', (40, 40)), (b'r', (47, 40))]),
        pivots: vec![(41.0, 53.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(GLASS[0], 'b', ALL, Role::Limb),
                Piece::new(GLASS[1], 'g', ALL, Role::Limb),
                Piece::new(GLASS[2], 'r', ALL, Role::Core),
                Piece::new("jar", '#', ALL, Role::Armor),
            ],
            |letter| match letter {
                'b' => 26.0,
                'g' => 40.0,
                _ => 45.0,
            },
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-leyden-jar/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    A_QUARTER "shape";
    HALF "shape-half";
    THREE_QUARTERS "shape-three-quarters";
    FULL "shape-full";
    OPEN_BEHIND "shape-open-red";
}

pub(crate) static LEYDEN_JAR: Recipe = Recipe {
    name: "THE LEYDEN JAR",
    epithet: "not for the kingdom of France",
    // Open at first: its parts are as strong as they are large there.
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-leyden-jar/shape-open.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-leyden-jar/shape-half.txt")),
    poses: &[(0, &A_QUARTER), (0, &HALF), (0, &THREE_QUARTERS), (0, &FULL), (0, &OPEN_BEHIND)],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WALKS, SPARKS] },
        Stage { standing: 2, pace: 1.0, steps: &[WALKS, SPARKS] },
        Stage { standing: 0, pace: 1.1, steps: &[WALKS, SPARKS] },
    ],
    aside: &[EMPTIED, HUMS, GAPES],
    keeps_aside: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    room: RoomOf {
        // Two hollows, and a rod in a corner for each, out of its way.
        storm: &[
            strip(Laid::Dry, (-23, -8), (-2, 8)),
            strip(Laid::Dry, (2, -8), (23, 8)),
            strip(Laid::Rod, (-28, 20), (-26, 22)),
            strip(Laid::Wire, (-26, 20), (-21, 21)),
            strip(Laid::Wire, (-22, 8), (-21, 20)),
            strip(Laid::Rod, (26, -22), (28, -20)),
            strip(Laid::Wire, (21, -21), (26, -20)),
            strip(Laid::Wire, (21, -20), (22, -8)),
        ],
        ..NO_SHELTER
    },
    besides: Some(|play, _| Besides::Chain { end: play.runs[1].at, is_up: play.notes[1] > 0 }),
    rule: Some(walks),
    ..PLAIN
};

const WALKS: Step = Step { lasts: 460, moves: Move::Rule(0), does: &[], open: &[], warns: false, yields: false };
/// Its knob glows, a line shows where.
const SPARKS: Step = Step { lasts: 200, moves: Move::Rule(1), warns: true, ..WALKS };
/// Dark, its glass open.
const EMPTIED: Step = Step { lasts: 900, moves: Move::Rule(2), open: GLASS, ..WALKS };
/// Full: it hums, then bursts out all round.
const HUMS: Step = Step { lasts: 272, moves: Move::Rule(3), warns: true, ..WALKS };
/// Its stopper is out for a while.
const GAPES: Step = Step { lasts: 640, ..EMPTIED };

/// How fast it walks, in cells per tick, and turns, a step of its drawing every so many ticks.
const PACE: f32 = 0.4;
const TURNS: u64 = 5;
/// It is full at so much; how much it takes in a tick, and twice that in the end; what a bolt gives it.
const BRIM: i32 = 9000;
const FILLS: [i32; 3] = [3, 3, 5];
const FED: i32 = 3000;
/// What emptying itself takes off the part that is bare.
const EMPTYING: f32 = 0.5;
/// Behind its point: the ring its chain hangs from, and how long that is, in cells; its feet, beside.
const RING: f32 = 50.0;
const CHAIN: f32 = 56.0;
const FOOT: (f32, f32) = (35.0, 17.0);
/// How far from its point the ground is under it, in cells.
const UNDER: f32 = 42.0;
/// How far its ring of sparks goes, and how near it one is safe.
const BURST: (f32, f32) = (52.0, 116.0);
const SPARK_WIDE: f32 = 13.0;
/// For how many ticks it lifts its chain before water, and how long it does not after that.
const LIFTS: i32 = 360;
const TIRED: i32 = -900;

/// `notes`: how full it is; for how long its chain is still up, or below 0 until it may lift it again.
/// `runs`: the second is the end of its chain.
fn walks(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let step = LEYDEN_JAR.step(*play).filter(|_| play.from <= tick);
    let standing = GLASS.iter().filter(|g| arena.stands(g)).count();
    let is_open = step.is_some_and(|s| !s.open.is_empty());
    let level = (play.notes[0] * 4 / BRIM).clamp(0, 3) as usize;
    arena.take_the_pose(
        0,
        match is_open {
            true if standing == 1 => 5,
            true => 0,
            false => 1 + level,
        },
    );
    let (at, angle) = (arena.point_of(0), arena.front_of(0));
    let (sin, cos) = angle.sin_cos();
    let behind = |far: f32, aside: f32| (at.0 - far * cos - aside * sin, at.1 - far * sin + aside * cos);
    // Its chain follows the ring it hangs from.
    let ring = behind(RING, 0.0);
    let end = play.runs[1].at;
    let far = (end.0 - ring.0).hypot(end.1 - ring.1);
    if step.is_none() || far > 300.0 {
        play.runs[1].at = behind(RING + CHAIN, 0.0);
    } else if far > CHAIN {
        play.runs[1].at = (ring.0 + CHAIN * (end.0 - ring.0) / far, ring.1 + CHAIN * (end.1 - ring.1) / far);
    }
    let Some(step) = step else { return };
    let since = tick - play.from;
    let end = play.runs[1].at;
    // What fills the others fills it.
    if !is_open && arena.lightning_through(0) {
        play.notes[0] = (play.notes[0] + FED).min(BRIM);
    }
    play.notes[1] -= play.notes[1].signum();
    if play.stage > 0 && play.notes[1] == 0 && !is_open {
        let ahead = (at.0 + 62.0 * cos, at.1 + 62.0 * sin);
        let sees = arena.hollow_ground().any(|(p, wet)| wet && (p.0 - ahead.0).hypot(p.1 - ahead.1) < 20.0);
        if sees {
            play.notes[1] = LIFTS;
        }
    }
    if play.notes[1] == 1 {
        play.notes[1] = TIRED;
    }
    let is_down = play.notes[1] <= 0;
    // Water creeps under it: it is so large that nothing one fires gets there.
    if tick.is_multiple_of(10) {
        let far = |p: (f32, f32)| (p.0 - at.0).hypot(p.1 - at.1);
        let round = arena.hollow_ground().filter(|(p, wet)| *wet && (UNDER..UNDER + 16.0).contains(&far(*p))).count();
        if round > 5 {
            arena.wet_the_ground(true, |p| far(p) < UNDER);
        }
    }
    let feet = [behind(FOOT.1, FOOT.0), behind(FOOT.1, -FOOT.0), at];
    if !is_open && is_down && feet.iter().any(|&f| arena.are_in_one_water(f, end)) {
        let next = GLASS.iter().find(|g| arena.stands(g)).expect("it stands");
        arena.wear_down(next, EMPTYING, events);
        arena.discharge_through_the_water(at, end);
        // Nor does it burst, if it was about to.
        arena.call_off_the_strikes();
        arena.wet_the_ground(false, |p| (p.0 - at.0) * (p.0 - at.0) + (p.1 - at.1) * (p.1 - at.1) < 130.0 * 130.0);
        play.notes[0] = 0;
        play.goes_on_to(ASIDE, tick, EMPTIED.lasts);
        return;
    }
    if !is_open && play.aside().is_none() {
        play.notes[0] += FILLS[play.stage];
        if play.notes[0] >= BRIM {
            play.goes_on_to(ASIDE + 1, tick, HUMS.lasts);
            return;
        }
    }
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                arena.takes_its_mark(play, 0);
            }
            let me = arena.player_soon_at(0);
            if tick.is_multiple_of(TURNS) {
                arena.turn_by_hand(0, (me.1 - at.1).atan2(me.0 - at.0), 1, events);
            }
            // The way it faces, never against the wall.
            let to = (at.0 + 40.0 * cos, at.1 + 40.0 * sin);
            play.runs[0].to = arena.spot_for(0, to);
            if arena.run_on(play, 0, PACE, 0) {
                // Something stands there: back, to the middle of its room.
                play.runs[0].to = arena.middle_of_the_lair();
                arena.run_on(play, 0, PACE, 0);
            }
            // Who is behind it is swept.
            let p = arena.player_soon_at(0);
            let (dx, dy) = (end.0 - ring.0, end.1 - ring.1);
            let long = dx.hypot(dy).max(1.0);
            let along = (((p.0 - ring.0) * dx + (p.1 - ring.1) * dy) / long).clamp(0.0, long);
            let near = (ring.0 + along * dx / long, ring.1 + along * dy / long);
            let off = (p.0 - near.0, p.1 - near.1);
            if is_down && off.0.hypot(off.1) < 9.0 {
                let away = off.0.hypot(off.1).max(0.5);
                arena.strike_the_player_down((off.0 / away, off.1 / away), events);
            }
        }
        Move::Rule(1) if since == 0 => {
            let knob = (at.0 + 40.0 * cos, at.1 + 40.0 * sin);
            let lanes = if play.notes[0] * 4 > 3 * BRIM { 2 } else { 1 };
            // Where one goes first: who only walks round it is not left in peace.
            for ahead in [162, 40].into_iter().take(lanes) {
                let to = arena.on_to_the_wall(knob, arena.player_round(at, ahead));
                arena.call_strike(Zone::Lane { from: knob, to, half: SPARK_WIDE }, 162);
            }
        }
        Move::Rule(3) => {
            if since == 0 {
                arena.call_strike(Zone::Ring { at, inner: BURST.0, outer: BURST.1 }, 270);
            }
            if tick + 1 >= play.until {
                play.notes[0] = BRIM / 2;
                play.goes_on_to(ASIDE + 2, tick, GAPES.lasts);
            }
        }
        _ => {}
    }
}
