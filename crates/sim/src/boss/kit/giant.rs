// SPDX-License-Identifier: GPL-3.0-or-later
//! The Giant without a Heart, level 38: his heart is far away, on an isle, in a well, in a duck, in
//! an egg. Nothing hurts him. Ice is the way to the isles, and he walks on it as well: red cuts it
//! behind one, or under him.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;

const DUCK: &str = "duck";
const EGG: &str = "egg";
const HEART: &str = "heart";
const HEARTS: &[&str] = &[DUCK, EGG, HEART];

/// The drawing of all of them, its middle that of the room; the giant is at the top, the heart
/// waits at the bottom.
const SIZE: (usize, usize) = (190, 268);
const GIANT_AT: (usize, usize) = (95, 44);
const HEART_AT: (usize, usize) = (95, 236);
/// The middle of each well on it, and of each isle, in blocks from the middle of the room.
const WELLS: [(usize, usize); 2] = [(38, 134), (152, 134)];
const ISLES: [f32; 2] = [-9.5, 9.5];

pub(crate) static GIANT: Recipe = Recipe {
    name: "THE GIANT WITHOUT A HEART",
    epithet: "it is not here, he says",
    blueprint: || {
        let around = |(x, y): (usize, usize)| (x - 36, y - 36, x + 36, y + 36);
        let pieces = vec![
            Piece::new("giant", '#', (0, 0, 190, 90), Role::Armor),
            // What is in the wells first: the letters in them are theirs.
            Piece::new(DUCK, 'g', ALL, Role::Core).of_body(3),
            Piece::new("bill", 'x', ALL, Role::Armor).of_body(3).hanging_on(DUCK),
            Piece::new(EGG, 'b', ALL, Role::Core).of_body(4),
            Piece::new(HEART, 'r', ALL, Role::Core).of_body(5),
            Piece::new("first well", '#', around(WELLS[0]), Role::Armor).of_body(1),
            Piece::new("second well", '#', around(WELLS[1]), Role::Armor).of_body(2),
        ];
        let point = |(x, y): (usize, usize)| (x as f32, y as f32);
        let [first, second] = WELLS.map(point);
        let pivots = vec![point(GIANT_AT), first, second, first, second, point(HEART_AT)];
        let shape = include_str!("../../../../../art/monsters/boss-heartless-giant/shape.txt");
        let strength = |letter| match letter {
            'g' => 10.0,
            'b' => 19.0,
            _ => 12.0,
        };
        Blueprint { reads: all_of_it, pivots, away: &[EGG, HEART], ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-heartless-giant/shape.txt")),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[WALKS, STAMPS, WALKS, THROWS] },
        Stage { standing: 2, pace: 1.1, steps: &[WALKS, THROWS, WALKS, STAMPS, WALKS, THROWS] },
        Stage { standing: 0, pace: 1.2, steps: &[WALKS, THROWS, WALKS, STAMPS, WALKS, THROWS] },
    ],
    aside: &[SINKS, CLIMBS],
    drawn: Some(Side::Bottom),
    far_side: true,
    room: RoomOf { waters: LAKE, ..NO_SHELTER },
    rule: Some(comes),
    ..PLAIN
};

/// The mouths of the wells look at each other.
fn all_of_it(giant: &[&str]) -> Vec<String> {
    const IN_A_WELL: (usize, usize) = (25, 27);
    let mut all = Canvas::new(SIZE);
    all.lay(giant, (52, 42), GIANT_AT);
    // The bill of the duck, that is drawn as the well is.
    let duck = rows_of(include_str!("../../../../../art/monsters/boss-heartless-giant/shape-well-duck.txt"));
    let billed = |(j, line): (usize, &&str)| -> String {
        let is_bill = |i: usize, c: char| c == '#' && (19..31).contains(&i) && (36..45).contains(&j);
        line.chars().enumerate().map(|(i, c)| if is_bill(i, c) { 'x' } else { c }).collect()
    };
    let duck: Vec<String> = duck.iter().enumerate().map(billed).collect();
    all.lay_turned(&duck, IN_A_WELL, WELLS[0], |(x, y)| (y, -x));
    let egg = rows_of(include_str!("../../../../../art/monsters/boss-heartless-giant/shape-well-egg.txt"));
    all.lay_turned(&egg, IN_A_WELL, WELLS[1], |(x, y)| (-y, x));
    let heart = rows_of(include_str!("../../../../../art/monsters/boss-heartless-giant/shape-well-heart.txt"));
    // Alone: the well it goes to is drawn already.
    let alone = |line: &&str| -> String {
        let near = |i: usize| (10..40).contains(&i) && line[10..40].contains('r');
        line.chars().enumerate().map(|(i, c)| if near(i) && c != '#' { c } else { '.' }).collect()
    };
    let heart: Vec<String> = heart.iter().map(alone).collect();
    all.lay(&heart, IN_A_WELL, HEART_AT);
    all.rows()
}

const LAKE: &[Pool] = &[isle(0), isle(1)];
/// Half of the lake each, round its isle.
const fn isle(k: usize) -> Pool {
    let side = if k == 0 { -8.5 } else { 8.5 };
    Pool { at: (side, 0.0), half: (8.5, 12.0), is_round: false, dry: Some(((ISLES[k], 0.0), 6.6)), ..POOL }
}

/// To them, by land or by ice.
const WALKS: Step = Step { lasts: 520, moves: Move::Rule(0), does: &[], open: HEARTS, warns: false, yields: true };
/// A foot up.
const STAMPS: Step = Step {
    lasts: 400,
    moves: Move::Still,
    does: &[
        Timed::first(Do::Aim { ahead: 0, apart: 0.0 }),
        Timed::first(Do::Strike { ground: Ground::Under { radius: 66.0 }, after: 190 }),
    ],
    warns: true,
    yields: false,
    ..WALKS
};
/// A rock, where they are, then where they go: it breaks the ice there.
const THROWS: Step = Step {
    lasts: 520,
    moves: Move::Rule(1),
    does: &[
        Timed::first(Do::Aim { ahead: 0, apart: 0.0 }),
        Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: ROCK }),
        // Once the first one is down: where it is aimed is where it breaks the ice.
        Timed { at: ROCK + 1, every: 0, does: Do::Aim { ahead: ROCK, apart: 0.0 } },
        Timed { at: ROCK + 2, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: ROCK } },
    ],
    warns: true,
    yields: false,
    ..WALKS
};
const ROCK: u64 = 171;
/// Through the ice, then out of the water.
const SINKS: Step = Step { lasts: 620, yields: false, ..WALKS };
const CLIMBS: Step = Step { lasts: 500, ..SINKS };

