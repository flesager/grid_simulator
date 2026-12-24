// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hut on Hen's Legs, level 19: it always turns its back to the player, and hops
//! onto them. Its legs broken, it sits, and turns more slowly than one can run: its
//! door is on the other side.

use super::{Do, Ground, Move, Recipe, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const LEFT: &str = "left leg";
const RIGHT: &str = "right leg";
const DOOR: &str = "door";
const LEGS: &[&str] = &[LEFT, RIGHT];

pub(crate) static HUT: Recipe = Recipe {
    name: "THE HUT ON HEN'S LEGS",
    epithet: "it turns its back to you",
    blueprint: || {
        let pieces = vec![
            Piece::new(LEFT, 'b', (0, 0, 52, 102), Role::Limb),
            Piece::new(RIGHT, 'b', (52, 0, 104, 102), Role::Limb),
            Piece::new(DOOR, 'r', ALL, Role::Core),
            // The claws, at the tip of the toes.
            Piece::new("left claws", '#', (0, 90, 40, 102), Role::Armor).hanging_on(LEFT),
            Piece::new("right claws", '#', (64, 90, 104, 102), Role::Armor).hanging_on(RIGHT),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-hut-on-hens-legs/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'b' { 22.0 } else { 26.0 })
    },
    stages: &[
        Stage {
            standing: 3,
            pace: 1.0,
            steps: &[
                turns_its_back(300, 2),
                CROUCHES,
                hops(0),
                LANDED,
                turns_its_back(300, 2),
                CROUCHES,
                hops(FLIES),
                LANDED,
            ],
        },
        // It limps.
        Stage { standing: 2, pace: 1.0, steps: &[turns_its_back(360, 4), CROUCHES, hops(FLIES), LANDED] },
        // It sits.
        Stage { standing: 0, pace: 1.0, steps: &[SITS, PUFFS] },
    ],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: true,
    rule: None,
};

/// One step of its turn every so many ticks: 60 of them for a quarter, that someone 76
/// cells away runs in 130 ticks. On its legs it keeps up; limping, it does not.
const fn turns_its_back(lasts: u64, every: u64) -> Step {
    Step { lasts, moves: Move::Hide { every }, does: &[], open: LEGS, warns: false, yields: false }
}
const CROUCHES: Step = Step { warns: true, ..turns_its_back(180, 4) };

/// Its middle comes down that far from the walls, in cells: wherever it sits in the
/// end, whichever way it turns, one can go round it.
const APART: f32 = 84.0;
/// In the air for so long, over where it comes down.
const FLIES: u64 = 228;
const fn hops(ahead: u64) -> Step {
    let does = if ahead == 0 { HERE } else { AHEAD };
    Step { lasts: FLIES + 2, moves: Move::Leap { by: FLIES - 6 }, does, open: &[], warns: false, yields: false }
}
const HERE: &[Timed] = &[aims(0), RISES, LANDS_ON, TOES, STAMPS, COMES_DOWN];
const AHEAD: &[Timed] = &[aims(FLIES), RISES, LANDS_ON, TOES, STAMPS, COMES_DOWN];
const fn aims(ahead: u64) -> Timed {
    Timed::first(Do::Aim { ahead, apart: APART })
}
const RISES: Timed = Timed::first(Do::TakeOff);
const LANDS_ON: Timed = Timed::first(Do::Strike { ground: Ground::Aimed { radius: 64.0 }, after: FLIES });
/// In a corner, it cannot come down on them.
const TOES: Timed = Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: FLIES });
/// Then the ground, all round: shown from the start, for nobody to run into it.
const STAMPS: Timed =
    Timed::first(Do::Strike { ground: Ground::Shock { inner: 72.0, outer: 112.0 }, after: FLIES + 162 });
const COMES_DOWN: Timed = Timed { at: FLIES, every: 0, does: Do::Land };
const LANDED: Step = Step { lasts: 200, moves: Move::Still, does: &[], open: LEGS, warns: false, yields: false };

/// The stove, through the chimney: all round, one of them to the player or ahead.
const EMBER: Shot = Shot { color: 2, speed: 0.5, radius: 4.0, waits: 72, bounces: 0 };
const fn embers(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Ring { count: 8, shot: EMBER, ahead } }
}
/// It heaves and drops back: nobody waits against its walls, where no ember goes.
const fn thuds(at: u64) -> Timed {
    Timed { at, every: 0, does: Do::Strike { ground: Ground::Under { radius: 72.0 }, after: 180 } }
}
const SITS: Step = Step {
    lasts: 540,
    moves: Move::Hide { every: 6 },
    does: &[embers(60, 0), thuds(150), embers(300, 150), thuds(440)],
    open: &[DOOR],
    warns: false,
    yields: false,
};
/// Out of breath: the time to go round.
const PUFFS: Step =
    Step { lasts: 260, moves: Move::Still, does: &[embers(200, 0)], open: &[DOOR], warns: false, yields: false };
