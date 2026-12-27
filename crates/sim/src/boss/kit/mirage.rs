// SPDX-License-Identifier: GPL-3.0-or-later
//! The Mirage, level 48: an oasis that walks, and up to three that are not there. What is real
//! stops a wave, and has a shade on the sand.

use super::{Besides, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Canvas, Piece};
use crate::footprint::Side;

/// The feet of its palms; then those of each false one.
const FEET: &[&str] = &["blue foot", "green foot", "red foot"];
const FALSE_FEET: [[&str; 3]; 3] = [
    ["first blue air", "first green air", "first red air"],
    ["second blue air", "second green air", "second red air"],
    ["third blue air", "third green air", "third red air"],
];
const FALSE_ONES: [&str; 3] = ["first false oasis", "second false oasis", "third false oasis"];
const ALL_FEET: &[&str] = &[
    "blue foot",
    "green foot",
    "red foot",
    FALSE_FEET[0][0],
    FALSE_FEET[0][1],
    FALSE_FEET[0][2],
    FALSE_FEET[1][0],
    FALSE_FEET[1][1],
    FALSE_FEET[1][2],
    FALSE_FEET[2][0],
    FALSE_FEET[2][1],
    FALSE_FEET[2][2],
];
const AWAY: &[&str] = &[
    FALSE_FEET[0][0],
    FALSE_FEET[0][1],
    FALSE_FEET[0][2],
    FALSE_FEET[1][0],
    FALSE_FEET[1][1],
    FALSE_FEET[1][2],
    FALSE_FEET[2][0],
    FALSE_FEET[2][1],
    FALSE_FEET[2][2],
    FALSE_ONES[0],
    FALSE_ONES[1],
    FALSE_ONES[2],
];

/// How large the drawing of one is, and the point it goes by.
const ONE: (usize, usize) = (78, 67);
const POINT: (usize, usize) = (38, 36);

/// Where each starts on the drawing of them all, two by two.
const fn from(k: usize) -> (usize, usize) {
    ((ONE.0 + 2) * (k % 2), (ONE.1 + 2) * (k / 2))
}

pub(crate) static MIRAGE: Recipe = Recipe {
    name: "THE MIRAGE",
    epithet: "one of them is there",
    blueprint: || {
        let mut pieces = Vec::new();
        for k in 0..4 {
            let (x, y) = from(k);
            let within = (x, y, x + ONE.0, y + ONE.1);
            for (n, letter) in ['b', 'g', 'r'].into_iter().enumerate() {
                let (name, role) = if k == 0 { (FEET[n], Role::Core) } else { (FALSE_FEET[k - 1][n], Role::Limb) };
                pieces.push(Piece::new(name, letter, within, role).of_body(k));
            }
            let name = if k == 0 { "oasis" } else { FALSE_ONES[k - 1] };
            pieces.push(Piece::new(name, '#', within, Role::Armor).of_body(k));
        }
        let shape = include_str!("../../../../../art/monsters/boss-mirage/shape.txt");
        let strength = |letter| if letter == 'b' { 38.0 } else { 34.0 };
        let point = |k: usize| ((from(k).0 + POINT.0) as f32, (from(k).1 + POINT.1) as f32);
        let pivots = (0..4).map(point).collect();
        Blueprint { reads: four_of_it, pivots, away: AWAY, ..Blueprint::new(shape, pieces, strength) }
    },
    medal: Some(include_str!("../../../../../art/monsters/boss-mirage/shape.txt")),
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SHIMMERS, CHANGES, THROWS, WALKS] },
        Stage { standing: 2, pace: 1.0, steps: &[SHIMMERS, CHANGES, THROWS, WALKS] },
        Stage { standing: 0, pace: 1.0, steps: &[SHIMMERS, CHANGES, THROWS, WALKS] },
    ],
    drawn: Some(Side::Bottom),
    only_cores: true,
    false_ones: true,
    room: RoomOf { larger: true, ..NO_SHELTER },
    besides: Some(fades),
    rule: Some(shimmers),
    ..PLAIN
};

