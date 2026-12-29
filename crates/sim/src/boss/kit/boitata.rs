// SPDX-License-Identifier: GPL-3.0-or-later
//! The Boitata, level 80: a snake that ate every lamp, so that they would not go out. It carries the dark
//! before it, and goes through whatever is only called. But a ring that breaks gives its lamp back, and it
//! burns where it fell: a tree in that light stands, and the snake runs into it.

use super::{ASIDE, Besides, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn, with_specks};
use crate::footprint::Side;
use crate::structure::Rect;

/// The lamps in its rings, from the one that breaks first; then the first it ever ate, in its throat.
const LAMPS: [&str; 6] = ["last lamp", "fifth lamp", "fourth lamp", "third lamp", "second lamp", "first ring's lamp"];
const RINGS: [&str; 6] = ["last ring", "fifth ring", "fourth ring", "third ring", "second ring", "first ring"];
const THROAT: &str = "throat";
const OPEN: &[&str] = &[LAMPS[0], LAMPS[1], LAMPS[2], LAMPS[3], LAMPS[4], LAMPS[5], THROAT];
const HEAD: usize = 0;
const TAIL: usize = 7;
/// The body each ring is, in the same order: the last one is the sixth from the head.
const BODIES: [usize; 6] = [6, 5, 4, 3, 2, 1];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 3.0,
        'g' => 3.0,
        _ => 1.8,
    }
}

macro_rules! shape {
    ($file:literal) => {
        include_str!(concat!("../../../../../art/monsters/boss-boitata/", $file, ".txt"))
    };
}

const POINTS: [(usize, usize); 8] =
    [(27, 24), (75, 24), (115, 24), (155, 24), (195, 24), (235, 24), (275, 24), (310, 24)];
const SIZE: (usize, usize) = (324, 50);

const fn within(body: usize) -> Rect {
    match body {
        0 => (0, 0, 55, 50),
        7 => (296, 0, 324, 50),
        n => (55 + 40 * (n - 1), 0, 95 + 40 * (n - 1), 50),
    }
}

fn ring(n: usize, at: Rect, body: usize) -> [Piece; 2] {
    let letter = ['b', 'b', 'g', 'g', 'r', 'r'][n];
    [
        Piece::new(LAMPS[n], letter, at, Role::Limb).of_body(body),
        Piece::new(RINGS[n], '#', at, Role::Armor).hanging_on(LAMPS[n]).of_body(body),
    ]
}

macro_rules! heads {
    ($($name:ident $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, "g"),
                pivots: vec![(27.0, 24.0)],
                ..Blueprint::new(
                    shape!($file),
                    vec![Piece::new(THROAT, 'g', ALL, Role::Core), Piece::new("head", '#', ALL, Role::Armor)],
                    strength,
                )
            },
            ..PLAIN
        };)*
    };
}
heads! {
    SHUT "shape";
    SPITS "shape-spits";
    STUNNED "shape-stunned";
    STUNNED_OPEN "shape-stunned-open";
}
const MOUTH_SHUT: usize = 1;
const SPARKS: usize = 2;
const DAZED: usize = 3;
const DAZED_OPEN: usize = 4;

macro_rules! rings {
    ($($name:ident $n:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                in_order: true,
                reads: |rows| with_specks(rows, ["b", "b", "g", "g", "r", "r"][$n]),
                pivots: vec![(19.0, 18.0)],
                ..Blueprint::new(shape!($file), ring($n, ALL, 0).into(), strength)
            },
            ..PLAIN
        };)*
    };
}
rings! {
    LAST_SHUT 0 "shape-ring-blue";
    FIFTH_SHUT 1 "shape-ring-blue";
    FOURTH_SHUT 2 "shape-ring-green";
    THIRD_SHUT 3 "shape-ring-green";
    SECOND_SHUT 4 "shape-ring-red";
    FIRST_SHUT 5 "shape-ring-red";
}

