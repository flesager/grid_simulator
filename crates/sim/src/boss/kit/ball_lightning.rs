// SPDX-License-Identifier: GPL-3.0-or-later
//! The Ball Lightning, level 54: three balls that float to whoever is there, in a shell of sparks. By
//! wet ground one is caught, and rolls along it to its end: where that is an earth, it is drained.

use super::{Besides, Does, Laid, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Stage, Step, strip};
use crate::arena::{Arena, Events, Zone};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const CORES: &[&str] = &["blue core", "green core", "red core"];
const LETTERS: [char; 3] = ['b', 'g', 'r'];
const SHELLS: [&str; 3] = ["blue shell", "green shell", "red shell"];

fn strength(letter: char) -> f32 {
    match letter {
        'b' => 104.0,
        'g' => 178.0,
        _ => 52.0,
    }
}

fn pieces(ball: usize, within: crate::structure::Rect, body: usize) -> [Piece; 2] {
    [
        Piece::new(CORES[ball], LETTERS[ball], within, Role::Core).of_body(body),
        Piece::new(SHELLS[ball], '#', within, Role::Armor).hanging_on(CORES[ball]).of_body(body),
    ]
}

macro_rules! poses {
    ($($name:ident $ball:literal $file:literal;)*) => {
        $(static $name: Recipe = Recipe { blueprint: || Blueprint {
            in_order: true,
            pivots: vec![(24.0, 23.0)],
            ..Blueprint::new(
                include_str!(concat!("../../../../../art/monsters/boss-ball-lightning/", $file, ".txt")),
                pieces($ball, ALL, 0).into(), strength)
        }, ..PLAIN };)*
    };
}
poses! {
    BLUE_SHUT 0 "shape";
    BLUE_SWOLLEN 0 "shape-swollen";
    BLUE_FLAT 0 "shape-flat";
    GREEN_SHUT 1 "shape-green";
    GREEN_SWOLLEN 1 "shape-green-swollen";
    GREEN_FLAT 1 "shape-green-flat";
    RED_SHUT 2 "shape-red";
    RED_SWOLLEN 2 "shape-red-swollen";
    RED_FLAT 2 "shape-red-flat";
}
/// The place of each among the drawings of a ball.
const BARE: usize = 0;
const SHUT: usize = 1;
const SWOLLEN: usize = 2;
const FLAT: usize = 3;

/// How large the drawing of the three is, and where the point of each is on it.
const SIZE: (usize, usize) = (150, 100);
const AT: [(usize, usize); 3] = [(25, 72), (75, 26), (125, 72)];

pub(crate) static BALL_LIGHTNING: Recipe = Recipe {
    name: "THE BALL LIGHTNING",
    epithet: "nobody knows yet what it is",
    blueprint: || {
        let boxes = [(0, 47, 50, 100), (50, 0, 100, 50), (100, 47, 150, 100)];
        let pieces = (0..3).flat_map(|k| pieces(k, boxes[k], k)).collect();
        Blueprint {
            in_order: true,
            reads: |blue| {
                let mut all = Canvas::new(SIZE);
                all.lay(blue, (24, 23), AT[0]);
                let of = |shape: &'static str| rows_of(shape);
                let green = include_str!("../../../../../art/monsters/boss-ball-lightning/shape-green-bare.txt");
                all.lay(&of(green), (24, 23), AT[1]);
                let red = include_str!("../../../../../art/monsters/boss-ball-lightning/shape-red-bare.txt");
                all.lay(&of(red), (24, 23), AT[2]);
                all.rows()
            },
            pivots: AT.map(|(x, y)| (x as f32, y as f32)).to_vec(),
            ..Blueprint::new(
                include_str!("../../../../../art/monsters/boss-ball-lightning/shape-bare.txt"),
                pieces,
                strength,
            )
        }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-ball-lightning/shape-red.txt")),
    poses: &[
        (0, &BLUE_SHUT),
        (0, &BLUE_SWOLLEN),
        (0, &BLUE_FLAT),
        (1, &GREEN_SHUT),
        (1, &GREEN_SWOLLEN),
        (1, &GREEN_FLAT),
        (2, &RED_SHUT),
        (2, &RED_SWOLLEN),
        (2, &RED_FLAT),
    ],
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[FLOATS, CRACKLES, FLOATS, CRACKLES, FLOATS, ARCS] },
        Stage { standing: 2, pace: 1.0, steps: &[FLOATS, CRACKLES, FLOATS, ARCS] },
        Stage { standing: 0, pace: 1.0, steps: &[FLOATS, CRACKLES] },
    ],
    drawn: Some(Side::Bottom),
    in_turn: CORES,
    room: RoomOf {
        storm: &[
            strip(Laid::Dry, (-15, -1), (-5, 1)),
            strip(Laid::Earth, (-17, -1), (-15, 1)),
            strip(Laid::Dry, (5, -1), (15, 1)),
            strip(Laid::Earth, (15, -1), (17, 1)),
            strip(Laid::Dry, (-1, 4), (1, 13)),
            strip(Laid::Earth, (-1, 13), (1, 15)),
        ],
        ..NO_SHELTER
    },
    besides: Some(|play, tick| {
        let is_due = play.step != usize::MAX && BALL_LIGHTNING.step(*play).is_some_and(|s| s.moves == Move::Rule(2));
        let near = tick.saturating_sub(play.from) as f32 / ARC_WARNS as f32;
        let two = (play.notes[0] as usize, play.notes[1] as usize);
        Besides::Arc((is_due && near <= 1.2 && two.0 != two.1).then_some((two.0, two.1, near)))
    }),
    rule: Some(floats),
    ..PLAIN
};

