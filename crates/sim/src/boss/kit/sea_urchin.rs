// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sea Urchin, level 23: all spines, that reflect. It shoots those toward the player, then
//! all of them, and is bare there until they grow again. Its shell broken, only its mouth is
//! left, and still bites.

use super::{Do, Move, NO_SHELTER, PLAIN, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const SHELL: &str = "shell";
const MOUTH: &str = "mouth";
const SPINES: &str = "spines";
const OPEN: &[&str] = &[SHELL, MOUTH];

pub(crate) static SEA_URCHIN: Recipe = Recipe {
    name: "THE SEA URCHIN",
    epithet: "all spines, until it shoots them",
    blueprint: || {
        let pieces = vec![
            Piece::new(SHELL, 'g', ALL, Role::Limb),
            Piece::new(MOUTH, 'b', ALL, Role::Core),
            // Twelve tufts, that do not touch one another.
            Piece::new(SPINES, '#', ALL, Role::Armor).apart().hanging_on(SHELL),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-sea-urchin/shape.txt");
        Blueprint::new(shape, pieces, |letter| if letter == 'g' { 13.0 } else { 36.0 })
    },
    stages: &[
        Stage {
            standing: 2,
            pace: 1.0,
            steps: &[
                LEANS,
                ROLLS,
                BRISTLES,
                SHOOTS_SOME,
                GROWS,
                ROLLS,
                BRISTLES,
                SHOOTS_SOME,
                GROWS,
                ROLLS,
                BRISTLES,
                SHOOTS_ALL,
                GROWS,
                ROLLS,
                BRISTLES,
                SHOOTS_ALL,
                // The next one settles its way.
                Step { moves: Move::Still, ..GROWS },
            ],
        },
        Stage { standing: 0, pace: 1.0, steps: &[Step { lasts: 90, ..LEANS }, CHASES, GASPS] },
    ],
    rule: Some(rolls_over),
    room: NO_SHELTER,
    ..PLAIN
};

/// To where they will be, a turn for each length of its rim.
const ROLLS: Step =
    Step { lasts: 260, moves: Move::Roll { speed: 0.85 }, does: &[], open: OPEN, warns: false, yields: false };
/// Its spines stand on end.
const BRISTLES: Step = Step { lasts: 150, moves: Move::Still, does: &[], open: OPEN, warns: true, yields: false };
/// The four tufts toward the player, a third of it; then that side is bare.
const SHOOTS_SOME: Step = Step { lasts: 420, does: &[sheds(4)], warns: false, ..BRISTLES };
const SHOOTS_ALL: Step = Step { lasts: 540, does: &[sheds(12)], ..SHOOTS_SOME };
const fn sheds(count: usize) -> Timed {
    Timed::first(Do::Shed { name: SPINES, count })
}
/// They come back at the end of it: one sees them grow.
const GROWS: Step =
    Step { lasts: 150, does: &[Timed { at: 110, every: 0, does: Do::Regrow { name: SPINES } }], ..LEANS };
/// Where it will roll is settled by then.
const LEANS: Step = Step { lasts: 110, moves: Move::Settle { ahead: 90 }, ..BRISTLES };

const BUBBLE: Shot = Shot { color: 0, speed: 0.5, radius: 4.5, waits: 60, bounces: 0 };
const CHASES: Step = Step { lasts: 300, moves: Move::Roll { speed: 1.0 }, ..ROLLS };
const GASPS: Step = Step {
    lasts: 300,
    does: &[Timed { at: 40, every: 0, does: Do::Ring { count: 8, shot: BUBBLE, ahead: 120 } }],
    warns: false,
    ..BRISTLES
};

/// Whoever is in the way as it rolls is pricked.
fn rolls_over(arena: &mut Arena, play: &mut Play, _: u64, events: &mut Events) {
    let rolls = SEA_URCHIN.step(*play).is_some_and(|step| matches!(step.moves, Move::Roll { .. }));
    if rolls && arena.is_touched(2.0) {
        arena.trample_the_player(events);
    }
}