pub(crate) static BOITATA: Recipe = Recipe {
    name: "THE BOITATA",
    epithet: "it ate every light there was",
    blueprint: || {
        let mut pieces = Vec::new();
        for (n, &body) in BODIES.iter().enumerate() {
            pieces.extend(ring(n, within(body), body));
        }
        pieces.push(Piece::new(THROAT, 'g', within(HEAD), Role::Core));
        pieces.push(Piece::new("head", '#', within(HEAD), Role::Armor));
        pieces.push(Piece::new("tail", '#', within(TAIL), Role::Armor).of_body(TAIL));
        Blueprint {
            in_order: true,
            reads: |rows| {
                let mut all = Canvas::new(SIZE);
                all.lay(&rows_of(&rows.join("\n")), (27, 24), POINTS[HEAD]);
                let rings = [
                    shape!("shape-ring-red-bare"),
                    shape!("shape-ring-red-bare"),
                    shape!("shape-ring-green-bare"),
                    shape!("shape-ring-green-bare"),
                    shape!("shape-ring-blue-bare"),
                    shape!("shape-ring-blue-bare"),
                ];
                rings.iter().enumerate().for_each(|(n, r)| all.lay(&rows_of(r), (19, 18), POINTS[n + 1]));
                all.lay(&rows_of(shape!("shape-tail")), (12, 15), POINTS[TAIL]);
                all.rows()
            },
            pivots: POINTS.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(shape!("shape-open"), pieces, strength)
        }
    },
    medal: Some(shape!("shape-stunned")),
    poses: &[
        (HEAD, &SHUT),
        (HEAD, &SPITS),
        (HEAD, &STUNNED),
        (HEAD, &STUNNED_OPEN),
        (6, &LAST_SHUT),
        (5, &FIFTH_SHUT),
        (4, &FOURTH_SHUT),
        (3, &THIRD_SHUT),
        (2, &SECOND_SHUT),
        (1, &FIRST_SHUT),
    ],
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[ROVES, DASHES, ROVES, SPITS_SPARKS, ROVES, DASHES, ROVES, COILS] },
        Stage { standing: 2, pace: 1.0, steps: &[ROVES, DASHES, ROVES, COILS, ROVES, DASHES, ROVES, SPITS_SPARKS] },
        Stage { standing: 0, pace: 1.0, steps: &[ROVES, WANTS_A_LAMP, ROVES, SPITS_SPARKS, ROVES, WANTS_A_LAMP] },
    ],
    aside: &[STRUCK_A_TREE, RESTS],
    keeps_aside: true,
    goes_on: true,
    flees: true,
    drawn: Some(Side::Bottom),
    // Off its trees.
    back: 118.0,
    in_turn: OPEN,
    room: RoomOf {
        larger: true,
        storm: &[
            strip(Laid::Trunk, (-19, -13), (-15, -9)),
            strip(Laid::Trunk, (15, -13), (19, -9)),
            strip(Laid::Trunk, (-19, 9), (-15, 13)),
            strip(Laid::Trunk, (15, 9), (19, 13)),
            strip(Laid::Trunk, (-2, -2), (2, 2)),
            // The first it could not hold any more.
            strip(Laid::Hook, (5, 0), (6, 1)),
        ],
        ..NO_SHELTER
    },
    rule: Some(carries_the_dark),
    besides: Some(|play, _| Besides::Dark { at: play.runs[0].at, far: SWALLOWS }),
    ..PLAIN
};

const ROVES: Step = Step { lasts: 210, moves: Move::Rule(0), does: &[], open: OPEN, warns: false, yields: false };
const DASHES: Step = Step { lasts: 420, moves: Move::Rule(1), warns: true, ..ROVES };
const SPITS_SPARKS: Step = Step { lasts: 230, moves: Move::Rule(2), warns: true, ..ROVES };
const COILS: Step = Step { lasts: 330, moves: Move::Rule(3), warns: true, ..ROVES };
/// The head alone wants its lamps back: at the nearest, whatever is between.
const WANTS_A_LAMP: Step = Step { lasts: 420, moves: Move::Rule(4), warns: true, ..ROVES };
const STRUCK_A_TREE: Step = Step { lasts: 810, moves: Move::Rule(5), ..ROVES };
const RESTS: Step = Step { lasts: 320, moves: Move::Rule(6), ..ROVES };

