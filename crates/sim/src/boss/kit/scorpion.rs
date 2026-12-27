// SPDX-License-Identifier: GPL-3.0-or-later
//! The Scorpion, level 42: its sting strikes the ground and throws up a heap of sand round itself.
//! Red melts that heap: the sting is caught in glass, and all of it pulls, bare. Blue would free it.

use super::{ASIDE, Besides, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, Stage, Step, Timed};
use crate::arena::{Arena, Events, STRUCK, UP};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of, turn};
use crate::footprint::Side;

const JOINTS: &[&str] = &["first joint", "second joint"];
const STING: &str = "sting";
const BELLY: &str = "belly";
const ALL_OF_IT: &[&str] = &[JOINTS[0], JOINTS[1], STING, BELLY];
const TAIL: &[&str] = &[JOINTS[0], JOINTS[1], STING];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 9.0,
        'g' => 9.0,
        _ => 12.0,
    }
}

fn body() -> Vec<Piece> {
    vec![Piece::new(BELLY, 'r', ALL, Role::Core), Piece::new("shell", '#', ALL, Role::Armor)]
}

/// Where the pieces of its tail are under its body, on the drawing of all of it, and their points.
const LOWER: usize = 68;
const POINTS: [(usize, usize); 3] = [(12, LOWER + 10), (40, LOWER + 10), (68, LOWER + 9)];

pub(crate) static SCORPION: Recipe = Recipe {
    name: "THE SCORPION",
    epithet: "its sting goes deep into the sand",
    blueprint: || {
        let (left, right) = ((0, LOWER, 26, 98), (27, LOWER, 54, 98));
        let mut pieces = vec![
            Piece::new(JOINTS[0], 'g', left, Role::Limb).of_body(1),
            Piece::new(JOINTS[1], 'g', right, Role::Limb).of_body(2),
            Piece::new(STING, 'b', (55, LOWER, 86, 98), Role::Limb).of_body(3),
            Piece::new("first knuckle", '#', left, Role::Armor).of_body(1),
            Piece::new("second knuckle", '#', right, Role::Armor).of_body(2),
            Piece::new("barb", '#', (55, LOWER, 86, 98), Role::Armor).of_body(3),
        ];
        pieces.extend(body());
        let shape = include_str!("../../../../../art/monsters/boss-scorpion/shape.txt");
        let points = POINTS.map(|(x, y)| (x as f32, y as f32));
        let pivots = std::iter::once((43.0, 32.0)).chain(points).collect();
        Blueprint { reads: all_of_them, pivots, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-scorpion/shape.txt")),
    poses: &[(0, &CLAWS_OPEN), (0, &PULLED_UP)],
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[WALKS, AIMS, STUCK] },
        Stage { standing: 2, pace: 1.0, steps: &[WALKS, AIMS, PULLS_OUT, AIMS, STUCK] },
        Stage { standing: 0, pace: 1.0, steps: &[EYES, RUNS, REARS, AIMS, STUCK] },
    ],
    aside: &[CAUGHT, CLAWS, CAUGHT_BARE],
    keeps_aside: true,
    drawn: Some(Side::Bottom),

    room: NO_SHELTER,
    besides: Some(its_heap),
    rule: Some(stings),
    ..PLAIN
};

macro_rules! drawn {
    ($name:ident, $file:literal, $point:expr) => {
        static $name: Recipe = Recipe {
            blueprint: || Blueprint {
                reads: with_a_hint_of_its_belly,
                pivots: vec![$point],
                ..Blueprint::new(
                    include_str!(concat!("../../../../../art/monsters/boss-scorpion/", $file, ".txt")),
                    body(),
                    strength,
                )
            },
            ..PLAIN
        };
    };
}
drawn!(CLAWS_OPEN, "shape-claws", (46.0, 32.0));
drawn!(PULLED_UP, "shape-held", (42.0, 32.0));

/// Its belly is only seen as it pulls itself up: else a cell or two of it.
fn with_a_hint_of_its_belly(shape: &[&str]) -> Vec<String> {
    let (wide, high) = (shape[0].len(), shape.len());
    let mut all = Canvas::new((wide, high));
    all.lay(shape, (0, 0), (0, 0));
    if !shape.iter().any(|row| row.contains('r')) {
        all.fill((wide / 2 - 2, 30), (4, 4), b'#');
        all.fill((wide / 2 - 1, 31), (2, 2), b'r');
    }
    all.rows()
}