const FLOATS: Step = Step { lasts: 330, moves: Move::Rule(0), does: &[], open: CORES, warns: false, yields: false };
/// One of them swells, then strikes all round.
const CRACKLES: Step = Step { lasts: SWELLS + 20, moves: Move::Rule(1), ..FLOATS };
/// Between two of them, a line, then an arc.
const ARCS: Step = Step { lasts: ARC_WARNS + 40, moves: Move::Rule(2), ..FLOATS };
const SWELLS: u64 = 165;
const ARC_WARNS: u64 = 180;

/// Where each road starts and ends, from the middle of the room, in cells.
const ROADS: [((f32, f32), (f32, f32)); 3] =
    [((-30.0, 0.0), (-96.0, 0.0)), ((30.0, 0.0), (96.0, 0.0)), ((0.0, 24.0), (0.0, 84.0))];
/// How near wet ground one is caught, in cells; how fast it floats, faster once another was drained,
/// and how fast it rolls.
const CATCHES: f32 = 42.0;
const FLOAT: [f32; 2] = [0.32, 0.4];
const ROLL: f32 = 1.2;
/// How far from it one has to be for it to throw a spark as well, in cells.
const SPARKS: f32 = 60.0;
/// How long its shell is off after it struck, and how long it lies flat; what that takes off it.
const OFF: u64 = 200;
const LIES: u64 = 760;
const DRAINED: f32 = 0.7;
/// For how long none catches it again, once it came to the end of a road that is no earth.
const FREE: u64 = 300;

/// What each does (`Play::each`).
const FLOATING: u8 = 0;
const SWELLING: u8 = 1;
const ROLLING: u8 = 2;
const FLATTENED: u8 = 3;