const SHOWS: u64 = 171;
/// How far from its head nothing is there that was only called.
const SWALLOWS: f32 = 48.0;
const DASH_HALF: f32 = 23.0;
const DASH: f32 = 1.45;
/// Half as wide as its head, more or less.
const CHEEK: f32 = 17.0;
/// How fast it goes about, by stage.
const PACES: [f32; 3] = [0.7, 0.85, 0.8];
/// From one link to the next, and from the last to the tail.
const LINK: f32 = 27.0;
const TO_THE_TAIL: f32 = 24.0;
/// How long a lamp it swallowed is gone.
const COUGHS: u64 = 720;
const SPARK: Shot = Shot { color: 1, speed: 0.9, radius: 3.5, waits: 54, bounces: 0 };

/// `runs[0]`: where its head is, and goes; `swings`: the way that is turned. `notes[0]`: how many rings are
/// left; `each[0].until`: when it coughs up the lamp it swallowed.
fn carries_the_dark(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let step = BOITATA.step(*play).filter(|_| play.from <= tick);
    let is = |n: u8| step.is_some_and(|s| s.moves == Move::Rule(n));
    let since = tick.saturating_sub(play.from);
    let left = LAMPS.iter().filter(|name| arena.stands(name)).count();
    let me = arena.player_soon_at(0);
    if play.runs[0].at == (0.0, 0.0) {
        arena.takes_its_mark(play, HEAD);
        play.runs[0].to = play.runs[0].at;
        play.swings = arena.front_of(HEAD);
        play.notes[0] = left as i32;
        arena.take_the_pose(HEAD, MOUTH_SHUT);
        BODIES.iter().for_each(|&b| arena.take_the_pose(b, 1));
    }
    // A ring broke: its lamp burns behind the last link that is left, for good. Two may go at once.
    while (left as i32) < play.notes[0] {
        play.notes[0] -= 1;
        let near = (1..=6).rev().find(|&b| arena.has_a_body(b)).unwrap_or(HEAD);
        let (at, front) = (arena.point_of(near), arena.front_of(near));
        let back = LINK * (1 + play.notes[0] - left as i32) as f32;
        let at = (at.0 - back * front.cos(), at.1 - back * front.sin());
        arena.drop_a_lamp(arena.within_the_walls(at, 16.0));
    }
    let bare = is(5) || is(6);
    for (n, name) in OPEN.iter().enumerate() {
        let next = LAMPS.iter().position(|l| arena.stands(l)).unwrap_or(6);
        let opens = bare && (is(5) || n == next) && (n < 6 || left == 0) && (n == 6 || arena.stands(name));
        (play.acts[n], play.bare[n]) = if opens { (tick, tick + 2) } else { (0, 0) };
        if n < 6 && arena.stands(name) {
            arena.take_the_pose(BODIES[n], usize::from(!opens));
        }
    }
    if step.is_none() {
        return;
    }
    arena.swallow_the_dark(play.runs[0].at, SWALLOWS);
    if play.each[0].until > 0 && tick >= play.each[0].until {
        play.each[0].until = 0;
        arena.cough_the_lamps_up();
    }

    let c = play.runs[0].at;
    let stage = match left {
        5.. => 0,
        1..=4 => 1,
        _ => 2,
    };
    if is(5) || is(6) {
        let mouth = if left > 0 {
            if is(5) { DAZED } else { MOUTH_SHUT }
        } else if is(5) {
            DAZED_OPEN
        } else {
            0
        };
        arena.take_the_pose(HEAD, mouth);
        if left > 0 && is(6) && tick.is_multiple_of(3) {
            // Slowly on: the ring that is bare goes by.
            let on = (c.0 + 0.4 * play.swings.cos(), c.1 + 0.4 * play.swings.sin());
            play.runs[0].at = arena.within_the_walls(on, 30.0);
            follow(arena, play);
        }
        return;
    }
    let mut speed = PACES[stage];
    match () {
        _ if is(1) || is(4) => {
            if since == 0 {
                let to = arena.nearest_lamp(c).filter(|_| is(4)).unwrap_or(arena.player_soon_at(30));
                play.aimed = to;
                let end = arena.on_to_the_wall(c, to);
                play.runs[0].to = arena.within_the_walls(if is(4) { to } else { end }, 30.0);
                arena.call_strike(Zone::Lane { from: c, to: play.runs[0].to, half: DASH_HALF }, SHOWS);
            }
            if since < SHOWS {
                // A tree that a lamp lights stops it: who is behind is safe, and sees that she is.
                let to = if is(4) { play.aimed } else { arena.on_to_the_wall(c, play.aimed) };
                let to = arena.stopped_by_a_lit_trunk(c, to, CHEEK).unwrap_or(to);
                arena.aim_the_last_strike(Zone::Lane { from: c, to, half: DASH_HALF });
            }
            speed = if since < SHOWS { 0.0 } else { DASH };
            let (dx, dy) = (play.runs[0].to.0 - c.0, play.runs[0].to.1 - c.1);
            let far = dx.hypot(dy);
            if since >= SHOWS && far > 1.0 {
                // In that light, it cannot swallow it twice: its nose, or a cheek.
                let (ux, uy) = (dx / far, dy / far);
                let meets = |by: f32| {
                    let from = (c.0 - by * uy, c.1 + by * ux);
                    arena.trunk_between(from, (from.0 + 34.0 * ux, from.1 + 34.0 * uy)).is_some()
                };
                if meets(0.0) || meets(CHEEK) || meets(-CHEEK) {
                    play.begins(ASIDE, tick, STRUCK_A_TREE.lasts);
                    return;
                }
            }
            if since > SHOWS && far < 4.0 {
                if is(4) && arena.swallow_a_lamp(c, 24.0) {
                    play.each[0].until = tick + COUGHS;
                }
                play.goes_on_to(ASIDE + 1, tick, RESTS.lasts);
                return;
            }
        }
        _ => {
            // Round the ship, at a distance, against her way.
            let (dx, dy) = (c.0 - me.0, c.1 - me.1);
            let far = dx.hypot(dy).max(1.0);
            let round = 0.7 * play.way as f32;
            let (sin, cos) = (dy.atan2(dx) + round).sin_cos();
            let near = (me.0 + 118.0 * cos, me.1 + 118.0 * sin);
            let held = arena.within_the_walls(near, 34.0);
            if (held.0 - c.0).hypot(held.1 - c.1) < 20.0 || far < 60.0 && tick.is_multiple_of(180) {
                play.way = -play.way;
            }
            play.runs[0].to = held;
        }
    }
    if is(2) && since == 162 {
        arena.fan_from_a_body(HEAD, (7, 0.2), SPARK, 30);
    }
    if is(3) && since == 0 {
        // It closes its circle round her: safe in the middle, or far.
        let at = arena.player_soon_at(30);
        arena.call_strike(Zone::Ring { at, inner: 40.0, outer: 104.0 }, 198);
    }
    if tick.is_multiple_of(3) {
        let run = play.runs[0];
        play.runs[0].at = run.on_by(3.0 * speed).0;
        let wants = (run.to.1 - run.at.1).atan2(run.to.0 - run.at.0);
        if (run.to.0 - run.at.0).hypot(run.to.1 - run.at.1) > 3.0 {
            let most = if speed > 1.0 { 0.4 } else { 0.1 };
            play.swings += turn(play.swings, wants).clamp(-most, most);
        }
        arena.take_the_pose(HEAD, if is(2) { SPARKS } else { MOUTH_SHUT });
        follow(arena, play);
    }
}

/// Each link behind the one before it, as a chain that is pulled.
fn follow(arena: &mut Arena, play: &Play) {
    let mut places = vec![(HEAD, play.runs[0].at, play.swings)];
    let mut before = play.runs[0].at;
    for body in 1..=TAIL {
        if !arena.has_a_body(body) {
            continue;
        }
        let at = arena.point_of(body);
        let (dx, dy) = (before.0 - at.0, before.1 - at.1);
        let far = dx.hypot(dy).max(0.1);
        let long = if body == TAIL { TO_THE_TAIL } else { LINK };
        let to = (before.0 - long * dx / far, before.1 - long * dy / far);
        places.push((body, to, dy.atan2(dx)));
        before = to;
    }
    arena.put_all(&places);
}