fn all_of_them(shape: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((86, 98));
    let body = with_a_hint_of_its_belly(shape);
    all.lay(&body.iter().map(String::as_str).collect::<Vec<_>>(), (0, 0), (0, 0));
    let joint = rows_of(include_str!("../../../../../art/monsters/boss-scorpion/shape-joint.txt"));
    for at in [POINTS[0], POINTS[1]] {
        all.lay(&joint, (10, 10), at);
        // What is left once it broke.
        all.fill((at.0 - 3, at.1 - 3), (6, 6), b'#');
    }
    let sting = rows_of(include_str!("../../../../../art/monsters/boss-scorpion/shape-sting.txt"));
    all.lay(&sting, (9, 9), POINTS[2]);
    all.rows()
}

/// Round them, sideways, its front to them.
const WALKS: Step = Step { lasts: 300, moves: Move::Rule(0), does: &[], open: TAIL, warns: false, yields: false };
/// Its tail up: where it will strike shows.
const FALLS: u64 = 171;
const AIMS: Step = Step { lasts: FALLS + 1, moves: Move::Rule(1), warns: true, ..WALKS };
/// Its sting deep in the heap it threw up.
const STUCK: Step = Step { lasts: 560, moves: Move::Rule(2), ..WALKS };
/// This time it comes out at once.
const PULLS_OUT: Step = Step { lasts: 60, moves: Move::Rule(4), ..WALKS };
const CAUGHT: Step = Step { lasts: 900, moves: Move::Rule(3), ..WALKS };
/// Its joints gone, its belly is what one sees.
const CAUGHT_BARE: Step = Step { open: ALL_OF_IT, ..CAUGHT };
const HALF: f32 = 36.0;
const EYES: Step = Step { lasts: 175, moves: Move::Eye { ahead: 30, half: HALF }, warns: true, ..WALKS };
const RUNS: Step = Step { lasts: 500, moves: Move::Dash { speed: 1.2, half: HALF }, ..WALKS };
/// Its nose at the wall, it pulls itself up.
const REARS: Step = Step {
    lasts: 450,
    moves: Move::Rule(5),
    open: ALL_OF_IT,
    does: &[
        Timed { at: 200, every: 0, does: Do::Aim { ahead: 0, apart: 0.0 } },
        Timed { at: 201, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 20.0 }, after: 165 } },
    ],
    ..WALKS
};
const CLAWS: Step = Step { lasts: 260, moves: Move::Rule(6), warns: true, ..WALKS };

const WALKING: f32 = 0.6;
const KEEPS_OFF: f32 = 88.0;
/// How wide the ground is struck by its sting; how near one has to be for its claws, how far they
/// reach before it, and how wide.
const STRIKES: f32 = 18.0;
const TOO_NEAR: f32 = 58.0;
const PINCH: (f32, f32) = (34.0, 27.0);
/// The heat that sets its heap to glass, and the cold that breaks it.
const MELTS: f32 = 1.0;
const BREAKS: f32 = 0.8;
/// How much it turns round its sting in a tick, at most.
const PULLS: f32 = 0.012;

fn its_heap(play: &Play, _: u64) -> Besides {
    let there = play.notes[2] > 0;
    Besides::Heap(there.then(|| ((play.notes[0] as f32 / 1000.0 / MELTS).min(1.0), play.notes[1] > 0)))
}

