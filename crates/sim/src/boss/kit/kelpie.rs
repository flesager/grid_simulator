// SPDX-License-Identifier: GPL-3.0-or-later
//! The Kelpie, level 22, seen from its side: it gallops through the player. Whoever touches it
//! is stuck to its back, and carried off to one of its pools; from there, the knot of its
//! bridle is right under them. The bridle broken, it holds nobody any more, but tramples them.

use super::{ASIDE, Do, Goal, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;

const KNOT: &str = "knot";
const BACK: &str = "back";
const OPEN: &[&str] = &[KNOT, BACK];
/// Its head is away from who stands before it: the knot is for its rider, or for who goes round.
const RUNS: &[&str] = &[BACK];

pub(crate) static KELPIE: Recipe = Recipe {
    name: "THE KELPIE",
    epithet: "do not touch its mane",
    blueprint: || {
        let pieces = vec![
            Piece::new(KNOT, 'b', ALL, Role::Limb),
            Piece::new(BACK, 'g', ALL, Role::Core),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-kelpie/shape.txt");
        let strength = |letter| if letter == 'b' { 10.0 } else { 18.0 };
        Blueprint { pivots: vec![(45.0, 55.0)], ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 2, pace: 1.0, steps: &[PAWS, GALLOPS, BREATHES, PAWS, GALLOPS, TURNS, GALLOPS, BREATHES] },
        // No bridle any more: faster, and it shakes its mane at each end.
        Stage { standing: 0, pace: 1.2, steps: &[PAWS, GALLOPS, SHAKES, TURNS, GALLOPS, BREATHES] },
    ],
    // With someone on its back: to the nearer end, then to the pool of the other one.
    aside: &[carries(Goal::NearEnd), carries(Goal::FarPool)],
    drawn: Some(Side::Left),
    rule: Some(carries_off),
    room: RoomOf { pools: true, ..NO_SHELTER },
    ..PLAIN
};

/// It faces them, one hoof on the ground.
const PAWS: Step = Step { lasts: 150, moves: Move::Rear, does: &[], open: RUNS, warns: true, yields: false };
/// At the end of its room, back again at once.
const TURNS: Step = Step { lasts: 110, ..PAWS };
/// So fast that one steps aside before it comes, not once it is there.
const GALLOPS: Step = Step {
    lasts: 600,
    moves: Move::Gallop { to: Goal::Through, speed: 1.5 },
    does: &[],
    open: RUNS,
    warns: false,
    yields: false,
};
const DROP: Shot = Shot { color: 0, speed: 0.55, radius: 4.0, waits: 60, bounces: 0 };
/// The time to go round behind it.
const BREATHES: Step = Step {
    lasts: 360,
    moves: Move::Still,
    does: &[Timed { at: 120, every: 0, does: Do::Fan { count: 3, spread: 0.35, shot: DROP, ahead: 150 } }],
    open: OPEN,
    warns: false,
    yields: false,
};
const SHAKES: Step =
    Step { lasts: 170, does: &[Timed::first(Do::Ring { count: 9, shot: DROP, ahead: 120 })], ..BREATHES };
const fn carries(to: Goal) -> Step {
    Step { lasts: 900, moves: Move::Gallop { to, speed: 0.5 }, does: &[], open: OPEN, warns: false, yields: false }
}

/// Where the rider sits, from the point it turns round, as it goes left, in cells.
const SEAT: (f32, f32) = (5.0, -51.0);
/// How near one touches it; how long it holds nobody after it let someone go.
const TOUCHES: f32 = 3.0;
const LETS_BE: i32 = 420;

/// `notes`: the tick it can take someone again at.
fn carries_off(arena: &mut Arena, play: &mut Play, tick: u64, events: &mut Events) {
    let (bridled, carries) = (arena.stands(KNOT), (ASIDE..usize::MAX).contains(&play.step));
    if carries {
        let there = tick + 1 >= play.until;
        if bridled && !there {
            arena.hold_the_player_on(0, SEAT);
        } else if bridled && play.step == ASIDE {
            arena.hold_the_player_on(0, SEAT);
            (play.step, play.from, play.until) = (ASIDE + 1, tick, tick + 900);
        } else {
            // In the water, or free.
            if bridled {
                arena.drown_the_player(events);
            }
            play.notes[0] = tick as i32 + LETS_BE;
            // It breathes, and one has time to get away.
            let steps = KELPIE.stages[play.stage].steps;
            let breathes = steps.iter().position(|s| s.lasts == BREATHES.lasts).unwrap_or(0);
            (play.step, play.from, play.until) = (breathes, tick, tick + BREATHES.lasts);
        }
        return;
    }
    if play.step == usize::MAX || !arena.is_touched(TOUCHES) {
        return;
    }
    let runs = KELPIE.step(*play).is_some_and(|step| matches!(step.moves, Move::Gallop { .. }));
    if !bridled {
        if runs {
            arena.trample_the_player(events);
        }
    } else if tick as i32 >= play.notes[0] {
        (play.step, play.from, play.until) = (ASIDE, tick, tick + 900);
        arena.hold_the_player_on(0, SEAT);
    }
}
