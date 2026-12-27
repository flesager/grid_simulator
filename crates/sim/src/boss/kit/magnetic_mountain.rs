// SPDX-License-Identifier: GPL-3.0-or-later
//! The Magnetic Mountain, level 36: the black rock that old maps put at the pole, and that draws
//! the nails out of ships. Its two halves want each other: with one between them, they line up,
//! rush, and stick. Then all their nails run to the seam, and their veins are bare.

use super::{Do, Ground, Move, NO_SHELTER, PLAIN, Recipe, Shot, Stage, Step, Timed};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Canvas, Piece, rows as rows_of};
use crate::footprint::Side;
use crate::structure::Rect;

const BLUE: &str = "blue vein";
const RED: &str = "red vein";
const LODES: [&str; 4] = ["left lode", "right lode", "left red lode", "right red lode"];
const VEINS: &[&str] = &[BLUE, RED];
const ALL_OF_IT: &[&str] = &[BLUE, RED, LODES[0], LODES[1], LODES[2], LODES[3]];

/// The middle of the first half, and that of the second, on the drawing of both.
const MIDDLES: [(f32, f32); 2] = [(31.5, 21.0), (31.5, 63.0)];
/// Where the seam is on it, and the middle across.
const SEAM: usize = 42;
const MIDDLE: usize = 32;
/// The tooth of the first, in the hollow of the second.
const TOOTH: Rect = (22, SEAM, 42, SEAM + 9);
const HIGH: usize = 84;

pub(crate) static MAGNETIC_MOUNTAIN: Recipe = Recipe {
    name: "THE MAGNETIC MOUNTAIN",
    epithet: "its two halves want each other",
    blueprint: || {
        let above = |x0, x1| (x0, 0, x1, SEAM);
        let pieces = vec![
            Piece::new(BLUE, 'b', ALL, Role::Core),
            Piece::new(RED, 'r', ALL, Role::Core).of_body(1),
            Piece::new(LODES[0], 'g', above(0, MIDDLE), Role::Core),
            Piece::new(LODES[1], 'g', above(MIDDLE, 64), Role::Core),
            Piece::new(LODES[2], 'g', (0, SEAM, MIDDLE, HIGH), Role::Core).of_body(1),
            Piece::new(LODES[3], 'g', ALL, Role::Core).of_body(1),
            Piece::new("blue half", '#', above(0, 64), Role::Armor),
            Piece::new("blue half", '#', TOOTH, Role::Armor),
            Piece::new("red half", '#', ALL, Role::Armor).of_body(1),
        ];
        let shape = include_str!("../../../../../art/monsters/boss-magnetic-mountain/shape-stuck.txt");
        let strength = |letter| if letter == 'g' { 7.0 } else { 9.0 };
        Blueprint { reads: stuck, pivots: MIDDLES.into(), ..Blueprint::new(shape, pieces, strength) }
    },
    stages: &[
        Stage { standing: 6, pace: 1.0, steps: &[PARTS, NAILS, LINES_UP, HUMS, RUSHES, STUCK] },
        // Twice in a row, the second time crosswise.
        Stage {
            standing: 5,
            pace: 1.1,
            steps: &[PARTS, NAILS, LINES_UP, HUMS, RUSHES, STUCK, PARTS, CROSSES, HUMS, RUSHES, STUCK],
        },
        // The seam itself: they let go sooner.
        Stage { standing: 0, pace: 1.15, steps: &[PARTS, NAILS, CROSSES, HUMS, RUSHES, SPLITS] },
    ],
    drawn: Some(Side::Bottom),
    room: NO_SHELTER,
    ..PLAIN
};

/// The second half under the first, turned right round.
fn stuck(first: &[&str]) -> Vec<String> {
    let mut both = Canvas::new((first[0].len(), HIGH));
    both.lay(first, (0, 0), (0, 0));
    let second = rows_of(include_str!("../../../../../art/monsters/boss-magnetic-mountain/shape-red-stuck.txt"));
    let last = (second[0].len() - 1, HIGH - 1);
    both.lay_turned(&second, (0, 0), last, |(x, y)| (-x, -y));
    both.rows()
}

const LINES_UP: Step = Step {
    lasts: 360,
    moves: Move::LineUp { speed: 0.7, across: false },
    does: &[],
    open: &[],
    warns: false,
    yields: false,
};
const CROSSES: Step = Step { moves: Move::LineUp { speed: 0.9, across: true }, ..LINES_UP };
const HALF: f32 = 33.0;
/// The line between them shines: the time to leave.
const HUMS: Step = Step { lasts: 165, moves: Move::Hum { half: HALF }, warns: true, ..LINES_UP };
const RUSHES: Step = Step { lasts: 400, moves: Move::Meet { speed: 1.7, half: HALF }, ..LINES_UP };
const STUCK: Step = Step { lasts: 640, moves: Move::Still, open: VEINS, ..LINES_UP };
const SPLITS: Step = Step { lasts: 560, open: ALL_OF_IT, ..STUCK };
const PARTS: Step = Step { lasts: 90, moves: Move::Part { speed: 0.6 }, ..LINES_UP };

const NAIL: Shot = Shot { color: 1, speed: 0.9, radius: 3.5, waits: 60, bounces: 0 };
/// From one half, then from the other.
const NAILS: Step = Step {
    lasts: 380,
    moves: Move::Still,
    does: &[AIMS, FILINGS, of_a_half(0, 40), of_a_half(1, 100), of_a_half(0, 220), of_a_half(1, 280)],
    warns: true,
    ..LINES_UP
};
/// Filings spring up where they are: no corner is a shelter.
const AIMS: Timed = Timed::first(Do::Aim { ahead: 0, apart: 0.0 });
const FILINGS: Timed =
    Timed { at: 30, every: 0, does: Do::Strike { ground: Ground::Prey { radius: 22.0 }, after: 160 } };
const fn of_a_half(body: usize, at: u64) -> Timed {
    Timed { at, every: 0, does: Do::RingOf { body, count: 8, shot: NAIL, ahead: 60 } }
}
