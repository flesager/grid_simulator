// SPDX-License-Identifier: GPL-3.0-or-later
//! The Bat, level 74: it sees what answers. It cries, and dives at whatever its ring touches; a trunk stops
//! the ring, and nothing answers but a tree. Be behind one when it cries: it comes and hangs there to
//! listen, its ears open, just round the trunk.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, turn, with_specks_in};
use crate::footprint::Side;
use crate::structure::Rect;
use std::f32::consts::PI;

const LEFT_EAR: &str = "left ear";
const RIGHT_EAR: &str = "right ear";
const NOSE: &str = "nose";
const CHEST: &str = "chest";
const OPEN: &[&str] = &[LEFT_EAR, RIGHT_EAR, NOSE, CHEST];
const LEFT: Rect = (0, 0, 42, 66);
const RIGHT: Rect = (42, 0, 84, 66);
const WHOLE: Rect = (0, 0, 84, 66);

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 13.0,
        'g' => 16.0,
        _ => 9.0,
    }
}

fn drawn(shape: &'static str) -> Blueprint {
    Blueprint {
        in_order: true,
        reads: |rows| with_specks_in(rows, &[('b', LEFT), ('b', RIGHT), ('g', WHOLE), ('r', WHOLE)]),
        pivots: vec![(42.0, 33.0)],
        ..Blueprint::new(
            shape,
            vec![
                Piece::new(LEFT_EAR, 'b', LEFT, Role::Limb),
                Piece::new(RIGHT_EAR, 'b', RIGHT, Role::Limb),
                Piece::new(NOSE, 'g', ALL, Role::Limb),
                Piece::new(CHEST, 'r', ALL, Role::Core),
                Piece::new("wings", '#', ALL, Role::Armor),
            ],
            strength,
        )
    }
}

macro_rules! poses {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || drawn(include_str!(concat!("../../../../../art/monsters/boss-bat/", $file, ".txt"))),
            ..PLAIN
        };)*
    };
}
poses! {
    HANGS_GREEN "shape-hangs-green";
    HANGS_RED "shape-hangs-red";
    FLIES "shape";
    FLIES_GREEN "shape-green";
    FLIES_RED "shape-red";
    CRY "shape-cries";
    CRY_GREEN "shape-cries-green";
    CRY_RED "shape-cries-red";
    BEAT "shape-beats";
    BEAT_GREEN "shape-beats-green";
    BEAT_RED "shape-beats-red";
    CLING "shape-clings";
    CLING_GREEN "shape-clings-green";
    CLING_RED "shape-clings-red";
}
/// By number, the first of three, one for each stage.
const HANGING: usize = 0;
const IN_FLIGHT: usize = 3;
const MOUTH_OPEN: usize = 6;
const WINGS_UP: usize = 9;
const ON_THE_WALL: usize = 12;

pub(crate) static BAT: Recipe = Recipe {
    name: "THE BAT",
    epithet: "it sees what answers",
    blueprint: || drawn(include_str!("../../../../../art/monsters/boss-bat/shape-hangs.txt")),
    medal: Some(include_str!("../../../../../art/monsters/boss-bat/shape.txt")),
    poses: &[
        (0, &HANGS_GREEN),
        (0, &HANGS_RED),
        (0, &FLIES),
        (0, &FLIES_GREEN),
        (0, &FLIES_RED),
        (0, &CRY),
        (0, &CRY_GREEN),
        (0, &CRY_RED),
        (0, &BEAT),
        (0, &BEAT_GREEN),
        (0, &BEAT_RED),
        (0, &CLING),
        (0, &CLING_GREEN),
        (0, &CLING_RED),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[HOVERS, CRIES, HOVERS, DROPS, HOVERS, CRIES, HOVERS, BEATS] },
        Stage { standing: 2, pace: 1.0, steps: &[HOVERS, CRIES, HOVERS, BEATS, HOVERS, CRIES, HOVERS, DROPS] },
        Stage { standing: 0, pace: 1.0, steps: &[HOVERS, CRIES, HOVERS, DROPS, HOVERS, CRIES, HOVERS, BEATS] },
    ],
    aside: &[DIVES, CLINGS, COMES, HANGS],
    keeps_aside: true,
    goes_on: true,
    one_by_one: true,
    drawn: Some(Side::Bottom),
    in_turn: OPEN,
    room: RoomOf {
        storm: &[
            strip(Laid::Trunk, (-15, -12), (-11, -8)),
            strip(Laid::Trunk, (11, -12), (15, -8)),
            strip(Laid::Trunk, (-15, 8), (-11, 12)),
            strip(Laid::Trunk, (11, 8), (15, 12)),
        ],
        ..NO_SHELTER
    },
    rule: Some(listens_to_itself),
    besides: Some(|play, tick| {
        let rings = [play.each[0], play.each[1]].map(|ring| {
            (ring.from > 0 && ring.from <= tick)
                .then(|| (play.runs[1 + usize::from(ring.what)].at, reach(ring.from, tick)))
        });
        Besides::Cries(rings)
    }),
    ..PLAIN
};

