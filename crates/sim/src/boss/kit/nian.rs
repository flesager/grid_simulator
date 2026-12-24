// SPDX-License-Identifier: GPL-3.0-or-later
//! Nian, level 13, the beast of the New Year: it always faces the player, and
//! leaps on them. Red does not hurt it, it frightens it: it turns its back and
//! runs, its tail and its back within reach.

use super::{ASIDE, Do, Ground, Move, Play, Recipe, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};

const TAIL: &str = "tail";
const BACK: &str = "back";
const HIDE: &[&str] = &[TAIL, BACK];

pub(crate) static NIAN: Recipe = Recipe {
    name: "NIAN",
    epithet: "it fears red, and noise",
    blueprint: || {
        let pieces = vec![
            Piece::new(TAIL, 'b', ALL, Role::Limb),
            Piece::new(BACK, 'g', ALL, Role::Core),
            Piece::new("body", '#', ALL, Role::Armor),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-nian/shape.txt");
        Blueprint::new(shape, pieces, |_| 40.0)
    },
    stages: &[
        Stage {
            standing: 2,
            pace: 1.0,
            steps: &[PROWLS, CROUCHES, leaps(0), LANDED, PROWLS, CROUCHES, leaps(FLIES), LANDED],
        },
        // Twice in a row.
        Stage { standing: 0, pace: 1.1, steps: &[PROWLS, CROUCHES, leaps(0), HARDLY, leaps(FLIES), LANDED] },
    ],
    aside: &[BOLTS],
    flees: true,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: true,
    rule: Some(fears_red),
};

const PROWLS: Step = Step {
    lasts: 230,
    moves: Move::Prowl { speed: 0.55, far: 95.0 },
    does: &[],
    open: HIDE,
    warns: false,
    yields: true,
};
const CROUCHES: Step =
    Step { lasts: 144, moves: Move::Prowl { speed: 0.0, far: 95.0 }, does: &[], open: HIDE, warns: true, yields: true };

/// In the air for 1 s, over where it comes down: where the player was, or was
/// going.
const FLIES: u64 = 198;
const fn leaps(ahead: u64) -> Step {
    let does = if ahead == 0 { HERE } else { AHEAD };
    Step { lasts: FLIES + 2, moves: Move::Leap { by: FLIES - 6 }, does, open: &[], warns: false, yields: false }
}
const HERE: &[Timed] = &[aims(0), RISES, LANDS_ON, CLAWS, COMES_DOWN];
/// Where they are going, and the ground shakes all round a moment after.
const AHEAD: &[Timed] = &[aims(FLIES), RISES, LANDS_ON, CLAWS, SHAKES, COMES_DOWN];
const fn aims(ahead: u64) -> Timed {
    Timed::first(Do::Aim { ahead, apart: 0.0 })
}
const RISES: Timed = Timed::first(Do::TakeOff);
const LANDS_ON: Timed = Timed::first(Do::Strike { ground: Ground::Aimed { radius: 48.0 }, after: FLIES });
const CLAWS: Timed = Timed::first(Do::Strike { ground: Ground::Prey { radius: 26.0 }, after: FLIES });
const SHAKES: Timed =
    Timed { at: FLIES, every: 0, does: Do::Strike { ground: Ground::Shock { inner: 54.0, outer: 104.0 }, after: 150 } };
const COMES_DOWN: Timed = Timed { at: FLIES, every: 0, does: Do::Land };
const LANDED: Step = Step { lasts: 180, moves: Move::Still, does: &[], open: HIDE, warns: false, yields: false };
const HARDLY: Step = Step { lasts: 40, ..LANDED };
const BOLTS: Step =
    Step { lasts: 400, moves: Move::Bolt { speed: 0.9 }, does: &[], open: HIDE, warns: false, yields: false };

/// Red, felt at so many places round it, makes it run while it is on its feet.
const FELT: usize = 4;
/// Three times within so many ticks, and it is used to it for as long (10 s).
const USED_TO_IT: i32 = 1800;

/// `notes`: how many times it was frightened lately, the tick of the first one, and
/// the one until which it fears nothing.
fn fears_red(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let now = tick as i32;
    if now - play.notes[1] > USED_TO_IT {
        play.notes[0] = 0;
    }
    let on_its_feet = NIAN.step(*play).is_some_and(|step| step.yields);
    if !tick.is_multiple_of(6) || !on_its_feet || now < play.notes[2] || arena.feels(54.0..=78.0) < FELT {
        return;
    }
    if play.notes[0] == 0 {
        play.notes[1] = now;
    }
    play.notes[0] += 1;
    if play.notes[0] >= 3 {
        play.notes = [0, 0, now + USED_TO_IT, 0];
    }
    (play.step, play.from, play.until) = (ASIDE, tick, tick + BOLTS.lasts);
}

/// Whether this is Nian, and red does nothing to it for now.
pub(crate) fn is_used_to_it(recipe: &Recipe, play: &Play, tick: u64) -> bool {
    *recipe == NIAN && (tick as i32) < play.notes[2]
}
