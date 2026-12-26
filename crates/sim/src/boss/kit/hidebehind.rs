// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hidebehind, level 28, seen from above: it holds a mast between the player and itself, and
//! goes round it as they do. Its hands show, its back never does, but in the mirrors of its
//! room; or once it has leapt to another mast, and catches its breath.

use super::{Do, Move, NO_SHELTER, PLAIN, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;

const LEFT: &str = "left hand";
const RIGHT: &str = "right hand";
const BACK: &str = "back";
const OPEN: &[&str] = &[LEFT, RIGHT, BACK];

pub(crate) static HIDEBEHIND: Recipe = Recipe {
    name: "THE HIDEBEHIND",
    epithet: "never where you look",
    blueprint: || {
        let pieces = vec![
            Piece::new(LEFT, 'b', (0, 60, 36, 83), Role::Core),
            Piece::new(RIGHT, 'b', ALL, Role::Core),
            Piece::new(BACK, 'g', ALL, Role::Core),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-hidebehind/shape.txt");
        let strength = |letter| if letter == 'b' { 18.0 } else { 38.0 };
        // It turns round its mast, that stands between its hands.
        Blueprint { pivots: vec![(36.0, 63.0)], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[hides(2), CROUCHES, LEAPS, PANTS] },
        // A hand lost, it goes round more slowly.
        Stage { standing: 2, pace: 1.0, steps: &[hides(3), CROUCHES, LEAPS, PANTS] },
        // Or both: it hardly holds on.
        Stage { standing: 0, pace: 1.1, steps: &[hides(5), CROUCHES, LEAPS, CROUCHES, LEAPS, PANTS] },
    ],
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, masts: true, ..NO_SHELTER },
    ..PLAIN
};

/// What it tears from its mast.
const SPLINTER: Shot = Shot { color: 2, speed: 0.6, radius: 4.0, waits: 48, bounces: 0 };
/// The mast between them, a step of its drawing every so many ticks.
const fn hides(every: u64) -> Step {
    Step {
        lasts: 480,
        moves: Move::Turn { every, ahead: 0, beside: 0.0 },
        does: &[Timed { at: 150, every: 210, does: Do::Fan { count: 3, spread: 0.3, shot: SPLINTER, ahead: 120 } }],
        open: OPEN,
        warns: false,
        yields: false,
    }
}
/// Its way to another mast shows.
const CROUCHES: Step = Step { lasts: 144, moves: Move::Crouch, does: &[], open: OPEN, warns: true, yields: false };
const LEAPS: Step = Step { lasts: 76, moves: Move::LeapToTheMast, warns: false, ..CROUCHES };
/// It has its back to where it came from.
const PANTS: Step = Step { lasts: 300, moves: Move::Still, ..LEAPS };
