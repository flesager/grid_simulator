// SPDX-License-Identifier: GPL-3.0-or-later
//! Arachne, level 29: she walks on her net, from mesh to mesh, and nothing hurts her there. Two
//! of the four knots under her broken, she falls on her back, her belly bare for a while. Half
//! worn, she mends her net twice as fast.

use super::{ASIDE, Do, Ground, Move, NO_SHELTER, PLAIN, Play, Recipe, RoomOf, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece};
use crate::footprint::Side;

const BELLY: &str = "belly";

/// Her belly, then all the rest: the same two parts in both her drawings.
fn pieces() -> Vec<Piece> {
    vec![Piece::new(BELLY, 'r', ALL, Role::Core), Piece::new("body", '#', ALL, Role::Armor)]
}

pub(crate) static ARACHNE: Recipe = Recipe {
    name: "ARACHNE",
    epithet: "she went on weaving",
    blueprint: || {
        let shape = include_str!("../../../../../art/monsters/boss-arachne/shape.txt");
        Blueprint { pivots: vec![(53.0, 61.0)], ..Blueprint::new(shape, pieces(), |_| 15.0) }
    },
    second: Some(&ON_HER_BACK),
    stages: &[Stage { standing: 0, pace: 1.0, steps: &[STANDS, AIMS, HOPS] }],
    aside: &[LIES, GETS_UP],
    drawn: Some(Side::Bottom),
    room: RoomOf { larger: true, net: true, ..NO_SHELTER },
    rule: Some(holds_by_her_knots),
    ..PLAIN
};

/// Only a drawing: the middle of her body is at the same place in both.
static ON_HER_BACK: Recipe = Recipe {
    name: "ARACHNE, FALLEN",
    blueprint: || {
        let shape = include_str!("../../../../../art/monsters/boss-arachne/shape-back.txt");
        Blueprint { pivots: vec![(33.0, 60.0)], ..Blueprint::new(shape, pieces(), |_| 15.0) }
    },
    drawn: Some(Side::Bottom),
    ..PLAIN
};

/// A tangle of thread.
const TANGLE: Shot = Shot { color: 0, speed: 0.6, radius: 5.0, waits: 50, bounces: 0 };
const STANDS: Step = Step {
    lasts: 420,
    moves: Move::Still,
    does: &[
        Timed { at: 90, every: 190, does: Do::Fan { count: 3, spread: 0.32, shot: TANGLE, ahead: 140 } },
        // Nobody stays between her legs, nor right by her, where her threads do not go.
        Timed { at: 200, every: 0, does: Do::Strike { ground: Ground::Under { radius: 88.0 }, after: 150 } },
    ],
    open: &[],
    warns: false,
    yields: true,
};
/// Where she will come down shows.
const AIMS: Step =
    Step { lasts: 130, moves: Move::AimAtAMesh { radius: 60.0, after: 184 }, does: &[], warns: true, ..STANDS };
const HOPS: Step = Step { lasts: 56, moves: Move::HopToTheMesh, does: &[], yields: false, ..STANDS };
/// On her back, 3.5 s; then on her feet again.
const LIES: Step = Step { lasts: 630, moves: Move::Still, does: &[], open: &[BELLY], warns: false, yields: false };
const GETS_UP: Step = Step { lasts: 90, open: &[], warns: true, ..LIES };

/// How long a knot stays broken, at first and once she is half worn.
const MENDS_AFTER: u64 = 2700;
const MENDS_SOONER: u64 = 1300;

fn holds_by_her_knots(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let worn = arena.wear_of(BELLY);
    arena.mind_the_net(tick, if worn < 0.5 { MENDS_AFTER } else { MENDS_SOONER });
    let yields = ARACHNE.step(*play).is_some_and(|step| step.yields);
    if yields && arena.knots_gone_under() >= 2 {
        arena.change_shape_back_to_the_player();
        arena.call_off_the_strikes();
        (play.step, play.from, play.until) = (ASIDE, tick, tick + LIES.lasts);
    } else if play.step == ASIDE && tick + 1 >= play.until {
        (play.step, play.from, play.until) = (ASIDE + 1, tick, tick + GETS_UP.lasts);
    } else if play.step == ASIDE + 1 && tick + 1 >= play.until {
        // On her feet, and she holds on to the knots there.
        arena.stand_up();
        arena.mend_the_knots_under();
    }
}
