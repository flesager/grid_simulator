// SPDX-License-Identifier: GPL-3.0-or-later
//! The Cracked Bell, level 1: it swings through its room and tolls at each end.
//! One band, one cannon: its lip is blue, its shoulder red.

use super::{Do, Move, Recipe, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const LIP: &str = "lip";
const SHOULDER: &str = "shoulder";
const BANDS: &[&str] = &[LIP, SHOULDER];

pub(crate) static CRACKED_BELL: Recipe = Recipe {
    name: "THE CRACKED BELL",
    epithet: "one note too many",
    blueprint: || {
        let pieces = vec![
            Piece::new(LIP, 'b', ALL, Role::Core),
            Piece::new(SHOULDER, 'r', ALL, Role::Core),
            // Its tongue falls with its lip, its crown with its shoulder.
            Piece::new("tongue", '#', (0, 97, usize::MAX, usize::MAX), Role::Armor).hanging_on(LIP),
            Piece::new("crown", '#', (0, 0, usize::MAX, 14), Role::Armor).hanging_on(SHOULDER),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-cracked-bell/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'b' { 7.0 } else { 6.0 })
    },
    stages: &[Stage { standing: 2, pace: 1.0, steps: STEPS }, Stage { standing: 0, pace: 1.25, steps: STEPS }],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: false,
    rule: None,
};

/// A ring of ten, one at the player or where they are going. It hangs long enough
/// for someone who takes 0.6 s to react: it is the first boss there is.
const fn toll(ahead: u64) -> Timed {
    Timed::first(Do::Ring {
        count: 10,
        shot: Shot { color: 0, speed: 0.5, radius: 4.0, waits: 140, bounces: 0 },
        ahead,
    })
}
const TOLLS: &[Timed] = &[toll(0)];
const TOLLS_AHEAD: &[Timed] = &[toll(260)];

const SWINGS: Step =
    Step { lasts: 540, moves: Move::Swing { margin: 20.0 }, does: &[], open: BANDS, warns: false, yields: false };
const RAISES: Step = Step { lasts: 126, moves: Move::Still, does: &[], open: BANDS, warns: true, yields: false };
const RINGS: Step = Step { lasts: 180, moves: Move::Still, does: TOLLS, open: BANDS, warns: false, yields: false };
const STEPS: &[Step] = &[SWINGS, RAISES, RINGS, SWINGS, RAISES, Step { does: TOLLS_AHEAD, ..RINGS }];
