// SPDX-License-Identifier: GPL-3.0-or-later
//! The Claw Machine, level 11: it hangs over the room, only its shadow on the
//! ground, that follows the player; it drops, and for a while is stuck there.

use super::{Do, Ground, Move, Recipe, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const PRONGS: [&str; 3] = ["left prong", "right prong", "front prong"];
const MOTOR: &str = "motor";

pub(crate) static CLAW_MACHINE: Recipe = Recipe {
    name: "THE CLAW MACHINE",
    epithet: "you are the prize",
    blueprint: || {
        let pieces = vec![
            Piece::new(PRONGS[0], 'b', (0, 32, 28, 82), Role::Limb),
            Piece::new(PRONGS[1], 'b', (60, 32, 88, 82), Role::Limb),
            Piece::new(PRONGS[2], 'b', (35, 48, 53, 87), Role::Limb),
            Piece::new(MOTOR, 'g', ALL, Role::Core),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-claw-machine/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'b' { 8.0 } else { 9.0 })
    },
    stages: &[
        Stage { standing: 2, pace: 1.0, steps: &[RISES, follows(0), DROPS, STUCK, RISES, follows(FALL), DROPS, STUCK] },
        // No prong left: twice in a row.
        Stage {
            standing: 0,
            pace: 1.15,
            steps: &[RISES, follows(0), DROPS, HARDLY, RISES, follows(FALL), DROPS, STUCK],
        },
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

const RISES: Step =
    Step { lasts: 70, moves: Move::Still, does: &[Timed::first(Do::TakeOff)], open: &[], warns: false, yields: false };

/// Its shadow goes over the player, or where they are going.
const fn follows(ahead: u64) -> Step {
    Step { lasts: 330, moves: Move::Stalk { speed: 0.8, ahead }, does: &[], open: &[], warns: false, yields: false }
}

/// The ground shows where, for 1.5 s, then it is there.
const FALL: u64 = 270;
const DROPS: Step = Step {
    lasts: FALL + 2,
    moves: Move::Still,
    does: &[
        Timed::first(Do::Strike { ground: Ground::Under { radius: 54.0 }, after: FALL }),
        // In a corner it cannot come over them: a prong reaches there.
        Timed::first(Do::Aim { ahead: 0, apart: 0.0 }),
        Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: FALL }),
        Timed { at: FALL, every: 0, does: Do::Land },
    ],
    open: &[],
    warns: false,
    yields: false,
};

/// A gift out of the machine: it bounces once.
const GIFT: Do =
    Do::Shoot { from: MOTOR, shot: Shot { color: 1, speed: 0.6, radius: 5.0, waits: 150, bounces: 1 }, ahead: 0 };
const STUCK: Step = Step {
    lasts: 480,
    moves: Move::Still,
    does: &[Timed { at: 90, every: 240, does: GIFT }],
    open: &[PRONGS[0], PRONGS[1], PRONGS[2], MOTOR],
    warns: false,
    yields: false,
};
const HARDLY: Step = Step { lasts: 150, does: &[], ..STUCK };
