// SPDX-License-Identifier: GPL-3.0-or-later
//! The Fox of the Northern Lights, level 34: her tail sweeps the snow, and the sky burns. She goes
//! round and round, then cuts through. Over water she leaps; on ice she cannot turn: she goes
//! straight on to the wall, and falls on her side, her flank bare.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, POOL, Play, Pool, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::tuning::{SHOT_LEVELS, VIOLET};

const RING: &str = "ring";
const TIP: &str = "tip";
const FLANK: &str = "flank";
const TAIL: &[&str] = &[RING, TIP];
const ALL_OF_HER: &[&str] = &[RING, TIP, FLANK];

/// The point she turns round is `pivot`, in the drawing.
fn blueprint(shape: &'static str, pivot: (f32, f32)) -> Blueprint {
    let pieces = vec![
        Piece::new(RING, 'g', ALL, Role::Core),
        Piece::new(TIP, 'b', ALL, Role::Core),
        Piece::new(FLANK, 'r', ALL, Role::Core),
        Piece::new("body", '#', ALL, Role::Armor),
    ];
    let strength = |letter| if letter == 'r' { 24.0 } else { 20.0 };
    Blueprint { in_order: true, pivots: vec![pivot], ..Blueprint::new(shape, pieces, strength) }
}

pub(crate) static AURORA_FOX: Recipe = Recipe {
    name: "THE FOX OF THE NORTHERN LIGHTS",
    epithet: "on ice she cannot turn",
    blueprint: || blueprint(include_str!("../../../../../art/monsters/boss-aurora-fox/shape.txt"), (16.0, 44.0)),
    second: Some(&LYING),
    stages: &[
        Stage {
            standing: 3,
            pace: 1.0,
            steps: &[LOPES, EYES, CUTS, BREATHES, LOPES, SHAKES, LOPES, LEADS, CUTS, FLARES],
        },
        Stage {
            standing: 2,
            pace: 1.0,
            steps: &[LOPES, SHAKES, LOPES, EYES, CUTS, BREATHES, LOPES, LEADS, CUTS, FLARES],
        },
        // Twice in a row.
        Stage { standing: 0, pace: 1.1, steps: &[LOPES, SHAKES, LOPES, EYES, CUTS, LEADS, CUTS, BREATHES] },
    ],
    aside: &[SLIDES, LIES],
    room: RoomOf { waters: PONDS, light: &[SHOT_LEVELS[2], SHOT_LEVELS[0], VIOLET], ..NO_SHELTER },
    rule: Some(slips),
    ..PLAIN
};

/// On her side.
static LYING: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || blueprint(include_str!("../../../../../art/monsters/boss-aurora-fox/shape-side.txt"), (29.0, 51.0)),
    ..PLAIN
};

/// Where her rounds go by.
const PONDS: &[Pool] = &[pond(-14.0, -4.5), pond(14.0, -4.5), pond(0.0, 10.0)];
const fn pond(x: f32, y: f32) -> Pool {
    Pool { at: (x, y), half: (4.6, 4.6), ..POOL }
}

const HALF: f32 = 17.0;
/// Round them, her front ahead, always turning.
const LOPES: Step =
    Step { lasts: 360, moves: Move::Lope { speed: 1.2 }, does: &[], open: TAIL, warns: false, yields: true };
/// A line of light: through where they are.
const EYES: Step = Step { lasts: 155, moves: Move::Eye { ahead: 0, half: HALF }, warns: true, yields: false, ..LOPES };
/// Or where they will be: nobody goes round and round her room.
const LEADS: Step = Step { moves: Move::Eye { ahead: 200, half: HALF }, ..EYES };
const CUTS: Step = Step { lasts: 600, moves: Move::Dash { speed: 1.6, half: HALF }, ..LOPES };
/// Her fire goes on as she stops, to where they are then: no wall is a shelter.
const BREATHES: Step = Step { lasts: 190, moves: Move::Still, does: FLARE, yields: false, ..LOPES };
const FLARE: &[Timed] = &[Timed::first(Do::Aim { ahead: 0, apart: 0.0 }), FIRE];
const FLARES: Step = Step { does: &[Timed::first(Do::Aim { ahead: 155, apart: 0.0 }), FIRE], ..BREATHES };
const FIRE: Timed = Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: 155 });
const SPARK: Shot = Shot { color: 0, speed: 0.8, radius: 4.0, waits: 50, bounces: 0 };
/// Sparks from her tail, blue then green.
const SHAKES: Step = Step { lasts: 330, does: &[sparks(150, 0, 0), sparks(220, 1, 170)], warns: true, ..BREATHES };
const fn sparks(at: u64, color: usize, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Fan { count: 5, spread: 0.26, shot: Shot { color, ..SPARK }, ahead } }
}

/// On ice: her legs wide, straight on.
const SLIDES: Step = Step { lasts: 600, moves: Move::Still, does: &[], yields: false, ..LOPES };
const LIES: Step = Step { lasts: 470, open: ALL_OF_HER, ..SLIDES };
const SLIDING: f32 = 1.7;

/// Ice under her takes her straight to the wall, where she falls; as she gets up, her fire melts
/// all there is.
fn slips(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    match play.aside() {
        Some(0) => {
            let there = arena.run_on(play, 0, SLIDING, 0);
            arena.run_over(0, events);
            if there || tick + 1 >= play.until {
                arena.fall_over();
                arena.off_the_walls(0);
                play.begins(ASIDE + 1, tick, LIES.lasts);
            }
        }
        Some(_) => {
            if tick + 1 >= play.until {
                gets_up(arena);
                arena.turn_the_waters(false, |_| true);
            }
        }
        // What broke as she lay there ended it: up again.
        None if arena.has_its_other_shape() => {
            gets_up(arena);
            arena.turn_the_waters(false, |_| true);
        }
        None if play.step == usize::MAX => {}
        None => {
            let runs = AURORA_FOX.step(*play).is_some_and(|step| step.yields);
            let at = arena.point_of(0);
            if runs && arena.ice_at(at) == Some(true) {
                arena.keep_straight_on(play, 0);
                play.begins(ASIDE, tick, SLIDES.lasts);
            }
        }
    }
}

/// On her feet again: she is longer so, and lies by a wall.
fn gets_up(arena: &mut Arena) {
    arena.change_shape();
    arena.off_the_walls(0);
}