/// `notes`: what the heap round its sting took, in thousandths; whether it is glass, 1, or not;
/// whether there is one, 1.
fn stings(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    play.body = 0;
    let Some(step) = SCORPION.step(*play) else { return };
    let since = tick - play.from;
    play.warns = 0;
    let at = arena.point_of(0);
    let me = arena.player_soon_at(0);
    let toward = (me.1 - at.1).atan2(me.0 - at.0);
    let far = (me.0 - at.0).hypot(me.1 - at.1);
    let is_held = matches!(step.moves, Move::Rule(2 | 3));
    if !is_held {
        play.notes = [0; 4];
    }
    // Its claws, for who comes under them.
    if matches!(step.moves, Move::Rule(0)) && since > 40 && far < TOO_NEAR {
        play.goes_on_to(ASIDE + 1, tick, CLAWS.lasts);
        arena.take_the_pose(0, 1);
        let there = (at.0 + PINCH.0 * toward.cos(), at.1 + PINCH.0 * toward.sin());
        arena.strike_there(there, PINCH.1, 162);
        play.swings = toward;
        return;
    }
    match step.moves {
        Move::Rule(0) => {
            if since == 0 {
                arena.take_the_pose(0, 0);
                play.way = -play.way;
            }
            if tick.is_multiple_of(3) {
                let way = play.way as f32;
                let (ux, uy) = (toward.cos(), toward.sin());
                let back = ((far - KEEPS_OFF) * 0.04).clamp(-1.0, 1.0);
                let by = 3.0 * WALKING;
                let to = (at.0 + by * (back * ux - way * uy), at.1 + by * (back * uy + way * ux));
                let to = arena.spot_for(0, to);
                if (to.0 - at.0).hypot(to.1 - at.1) < 0.4 {
                    // A wall: the other way round.
                    play.way = -play.way;
                }
                arena.walk_with_a_tail(to, toward, UP);
            }
        }
        Move::Rule(1) => {
            if since == 0 {
                arena.take_the_pose(0, 0);
                // Where they will be as it falls, or not so far: one never knows.
                let target = if arena.somewhere().is_multiple_of(3) {
                    arena.player_soon_at(70)
                } else {
                    arena.within_the_walls(arena.player_round(at, FALLS), STRIKES)
                };
                let angle = (target.1 - at.1).atan2(target.0 - at.0);
                play.swings = angle;
                play.prey = target;
                arena.strike_there(target, STRIKES, FALLS);
            }
            // It gets there as its tail comes down.
            if tick.is_multiple_of(2) || since + 2 >= FALLS {
                let share = (since as f32 / FALLS as f32).min(1.0);
                let to = arena.spot_for(0, arena.stands_to_sting(play.prey, play.swings));
                let left = (FALLS - since.min(FALLS)) as f32 / 2.0 + 1.0;
                let next = (at.0 + (to.0 - at.0) / left, at.1 + (to.1 - at.1) / left);
                let down = ((share - 0.86) / 0.14).clamp(0.0, 1.0);
                arena.walk_with_a_tail(next, play.swings, UP.between(STRUCK, down));
            }
        }
        Move::Rule(2) => {
            if since == 0 {
                play.notes = [0, 0, 1, 0];
            }
            let took = play.notes[0] as f32 / 1000.0 * 0.996 + arena.cold_and_heat_round(3).1;
            play.notes[0] = (1000.0 * took) as i32;
            if took >= MELTS {
                events.melted_sand += 1;
                play.notes = [0, 1, 1, 0];
                let bare = JOINTS.iter().all(|j| !arena.stands(j));
                play.goes_on_to(if bare { ASIDE + 2 } else { ASIDE }, tick, CAUGHT.lasts);
                play.prey = arena.point_of(3);
                arena.take_the_pose(0, 2);
                // It turns its back to its sting, that was before it: on that side, or as near as holds.
                let back = arena.front_of(0) + std::f32::consts::PI;
                let sides = (0..24).map(|k| back + if k % 2 == 0 { 0.13 } else { -0.13 } * k as f32);
                let held = sides.into_iter().find(|&a| arena.pull_at_the_sting(play.prey, a));
                play.swings = held.unwrap_or(back);
            }
        }
        Move::Rule(3) => {
            // Round its sting, its front to them as far as it holds.
            let wanted = (me.1 - play.prey.1).atan2(me.0 - play.prey.0);
            let off = turn(play.swings, wanted).clamp(-PULLS * 3.0, PULLS * 3.0);
            if tick.is_multiple_of(3) && arena.pull_at_the_sting(play.prey, play.swings + off) {
                play.swings += off;
            }
            let took = play.notes[0] as f32 / 1000.0 * 0.996 + arena.cold_and_heat_round(3).0;
            play.notes[0] = (1000.0 * took) as i32;
            let freed = took >= BREAKS;
            if freed || tick + 1 >= play.until {
                events.shattered += 1;
                play.until = tick + 1;
                arena.take_the_pose(0, 0);
            }
        }
        Move::Rule(4) => {
            let share = since as f32 / PULLS_OUT.lasts as f32;
            if tick.is_multiple_of(3) {
                arena.bring_the_tail(STRUCK.between(UP, share));
            }
        }
        Move::Rule(5) => {
            if since == 0 {
                arena.take_the_pose(0, 2);
            }
            if tick.is_multiple_of(3) {
                arena.walk_with_a_tail(at, arena.front_of(0), UP);
            }
            if tick + 1 >= play.until {
                arena.take_the_pose(0, 0);
            }
        }
        Move::Rule(6) => {
            if tick.is_multiple_of(3) {
                arena.walk_with_a_tail(at, play.swings, UP);
            }
            if tick + 1 >= play.until {
                arena.take_the_pose(0, 0);
            }
        }
        _ => {
            if since == 0 && matches!(step.moves, Move::Eye { .. }) {
                arena.take_the_pose(0, 0);
            }
            if tick.is_multiple_of(3) {
                arena.bring_the_tail(UP);
            }
        }
    }
}