/// `notes`: the two an arc is between; the road each rolls on, two bits each; whether one was drained.
fn floats(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let Some(step) = BALL_LIGHTNING.step(*play).filter(|_| play.from <= tick) else { return };
    let since = tick - play.from;
    let balls: Vec<usize> = (0..3).filter(|&b| arena.stands(CORES[b])).collect();
    let c = arena.middle_of_the_lair();
    let me = arena.player_soon_at(0);
    let far = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
    let free: Vec<usize> = balls.iter().copied().filter(|&b| play.each[b].what == FLOATING).collect();
    match step.moves {
        Move::Rule(1) if since == 0 => {
            let near = |b: &&usize| far(arena.point_of(**b), me);
            if let Some(&b) = free.iter().min_by(|a, b| near(a).total_cmp(&near(b))) {
                play.each[b] = Does { what: SWELLING, from: tick, until: tick + SWELLS };
                arena.strike_round_a_body(b, 40.0, SWELLS);
                // From afar, it throws a spark where one goes round to.
                if far(arena.point_of(b), me) > SPARKS {
                    arena.strike_there(arena.player_round(arena.boss_at(), SWELLS), 24.0, SWELLS);
                }
            }
        }
        Move::Rule(2) if since == 0 => match free[..] {
            [a, .., b] => {
                (play.notes[0], play.notes[1]) = (a as i32, b as i32);
                for b in [a, b] {
                    play.each[b] = Does { what: SWELLING, from: tick, until: tick + ARC_WARNS };
                }
                let (from, to) = (arena.point_of(a), arena.point_of(b));
                arena.call_strike(Zone::Lane { from, to, half: 15.0 }, ARC_WARNS);
            }
            _ => (play.notes[0], play.notes[1]) = (0, 0),
        },
        _ => {}
    }
    for b in balls {
        let does = play.each[b];
        let at = arena.point_of(b);
        if far(play.runs[b].at, at) > 2.0 {
            arena.takes_its_mark(play, b);
        }
        let bare = (play.acts[b]..play.bare[b]).contains(&tick);
        arena.take_the_pose(
            b,
            match does.what {
                SWELLING => SWOLLEN,
                FLATTENED => FLAT,
                _ if bare => BARE,
                _ => SHUT,
            },
        );
        match does.what {
            SWELLING if tick >= does.until => {
                (play.acts[b], play.bare[b]) = (tick, tick + OFF);
                play.each[b] = Does { what: FLOATING, from: tick, until: tick };
            }
            SWELLING => {}
            FLATTENED if tick >= does.until => {
                play.each[b] = Does { what: FLOATING, from: tick, until: tick + FREE };
            }
            FLATTENED => {}
            ROLLING => {
                let road = play.notes[2] as usize >> (2 * b) & 3;
                let (from, to) = ROADS[road];
                let long = far(from, to);
                let (ux, uy) = ((to.0 - from.0) / long, (to.1 - from.1) / long);
                let here = play.runs[b].at;
                let along = |p: (f32, f32)| (p.0 - c.0 - from.0) * ux + (p.1 - c.1 - from.1) * uy;
                let aside = |p: (f32, f32)| ((p.1 - c.1 - from.1) * ux - (p.0 - c.0 - from.0) * uy).abs();
                let on = along(here).clamp(0.0, long);
                // It takes the water with it.
                arena.wet_the_ground(false, |p| aside(p) < 9.0 && (-6.0..on - 4.0).contains(&along(p)));
                let ahead = |p: (f32, f32)| aside(p) < 9.0 && (0.0..10.0).contains(&(along(p) - on));
                let goes_on = arena.hollow_ground().any(|(p, wet)| wet && ahead(p));
                if on > long - 8.0 {
                    let end = (c.0 + to.0, c.1 + to.1);
                    play.runs[b].to = end;
                    if arena.run_on(play, b, ROLL, 0) {
                        arena.wear_down(CORES[b], DRAINED, events);
                        arena.wet_the_ground(false, |p| aside(p) < 9.0 && along(p) > -6.0);
                        play.each[b] = Does { what: FLATTENED, from: tick, until: tick + LIES };
                        (play.acts[b], play.bare[b]) = (tick, tick + LIES);
                        play.notes[3] = 1;
                    }
                } else if goes_on {
                    let next = on + 12.0;
                    play.runs[b].to = (c.0 + from.0 + next * ux, c.1 + from.1 + next * uy);
                    if arena.run_on(play, b, ROLL, 0) && far(play.runs[b].at, here) < 0.2 {
                        play.each[b] = Does { what: FLOATING, from: tick, until: tick + FREE };
                    }
                } else {
                    play.each[b] = Does { what: FLOATING, from: tick, until: tick + FREE };
                }
            }
            _ => {
                let wet = arena.hollow_ground().filter(|(p, wet)| *wet && far(*p, at) < CATCHES).map(|g| g.0);
                let near = wet.min_by(|a, b| far(*a, at).total_cmp(&far(*b, at)));
                if let Some(p) = near.filter(|_| tick >= does.until) {
                    let of = |k: &usize| {
                        let (from, to) = ROADS[*k];
                        far(p, (c.0 + (from.0 + to.0) / 2.0, c.1 + (from.1 + to.1) / 2.0))
                    };
                    let road = (0..3).min_by(|a, b| of(a).total_cmp(&of(b))).expect("three");
                    play.notes[2] = play.notes[2] & !(3 << (2 * b)) | (road as i32) << (2 * b);
                    play.each[b] = Does { what: ROLLING, from: tick, until: 0 };
                    continue;
                }
                // Never straight, and each its own way.
                let turn = 0.011 * tick as f32 + 2.1 * b as f32;
                let sway = 34.0 * (far(at, me) / 90.0).min(1.0);
                let to = arena.spot_for(b, (me.0 + sway * turn.cos(), me.1 + sway * turn.sin()));
                play.runs[b].to = to;
                let speed = FLOAT[play.notes[3] as usize & 1];
                arena.run_on(play, b, speed, 0);
                arena.run_over(b, events);
            }
        }
    }
}
