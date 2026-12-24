// SPDX-License-Identifier: GPL-3.0-or-later
//! The Weathercock, level 3: planted, it turns its arrow to the player, stops,
//! creaks, and a squall goes through the room where it points. Its tail lies open
//! while it is still, then its comb.

use super::{Do, Ground, Move, Recipe, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const TAIL: &str = "tail";
const COMB: &str = "comb";

pub(crate) static WEATHERCOCK: Recipe = Recipe {
    name: "THE WEATHERCOCK",
    epithet: "it calls the wind",
    blueprint: || {
        let pieces = vec![
            Piece::new(TAIL, 'g', ALL, Role::Limb),
            Piece::new(COMB, 'b', ALL, Role::Core),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-weathercock/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'g' { 60.0 } else { 62.0 })
    },
    stages: &[
        Stage { standing: 2, pace: 1.0, steps: &[turns(0), CREAKS, STILL, turns(180), CREAKS, STILL] },
        Stage { standing: 0, pace: 1.15, steps: &[turns(0), CREAKS_TWICE, STILL, turns(180), CREAKS_TWICE, STILL] },
    ],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: false,
    rule: None,
};

/// A feather, now and then, ahead of who follows it round.
const FEATHER: Timed = Timed {
    at: 72,
    every: 144,
    does: Do::Shoot {
        from: "body",
        shot: Shot { color: 0, speed: 0.6, radius: 4.0, waits: 36, bounces: 0 },
        ahead: 150,
    },
};

/// It turns to the player, or to where they are going.
const fn turns(ahead: u64) -> Step {
    Step {
        lasts: 340,
        moves: Move::Turn { every: 3, ahead, beside: ARROW },
        does: &[FEATHER],
        open: &[COMB],
        warns: false,
        yields: false,
    }
}

/// The arrow is that far beside the point it turns round, in cells.
const ARROW: f32 = -21.0;
const HALF: f32 = 20.0;
const AHEAD: Ground = Ground::Lane { half: HALF, beside: ARROW, across: false };
const ACROSS: Ground = Ground::Lane { half: HALF, beside: 0.0, across: true };
const fn strikes(ground: Ground) -> Timed {
    Timed::first(Do::Strike { ground, after: 180 })
}
const fn blows(ground: Ground) -> Timed {
    Timed::first(Do::Wind { ground, after: 180, lasts: 180, strong: 0.9 })
}

const CREAKS: Step = Step {
    lasts: 180,
    moves: Move::Still,
    does: &[strikes(AHEAD), blows(AHEAD)],
    open: &[TAIL, COMB],
    warns: true,
    yields: false,
};
const CREAKS_TWICE: Step = Step { does: &[strikes(AHEAD), blows(AHEAD), strikes(ACROSS), blows(ACROSS)], ..CREAKS };
/// The time to go round to its tail.
const STILL: Step =
    Step { lasts: 400, moves: Move::Still, does: &[], open: &[TAIL, COMB], warns: false, yields: false };