fn four_of_it(one: &[&str]) -> Vec<String> {
    let mut all = Canvas::new((2 * ONE.0 + 2, 2 * ONE.1 + 2));
    (0..4).for_each(|k| all.lay(one, (0, 0), from(k)));
    all.rows()
}

/// Where they stand after a change, in shares of the room from its middle.
const PLACES: [(f32, f32); 4] = [(-0.27, -0.24), (0.27, -0.24), (0.27, 0.24), (-0.27, 0.24)];

/// The air trembles, they fade.
const SHIMMERS: Step =
    Step { lasts: 150, moves: Move::Rule(0), does: &[], open: ALL_FEET, warns: false, yields: false };
/// They are elsewhere: the ground shakes where each comes.
const LANDS: u64 = 196;
const CHANGES: Step = Step { lasts: LANDS + 4, moves: Move::Rule(1), open: &[], ..SHIMMERS };
/// From each of them; one can only be hit by those of the true one.
const THROWS: Step = Step { lasts: 480, moves: Move::Rule(2), warns: true, ..SHIMMERS };
const NUT: Shot = Shot { color: 1, speed: 0.85, radius: 4.5, waits: 50, bounces: 0 };
/// They come nearer, all alike; and the ground opens under who stays there.
const WALKS: Step = Step { lasts: 560, moves: Move::Rule(3), ..SHIMMERS };
const WALKING: f32 = 0.42;

/// How much they show, that long into a step: they fade, and come back.
fn fades(play: &Play, tick: u64) -> Besides {
    let Some(step) = MIRAGE.step(*play) else { return Besides::Shows(1.0) };
    let share = tick.saturating_sub(play.from) as f32 / step.lasts as f32;
    Besides::Shows(match step.moves {
        Move::Rule(0) => 1.0 - 0.75 * share + 0.12 * (0.5 * tick as f32).sin() * share,
        Move::Rule(1) => (0.25 * (1.0 - 3.0 * share)).max(2.5 * share - 1.5).clamp(0.0, 1.0),
        _ => 1.0,
    })
}

/// `notes`: the place the true one is in, from 1; how many false ones there are.
fn shimmers(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    play.body = 0;
    let Some(step) = MIRAGE.step(*play) else { return };
    let since = tick - play.from;
    let false_ones = play.notes[1] as usize;
    // Worn as it is, at each moment.
    (1..=false_ones).for_each(|b| arena.wear_as_the_true_one(b));
    match step.moves {
        Move::Rule(1) => {
            let c = arena.middle_of_the_lair();
            let (wide, high) = arena.size_of_the_lair();
            let place = |k: usize| {
                let (x, y) = PLACES[k % PLACES.len()];
                (c.0 + x * wide, c.1 + y * high)
            };
            if since == 0 {
                play.notes[1] = play.stage as i32 + 1;
                // Never where it was.
                let next = 1 + arena.somewhere() as usize % (PLACES.len() - 1);
                let first = (play.notes[0].max(1) as usize - 1 + next) % PLACES.len();
                play.notes[0] = first as i32 + 1;
                arena.vanish_to(place(first));
                (1..4).for_each(|b| arena.send_away(b));
                for b in 1..=play.notes[1] as usize {
                    arena.show_a_false_one(b, place(first + b));
                }
            }
            if since == LANDS - 165 {
                for b in 0..=play.notes[1] as usize {
                    arena.strike_there(place(play.notes[0] as usize - 1 + b), 36.0, 165);
                }
            }
            if since == LANDS {
                arena.is_there_again();
            }
        }
        Move::Rule(2) if since == 165 || since == 330 => {
            arena.throw_from_them_all(false_ones, (3, 0.34), NUT);
        }
        Move::Rule(3) => {
            arena.walk_them_all(false_ones, WALKING);
            if since == 120 || since == 340 {
                arena.strike_the_player(26.0, if since == 120 { 0 } else { 150 }, 170);
            }
        }
        _ => {}
    }
}
