// SPDX-License-Identifier: GPL-3.0-or-later
//! The Birdcage, level 21: it swings through its room and turns by quarters. Blue goes
//! through its fine bars, that stop green; the bird is green. Each hinge broken takes the
//! bars of its corner with it.

use super::{Do, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;
use crate::structure::Rect;

const HINGES: [&str; 4] = ["first hinge", "second hinge", "third hinge", "last hinge"];
const BIRD: &str = "bird";
const OPEN: &[&str] = &[HINGES[0], HINGES[1], HINGES[2], HINGES[3], BIRD];

/// The bodies: what turns, and who does not.
const CAGE: usize = 0;
const PERCHED: usize = 1;
/// The middle of the drawing, that both turn round.
const MIDDLE: (f32, f32) = (51.0, 47.0);
/// The quarters of the drawing, a hinge and its bars in each.
const QUARTERS: [Rect; 4] = [(0, 0, 51, 47), (51, 0, 102, 47), (0, 47, 51, 94), (51, 47, 102, 94)];
const AROUND_THE_BIRD: Rect = (30, 18, 72, 78);

pub(crate) static BIRDCAGE: Recipe = Recipe {
    name: "THE BIRDCAGE",
    epithet: "a bored bird, behind bars",
    blueprint: || {
        let bird = [
            Piece::new(BIRD, 'g', ALL, Role::Core).of_body(PERCHED),
            Piece::new("beak", '#', AROUND_THE_BIRD, Role::Armor).hanging_on(BIRD).of_body(PERCHED),
        ];
        let hinges = (0..4).map(|k| Piece::new(HINGES[k], 'b', QUARTERS[k], Role::Limb));
        let bars = (0..4).map(|k| Piece::new("bars", '#', QUARTERS[k], Role::Armor).hanging_on(HINGES[k]));
        let shape = include_str!("../../../../../art/monsters/boss-birdcage/shape.txt");
        let pieces = bird.into_iter().chain(hinges).chain(bars).collect();
        Blueprint {
            pivots: vec![MIDDLE; 2],
            ..Blueprint::new(shape, pieces, |letter| if letter == 'b' { 22.0 } else { 74.0 })
        }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: STEPS },
        Stage { standing: 2, pace: 1.2, steps: STEPS },
        // No cage any more.
        Stage { standing: 0, pace: 1.0, steps: &[Step { lasts: 540, ..SWINGS }, PUFFS, SHRIEKS] },
    ],
    drawn: Some(Side::Bottom),
    rule: Some(stays_in_its_cage),
    room: NO_SHELTER,
    ..PLAIN
};

/// Seeds, by threes.
const SEED: Shot = Shot { color: 0, speed: 0.55, radius: 4.0, waits: 60, bounces: 0 };
const fn spits(at: u64, count: usize, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Fan { count, spread: 0.32, shot: SEED, ahead } }
}
/// So far from the walls that it has room to turn.
const SWINGS: Step = Step {
    lasts: 480,
    moves: Move::Swing { margin: 26.0 },
    does: &[spits(150, 3, 190)],
    open: OPEN,
    warns: false,
    yields: false,
};
/// Its bars rattle, then it turns a quarter.
const RATTLES: Step = Step { lasts: 126, moves: Move::Still, does: &[], open: OPEN, warns: true, yields: false };
const TURNS: Step =
    Step { lasts: 126, moves: Move::Spin { every: 2, steps: 60 }, does: &[], open: OPEN, warns: false, yields: false };
/// The time to find its wide side.
const HANGS: Step = Step { lasts: 480, does: &[spits(200, 3, 0)], ..STILL };
const STILL: Step = Step { warns: false, ..RATTLES };
const STEPS: &[Step] = &[SWINGS, RATTLES, TURNS, HANGS];

const PUFFS: Step = Step { lasts: 126, ..RATTLES };
const SHRIEKS: Step =
    Step { lasts: 260, does: &[Timed::first(Do::Ring { count: 10, shot: SEED, ahead: 170 })], ..STILL };

/// Whoever comes this near to its middle, in the doorway of its wide side too, is pecked, that
/// long after (0.6 s), and again soon.
const NEAR: f32 = 54.0;
const PECKS: f32 = 57.0;
const PECKS_AFTER: u64 = 108;
const PECKS_AGAIN: u64 = 150;

/// The bird goes where its cage goes, and does not turn with it. One can fly between the wide
/// bars: it pecks there. `notes`: the tick it can again.
fn stays_in_its_cage(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    arena.bring_along(PERCHED, CAGE);
    if tick as i32 >= play.notes[0] && arena.is_near_a_body(PERCHED, NEAR) {
        arena.strike_round_a_body(PERCHED, PECKS, PECKS_AFTER);
        play.notes[0] = (tick + PECKS_AGAIN) as i32;
    }
}
