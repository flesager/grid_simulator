// SPDX-License-Identifier: GPL-3.0-or-later
//! The Murmuration, level 17: sixteen birds that fly as one. Their shape tells what they
//! are about to do; one that breaks sends out its color, and wears those beside it.

use super::{Move, Recipe, Stage, Step};
use crate::arena::Shape;
use crate::boss::Role;
use crate::boss::drawing::{Blueprint, Piece};

/// The birds, by place in the arrow, from its beak: their names, their middle in the
/// drawing and their color.
pub(crate) const BIRDS: [(&str, (usize, usize), char); 16] = [
    ("beak of the arrow", (64, 101), 'b'),
    ("bird 2", (44, 82), 'g'),
    ("bird 3", (84, 82), 'g'),
    ("bird 4", (64, 82), 'g'),
    ("bird 5", (64, 64), 'r'),
    ("bird 6", (44, 64), 'r'),
    ("bird 7", (84, 64), 'r'),
    ("bird 8", (26, 69), 'b'),
    ("bird 9", (102, 69), 'b'),
    ("bird 10", (64, 45), 'b'),
    ("bird 11", (9, 55), 'g'),
    ("bird 12", (119, 55), 'g'),
    ("bird 13", (64, 27), 'g'),
    ("bird 14", (64, 8), 'r'),
    ("bird 15", (44, 8), 'b'),
    ("bird 16", (84, 8), 'b'),
];
const NAMES: [&str; 16] = {
    let mut names = [""; 16];
    let mut k = 0;
    while k < 16 {
        names[k] = BIRDS[k].0;
        k += 1;
    }
    names
};

pub(crate) static MURMURATION: Recipe = Recipe {
    name: "THE MURMURATION",
    epithet: "strike them when they draw together",
    blueprint: || {
        let bird = |(k, (name, (x, y), letter)): (usize, (&'static str, (usize, usize), char))| {
            let around = (x - 9, y - 8, x + 10, y + 9);
            [
                Piece::new(name, letter, around, Role::Core).of_body(k),
                Piece::new("beak", '#', around, Role::Armor).hanging_on(name).of_body(k),
            ]
        };
        let pieces = BIRDS.into_iter().enumerate().flat_map(bird).collect();
        let shape = include_str!("../../../../../art/monsters/boss-murmuration/shape.txt");
        Blueprint::new(shape, pieces, |_| 54.0)
    },
    stages: &[
        Stage { standing: 11, pace: 1.15, steps: ALL_THREE },
        Stage { standing: 6, pace: 1.3, steps: ALL_THREE },
        // Too few for a wall: they dive.
        Stage {
            standing: 0,
            pace: 1.4,
            steps: &[
                BALL,
                shows(Shape::Arrow),
                goes(Shape::Arrow),
                shows(Shape::Arrow),
                goes(Shape::Arrow),
                BALL,
                shows(Shape::Ring),
                goes(Shape::Ring),
            ],
        },
    ],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: true,
    necks: false,
    wants_room: true,
    rule: None,
};

const ALL_THREE: &[Step] = &[
    BALL,
    shows(Shape::Arrow),
    goes(Shape::Arrow),
    BALL,
    shows(Shape::Ring),
    goes(Shape::Ring),
    BALL,
    shows(Shape::Wall),
    goes(Shape::Wall),
];

/// Tight in the middle, they turn: the time to fire.
const BALL: Step =
    Step { lasts: 290, moves: Move::Flock(Shape::Ball), does: &[], open: &NAMES, warns: false, yields: false };
/// The shape first, then what it does.
const fn shows(shape: Shape) -> Step {
    Step { lasts: 215, moves: Move::Flock(shape), warns: true, ..BALL }
}
const fn goes(shape: Shape) -> Step {
    let lasts = if matches!(shape, Shape::Ring) { 480 } else { 400 };
    Step { lasts, moves: Move::Flock(shape), ..BALL }
}
