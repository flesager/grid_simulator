// SPDX-License-Identifier: GPL-3.0-or-later
//! The Night Train, level 5: it runs on rails that light up before it. Only its last
//! carriage can be broken: one fights it from the tail to the engine, that ends up
//! running backward, its firebox first.

use super::{Do, Move, Play, Recipe, Shot, Stage, Step, Timed};
use crate::arena::{Arena, Events};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, rows as rows_of};
use crate::structure::Rect;

/// What breaks, from the tail; the engine is the first body, the tail the last.
const TAIL: &str = "tail";
const SECOND: &str = "second carriage";
const THIRD: &str = "third carriage";
const FIREBOX: &str = "firebox";
const ALL_OF_IT: &[&str] = &[TAIL, SECOND, THIRD, FIREBOX];

/// The rows each piece starts at, from the tail, the engine last and downward.
const CARRIAGES_AT: [usize; 3] = [0, 52, 104];
const ENGINE_AT: usize = 156;
const WIDTH: usize = 32;
/// How fast it runs, by stage, in cells per tick.
const SPEEDS: [f32; 4] = [0.65, 0.72, 0.78, 0.72];

pub(crate) static NIGHT_TRAIN: Recipe = Recipe {
    name: "THE NIGHT TRAIN",
    epithet: "from the tail to the engine",
    blueprint: || {
        let of = |k: usize| -> Rect { (0, CARRIAGES_AT[k], WIDTH, CARRIAGES_AT[k] + 48) };
        let carriage = |k: usize, name: &'static str, roof: &'static str, letter: char| {
            [
                Piece::new(name, letter, of(k), Role::Limb).of_body(3 - k),
                Piece::new(roof, '#', of(k), Role::Armor).hanging_on(name).of_body(3 - k),
            ]
        };
        let mut pieces = Vec::new();
        pieces.extend(carriage(0, TAIL, "tail gangways", 'b'));
        pieces.extend(carriage(1, SECOND, "second gangways", 'r'));
        pieces.extend(carriage(2, THIRD, "third gangways", 'g'));
        pieces.push(Piece::new(FIREBOX, 'r', (0, ENGINE_AT, WIDTH, ENGINE_AT + 68), Role::Core));
        pieces.push(Piece::new("engine", '#', ALL, Role::Armor));
        let shape = include_str!("../../../../../art/monsters/boss-night-train/shape.txt");
        Blueprint { reads: coupled, ..Blueprint::new(shape, pieces, |_| 10.0) }
    },
    stages: &[
        Stage { standing: 4, pace: 1.0, steps: &[RUNS, STOPS] },
        Stage { standing: 3, pace: 1.0, steps: &[RUNS, STOPS] },
        Stage { standing: 2, pace: 1.0, steps: &[RUNS, STOPS] },
        // The engine alone, backward.
        Stage { standing: 0, pace: 1.0, steps: &[RUNS, STOPS] },
    ],
    aside: &[],
    flees: false,
    lamps: false,
    chain: true,
    bursts: false,
    necks: false,
    wants_room: true,
    rule: Some(runs),
};

/// Sparks from its chimney, and cinders from the stove of its first carriage, for who
/// stays by the walls, where no rail goes, or by its engine: at them, then where they are
/// going.
const SPARK: Shot = Shot { color: 0, speed: 0.7, radius: 4.0, waits: 64, bounces: 0 };
const fn sparks(from: &'static str, at: u64, ahead: u64) -> Timed {
    Timed { at, every: 400, does: Do::Shoot { from, shot: SPARK, ahead } }
}
const RUNS: Step = Step {
    lasts: 1300,
    moves: Move::Still,
    does: &[sparks("engine", 100, 0), sparks("third gangways", 300, 130)],
    open: ALL_OF_IT,
    warns: false,
    yields: false,
};
/// As in a station: the time to fire.
const STOPS: Step = Step { lasts: 540, does: &[], ..RUNS };

/// The engine and its carriages in one drawing, one behind the other.
fn coupled(engine: &[&str]) -> Vec<String> {
    let carriage = rows_of(include_str!("../../../../../art/monsters/boss-night-train/shape-carriage.txt"));
    let mut all = vec![".".repeat(WIDTH); ENGINE_AT + engine.len()];
    for (at, letter) in CARRIAGES_AT.into_iter().zip(["b", "r", "g"]) {
        for (y, row) in carriage.iter().enumerate() {
            all[at + y] = format!("...{}...", row.replace('b', letter));
        }
    }
    for (y, row) in engine.iter().enumerate() {
        all[ENGINE_AT + y] = (*row).to_owned();
    }
    all
}

/// It follows its rails; in a station, it does not.
fn runs(arena: &mut Arena, play: &mut Play, _: u64, events: &mut Events) {
    if play.step == 0 {
        arena.run_on_rails(SPEEDS[play.stage], play.stage + 1 == SPEEDS.len(), events);
    }
}
