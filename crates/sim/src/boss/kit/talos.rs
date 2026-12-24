// SPDX-License-Identifier: GPL-3.0-or-later
//! Talos, level 15, the man of bronze who walks round Crete: too tall for the screen,
//! all one sees of him is two feet. One is in the air, a shadow, and comes down on the
//! player; the other bears his weight, its heel within reach.

use super::{ASIDE, Do, Ground, Move, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, rows as rows_of};

const LEFT_PLATE: &str = "left plate";
const RIGHT_PLATE: &str = "right plate";
/// The veins, by foot.
const VEINS: [&str; 2] = ["left vein", "right vein"];
const HEELS: &[&str] = &[LEFT_PLATE, RIGHT_PLATE, VEINS[0], VEINS[1]];

pub(crate) static TALOS: Recipe = Recipe {
    name: "TALOS",
    epithet: "strike the foot that bears him",
    blueprint: || {
        let pieces = vec![
            Piece::new(LEFT_PLATE, 'b', (0, 0, 64, 94), Role::Limb),
            Piece::new(RIGHT_PLATE, 'b', (64, 0, 128, 94), Role::Limb).of_body(1),
            Piece::new(VEINS[0], 'r', (0, 0, 64, 94), Role::Core),
            Piece::new(VEINS[1], 'r', (64, 0, 128, 94), Role::Core).of_body(1),
            // The nails that shut them.
            Piece::new("left nail", '#', (26, 12, 34, 16), Role::Armor).hanging_on(VEINS[0]),
            Piece::new("right nail", '#', (94, 12, 102, 16), Role::Armor).hanging_on(VEINS[1]).of_body(1),
            Piece::new("left foot", '#', (0, 0, 64, 94), Role::Armor),
            Piece::new("right foot", '#', ALL, Role::Armor).of_body(1),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-talos/shape.txt");
        let strength = |letter| if letter == 'b' { 30.0 } else { 22.0 };
        Blueprint { reads: with_veins, ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        // The plate over each heel, then what it hid.
        Stage { standing: 3, pace: 1.0, steps: &[RAISES, steps(HERE), RAISES, steps(AHEAD)] },
        Stage { standing: 2, pace: 1.1, steps: &[RAISES, steps(HERE), RAISES, steps(AHEAD)] },
        Stage { standing: 0, pace: 1.1, steps: &[HOPS, steps(HERE), HOPS, steps(AHEAD)] },
    ],
    aside: &[BEARS],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: true,
    rule: Some(changes_foot),
};

/// Under each plate, its vein: the plate keeps the rim of the heel.
const RIM: usize = 12;
/// Where the drawing of a vein goes on each foot, from the left.
const VEINS_AT: [usize; 2] = [12, 80];
fn with_veins(rows: &[&str]) -> Vec<String> {
    let vein = rows_of(include_str!("../../../../../art/monsters/boss-talos/shape-vein.txt"));
    let mut rows: Vec<Vec<u8>> = rows.iter().map(|r| r.as_bytes().to_vec()).collect();
    for (y, line) in vein.iter().enumerate().skip(RIM) {
        for left in VEINS_AT {
            let over = |(x, c): (usize, u8)| (c != b'.').then_some((left + x, c));
            for (x, c) in line.bytes().enumerate().filter_map(over) {
                rows[y][x] = c;
            }
        }
    }
    // What is left of the plate around it is bronze.
    for row in rows.iter_mut().skip(RIM) {
        row.iter_mut().filter(|c| **c == b'b').for_each(|c| *c = b'#');
    }
    rows.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
}

/// Hot bronze falls from the foot in the air, all round, a drop of it where they are
/// going: nobody goes round and round him.
const BRONZE: Shot = Shot { color: 2, speed: 0.6, radius: 4.5, waits: 72, bounces: 0 };
const fn drips(at: u64, ahead: u64) -> Timed {
    Timed { at, every: 0, does: Do::Ring { count: 8, shot: BRONZE, ahead } }
}

/// All his weight is on the other foot: the time to go to its heel.
const RAISES: Step = Step {
    lasts: 420,
    moves: Move::Still,
    does: &[Timed::first(Do::TakeOff), drips(200, 150)],
    open: HEELS,
    warns: false,
    yields: false,
};
const HOPS: Step = Step { lasts: 150, does: &[Timed::first(Do::TakeOff), drips(40, 150)], ..RAISES };
/// One foot drained, he drags it: the other comes back up after a while.
const BEARS: Step = Step { lasts: 330, does: &[], ..RAISES };

/// The time its shadow takes to come over where it comes down.
const FLIES: u64 = 204;
const fn steps(does: &'static [Timed]) -> Step {
    Step { lasts: FLIES + 2, moves: Move::Leap { by: FLIES - 6 }, does, open: HEELS, warns: false, yields: false }
}
const HERE: &[Timed] = &[aims(0), LANDS_ON, TOES, COMES_DOWN];
/// Where they are going, and the ground cracks all round.
const AHEAD: &[Timed] = &[aims(FLIES), LANDS_ON, TOES, CRACKS, COMES_DOWN];
/// Far enough from the walls to go round, and to dodge behind his heel.
const fn aims(ahead: u64) -> Timed {
    Timed::first(Do::Aim { ahead, apart: 78.0 })
}
const LANDS_ON: Timed = Timed::first(Do::Strike { ground: Ground::Sole { beyond: 4.0 }, after: FLIES });
const TOES: Timed = Timed::first(Do::Strike { ground: Ground::Prey { radius: 24.0 }, after: FLIES });
const CRACKS: Timed =
    Timed::first(Do::Strike { ground: Ground::Shock { inner: 62.0, outer: 92.0 }, after: FLIES + 150 });
const COMES_DOWN: Timed = Timed { at: FLIES, every: 0, does: Do::Land };

/// One foot, then the other; the drained one no longer rises, and the other one rests on
/// the ground before it does. `notes`: whether it has, and the step that comes then.
fn changes_foot(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let rises = TALOS.step(*play).is_some_and(|step| step.does.iter().any(|t| t.does == Do::TakeOff));
    if !rises || tick != play.from {
        return;
    }
    let other = 1 - play.body;
    if arena.stands(VEINS[other]) {
        play.body = other;
    } else if play.notes[0] == 0 {
        play.notes = [1, play.step as i32, 0, 0];
        (play.step, play.until) = (ASIDE, tick + BEARS.lasts);
    } else {
        // Every stage has the same number of steps, and rises at the same ones.
        play.step = play.notes[1] as usize;
        play.notes[0] = 0;
    }
}