/// How fast he goes, by land, and once they are on ice or on an isle.
const SLOW: f32 = 0.36;
const FAST: f32 = 0.48;

/// `notes`: whether what was in the first thing is out, then in the second.
fn comes(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    // One in the other: the next shows up as one breaks.
    if !arena.stands(DUCK) && play.notes[0] == 0 {
        play.notes[0] = 1;
        arena.show_a_body(4, 4, 0);
    }
    if !arena.stands(DUCK) && !arena.stands(EGG) && play.notes[0] == 1 && play.notes[1] == 0 {
        play.notes[1] = 1;
        // As the first well is turned.
        arena.show_a_body(5, 1, 180);
    }
    (play.body, play.warns) = (0, 1);
    if play.step == usize::MAX {
        return;
    }
    let at = arena.point_of(0);
    match play.aside() {
        Some(0) => {
            if tick + 1 >= play.until {
                arena.takes_its_mark(play, 0);
                play.runs[0].to = arena.nearest_bank(0, at);
                play.begins(ASIDE + 1, tick, CLIMBS.lasts);
            }
        }
        Some(_) => {
            if arena.run_on(play, 0, 0.7, 3) {
                play.until = tick + 1;
            }
        }
        None if arena.is_in_open_water(at) => {
            arena.call_off_the_strikes();
            play.begins(ASIDE, tick, SINKS.lasts);
        }
        None => {
            let step = GIANT.step(*play);
            if step.is_some_and(|step| step.yields) {
                let me = arena.player_soon_at(0);
                let speed = if arena.ice_at(me).is_some() || arena.is_on_an_isle(me) { FAST } else { SLOW };
                arena.walk_by_land_or_ice(play, 0, speed);
                arena.run_over(0, events);
            } else if step.is_some_and(|step| step.moves == THROWS.moves) {
                let since = ((tick - play.from) as f32 * GIANT.stages[play.stage].pace) as u64;
                // Where a rock comes down, no ice is left.
                if since == ROCK || since == 2 * ROCK + 2 {
                    let (x, y) = play.prey;
                    arena.turn_the_waters(false, |p| (p.0 - x).hypot(p.1 - y) < 26.0);
                }
            }
        }
    }
}