const HOVERS: Step = Step { lasts: 240, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const CRIES: Step = Step { lasts: OPENS + 2 * BETWEEN + RINGS, moves: Move::Rule(1), warns: true, ..HOVERS };
const BEATS: Step = Step { lasts: 330, moves: Move::Rule(2), warns: true, ..HOVERS };
const DROPS: Step = Step { lasts: 380, moves: Move::Rule(3), warns: true, ..HOVERS };
const DIVES: Step = Step { lasts: 320, moves: Move::Rule(4), warns: true, ..HOVERS };
const CLINGS: Step = Step { lasts: 330, moves: Move::Rule(5), ..HOVERS };
/// To the tree that answered.
const COMES: Step = Step { lasts: 110, moves: Move::Rule(6), ..HOVERS };
const HANGS: Step = Step { lasts: 810, moves: Move::Rule(7), ..HOVERS };

/// How long its mouth is open before the ring; between two cries, from the second stage on; how long a ring
/// goes, and how fast.
const OPENS: u64 = 162;
const BETWEEN: u64 = 135;
const RINGS: u64 = 210;
const RING_SPEED: f32 = 1.5;
const SHOWS: u64 = 171;
const DIVE_HALF: f32 = 17.0;
const DIVE_SPEED: f32 = 1.7;
const FLY: f32 = 0.6;
/// Where it hangs, from the middle of the trunk; how far from the wall it clings.
const HANGS_OFF: f32 = 45.0;
const CLINGS_OFF: f32 = 34.0;
const MOTH: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 0, bounces: 0 };

fn reach(from: u64, tick: u64) -> f32 {
    (tick - from) as f32 * RING_SPEED
}

