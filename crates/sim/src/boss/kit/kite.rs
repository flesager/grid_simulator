// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kite and its Reel, level 24: what flies cannot be hurt, but what holds it can. Three
//! knots along its line, then the reel it is flown from, by nobody. It dives along a lane.

use super::{Do, Move, NO_SHELTER, PLAIN, Recipe, Shot, Stage, Step, Timed};
use crate::arena::KiteAct;
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;

pub(crate) const KNOTS: [&str; 3] = ["first knot", "second knot", "third knot"];
const REEL: &str = "reel";
/// The body its reel is, after the kite and its knots.
pub(crate) const REEL_BODY: usize = 4;
const HELD: &[&str] = &KNOTS;

pub(crate) static KITE: Recipe = Recipe {
    name: "THE KITE AND ITS REEL",
    epithet: "no one is holding it",
    blueprint: || {
        let knots = [(80, 0, 103, 28), (103, 14, 130, 42), (103, 44, 130, 72)];
        let knots = (0..3).map(|k| Piece::new(KNOTS[k], 'b', knots[k], Role::Limb).of_body(k + 1));
        let pieces = [
            Piece::new("kite", '#', (0, 0, 76, 74), Role::Armor),
            Piece::new(REEL, 'g', ALL, Role::Core).of_body(REEL_BODY),
            Piece::new("frame", '#', ALL, Role::Armor).hanging_on(REEL).of_body(REEL_BODY),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-kite-and-reel/shape.txt");
        let pieces = knots.chain(pieces).collect();
        let pivots = vec![(37.0, 34.0), (93.0, 14.0), (113.0, 28.0), (117.0, 58.0), (98.0, 92.0)];
        Blueprint { pivots, ..Blueprint::new(shape, pieces, |letter| if letter == 'b' { 16.0 } else { 40.0 }) }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: STEPS },
        Stage { standing: 3, pace: 1.1, steps: STEPS },
        Stage { standing: 2, pace: 1.1, steps: TWICE },
        // The line holds by the reel alone, that turns by itself.
        Stage { standing: 0, pace: 1.0, steps: &[SPINS, AIMS_FREE, DIVES_FREE, SPINS, AIMS_FREE, DIVES_FREE, WINDS] },
    ],
    drawn: Some(Side::Bottom),
    line: true,
    room: NO_SHELTER,
    ..PLAIN
};

/// It glides over the room, round its reel, and lets something fall now and then.
const DROP: Shot = Shot { color: 1, speed: 0.55, radius: 4.5, waits: 72, bounces: 0 };
const GLIDES: Step = Step {
    lasts: 420,
    moves: Move::Kite(KiteAct::Glides),
    does: &[Timed { at: 200, every: 0, does: Do::Fan { count: 3, spread: 0.3, shot: DROP, ahead: 160 } }],
    open: HELD,
    warns: false,
    yields: false,
};
/// It turns its nose to where they are going, and the ground shows its lane, then it is there.
const AIMS: Step = Step { lasts: 210, moves: Move::Kite(KiteAct::Aims), does: &[], warns: true, ..GLIDES };
const DIVES: Step = Step { lasts: 200, moves: Move::Kite(KiteAct::Dives), does: &[], ..GLIDES };
const STEPS: &[Step] = &[GLIDES, AIMS, DIVES];
const TWICE: &[Step] = &[GLIDES, AIMS, DIVES, AIMS, DIVES];

const FREE: &[&str] = &[REEL];
const SPINS: Step = Step {
    lasts: 330,
    does: &[Timed { at: 60, every: 0, does: Do::RingOf { body: REEL_BODY, count: 8, shot: DROP, ahead: 130 } }],
    open: FREE,
    ..GLIDES
};
const AIMS_FREE: Step = Step { open: FREE, ..AIMS };
const DIVES_FREE: Step = Step { open: FREE, ..DIVES };
const WINDS: Step = Step { lasts: 300, does: &[], open: FREE, ..GLIDES };