/// `runs[0]`: where it is, and goes; `runs[1]`, `runs[2]`: where its two cries were from. `each[0]`, `each[1]`:
/// the rings under way, `from` the tick it cried. `notes[0]`: how many rings a tree stopped; `aimed`: that tree.
fn listens_to_itself(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let ears = arena.stands(LEFT_EAR) || arena.stands(RIGHT_EAR);
    let k = match (ears, arena.stands(NOSE)) {
        (true, _) => 0,
        (_, true) => 1,
        _ => 2,
    };
    let step = BAT.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let me = arena.player_soon_at(0);
    let middle = arena.middle_of_the_lair();
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, 0);
        play.swings = arena.front_of(0);
        arena.take_the_pose(0, IN_FLIGHT);
        arena.puts_a_body(0, play.runs[0].at, play.swings, true);
    }
    let bare = is(5) || is(7);
    // Both its ears at once.
    play.lays_bare(4, bare, tick);
    if step.is_none() {
        return;
    }
    let c = play.runs[0].at;
    let to_me = (me.1 - c.1).atan2(me.0 - c.0);
    if is(5) || is(7) {
        arena.take_the_pose(0, if is(7) { HANGING + k } else { ON_THE_WALL + k });
        if tick + 1 >= play.until {
            arena.take_the_pose(0, IN_FLIGHT + k);
            arena.puts_a_body(0, c, play.swings, true);
            // Up there it would not change its ways by itself.
            play.stage = arena.stage_of(&BAT);
        }
        return;
    }

    if is(1) {
        let cries = if k == 1 { 2 } else { 1 };
        if since == 0 {
            play.notes[0] = 0;
            play.each[0].from = 0;
            play.each[1].from = 0;
        }
        for n in 0..cries {
            if since == OPENS + n as u64 * BETWEEN {
                play.runs[1 + n].at = c;
                play.each[n] = super::Does { what: n as u8, from: tick, until: 0 };
            }
            let ring = play.each[n];
            if ring.from == 0 || tick < ring.from {
                continue;
            }
            let from = play.runs[1 + n].at;
            let far = (me.0 - from.0).hypot(me.1 - from.1);
            if reach(ring.from, tick) < far {
                continue;
            }
            // It got as far as the ship: or a tree did not let it.
            play.each[n].from = 0;
            match arena.trunk_between(from, me) {
                Some(tree) => {
                    play.notes[0] += 1;
                    play.aimed = tree;
                    if play.notes[0] == cries as i32 {
                        let far = (middle.0 - tree.0).hypot(middle.1 - tree.1).max(1.0);
                        let (ux, uy) = ((middle.0 - tree.0) / far, (middle.1 - tree.1) / far);
                        play.runs[0].to = (tree.0 + HANGS_OFF * ux, tree.1 + HANGS_OFF * uy);
                        play.goes_on_to(ASIDE + 2, tick, COMES.lasts);
                        return;
                    }
                }
                None => {
                    let to = arena.on_to_the_wall(c, me);
                    arena.call_strike(Zone::Lane { from: c, to, half: DIVE_HALF }, SHOWS);
                    play.runs[0].to = arena.within_the_walls(to, CLINGS_OFF);
                    play.each[0].from = 0;
                    play.each[1].from = 0;
                    play.goes_on_to(ASIDE, tick, DIVES.lasts);
                    return;
                }
            }
        }
    }
    if is(2) && since == 0 {
        let to = arena.on_to_the_wall(c, me);
        arena.blow_later(Zone::Lane { from: c, to, half: 46.0 }, 0.5, (SHOWS, 150));
    }
    if is(2) && (since == SHOWS || since == SHOWS + 40) {
        arena.fan_from_a_body(0, (if since == SHOWS { 4 } else { 3 }, 0.3), MOTH, 20);
    }
    if is(3) && since.is_multiple_of(90) && since < 270 {
        arena.strike_the_player(33.0, 50, 171);
    }

    if tick.is_multiple_of(3) {
        let (at, wants, pose) = if is(4) {
            let run = play.runs[0];
            let on = if since >= SHOWS { run.on_by(3.0 * DIVE_SPEED).0 } else { c };
            (on, (run.to.1 - c.1).atan2(run.to.0 - c.0), IN_FLIGHT)
        } else if is(6) {
            (play.runs[0].on_by(3.0 * 1.4).0, (play.runs[0].to.1 - c.1).atan2(play.runs[0].to.0 - c.0), IN_FLIGHT)
        } else {
            // Over the middle of the room, more or less, a little toward the ship; in the last stage it
            // goes on as it cries.
            let to = (middle.0 + 0.35 * (me.0 - middle.0), middle.1 + 0.35 * (me.1 - middle.1));
            // From two sides.
            let to = if is(1) && k == 1 && since >= OPENS {
                let (dx, dy) = (me.0 - middle.0, me.1 - middle.1);
                (middle.0 - 0.7 * dy.clamp(-90.0, 90.0), middle.1 + 0.7 * dx.clamp(-90.0, 90.0))
            } else {
                to
            };
            let still = is(1) && k == 0;
            play.runs[0].to = to;
            let on = if still { c } else { play.runs[0].on_by(3.0 * if is(1) { 0.9 } else { FLY }).0 };
            (
                on,
                to_me,
                if is(1) {
                    MOUTH_OPEN
                } else if is(2) {
                    WINGS_UP
                } else {
                    IN_FLIGHT
                },
            )
        };
        if (play.runs[0].to.0 - c.0).hypot(play.runs[0].to.1 - c.1) > 2.0 || !(is(4) || is(6)) {
            play.swings += turn(play.swings, wants).clamp(-0.14, 0.14);
        }
        play.runs[0].at = arena.within_the_walls(at, CLINGS_OFF - 2.0);
        arena.take_the_pose(0, pose + k);
        arena.puts_a_body(0, play.runs[0].at, play.swings, true);
    }
    if (is(4) || is(6)) && tick + 1 >= play.until {
        play.runs[0].at = play.runs[0].to;
        let at = play.runs[0].at;
        // Its behind to the trunk, or to the wall it came to.
        play.swings = if is(6) {
            (at.1 - play.aimed.1).atan2(at.0 - play.aimed.0)
        } else {
            let (wide, high) = arena.size_of_the_lair();
            let (x, y) = ((at.0 - middle.0) / wide, (at.1 - middle.1) / high);
            if x.abs() > y.abs() { if x > 0.0 { PI } else { 0.0 } } else { -y.signum() * PI / 2.0 }
        };
        arena.take_the_pose(0, if is(6) { HANGING + k } else { ON_THE_WALL + k });
        arena.puts_a_body(0, at, play.swings, false);
        play.runs[0].at = arena.point_of(0);
        let (next, lasts) = if is(6) { (ASIDE + 3, HANGS.lasts) } else { (ASIDE + 1, CLINGS.lasts) };
        play.goes_on_to(next, tick, lasts);
    }
}
