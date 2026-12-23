// SPDX-License-Identifier: GPL-3.0-or-later
//! Ullikummi the Deaf, the giant of stone that never stops growing: his drawing
//! cut into parts, the columns that grow round him, and what he does.

use super::Role;
use super::drawing::{ALL, Blueprint, Cut, Piece, coming_later, faced, turned_side};
use crate::footprint::{Footprint, Side};
use crate::structure::{Rect, Structure};
use crate::tuning::{SHOT_LEVELS, ULLIKUMMI_COLUMN, ULLIKUMMI_RED, ULLIKUMMI_SEAM, VIOLET};

/// What he is doing, besides growing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// He raises his fists at tick `strikes`: to strike the ground where the
    /// player is, or to throw shards.
    Standing { strikes: u64, ground: bool },
    /// About to throw shards, at tick `at`.
    Warning { at: u64 },
}

/// His growth: what waves can hurt of him changes with time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Growth {
    /// Whether his new stones still burn: only then can they be hurt.
    pub(crate) burns: bool,
    /// The tick this changes at.
    pub(crate) changes: u64,
    /// The tick a column rises from the ground at.
    pub(crate) grows: u64,
    pub(crate) columns: [Column; COLUMNS],
    /// The ticks the two pieces of the blade fall at, once shown.
    pub(crate) blades: [Option<u64>; 2],
    /// How many volleys of shards he threw: blue, then green, in turn.
    pub(crate) volleys: usize,
}

impl Growth {
    /// As the fight begins: his stones burn at once.
    pub(crate) fn first() -> Self {
        Self { burns: false, changes: 0, grows: 0, columns: [Column::Under; COLUMNS], blades: [None; 2], volleys: 0 }
    }
}

/// A column round him.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Column {
    /// Not there yet, or broken: to grow again.
    Under,
    /// Shown on the ground, there at this tick.
    Rising(u64),
    /// Red, until this tick.
    Burning(u64),
    /// White: nothing breaks it.
    Hard,
}

/// His new stones, by name: a pair at a time, from his fists up, left then right.
pub(crate) const STONES: [[&str; 2]; 3] =
    [["left fist", "right fist"], ["left elbow", "right elbow"], ["left shoulder", "right shoulder"]];
/// The seam at his feet, where he can be cut.
pub(crate) const SEAM: &str = "seam";
/// The blade of the myth, in two pieces: exchangers, once his arms have fallen.
pub(crate) const BLADES: [&str; 2] = ["left blade", "right blade"];
pub(crate) const COLUMN: &str = "column";
/// How many columns can stand round him.
pub(crate) const COLUMNS: usize = 8;

/// His drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    // His new stones on the left, and the white ones each holds up.
    const LEFT: [(Rect, &[Rect]); 3] = [
        ((0, 86, 40, 109), &[(0, 47, 34, 109)]),
        ((0, 22, 15, 42), &[(0, 22, 40, 38), (0, 38, 33, 47)]),
        ((0, 0, 40, 16), &[(0, 0, 44, 22)]),
    ];
    const WIDE: usize = 120;
    let mirrored = |(left, top, right, bottom): Rect| (WIDE - right, top, WIDE - left, bottom);
    let mut pieces = vec![Piece::new(SEAM, 'v', ALL, Role::Core)];
    for (names, (stone, held)) in STONES.into_iter().zip(LEFT) {
        pieces.push(Piece::new(names[0], 'r', stone, Role::Limb));
        pieces.push(Piece::new(names[1], 'r', mirrored(stone), Role::Limb));
        for &rect in held {
            pieces.push(Piece::new(HELD[0], '#', rect, Role::Armor).hanging_on(names[0]));
            pieces.push(Piece::new(HELD[1], '#', mirrored(rect), Role::Armor).hanging_on(names[1]));
        }
    }
    pieces.push(Piece::new("body", '#', ALL, Role::Armor));
    let shape = include_str!("../../../../art/monsters/boss-ullikummi/shape.txt");
    let strength = |letter| if letter == 'r' { ULLIKUMMI_RED } else { ULLIKUMMI_SEAM };
    Blueprint { later: Some((SEAM, grown as _)), ..Blueprint::new(shape, pieces, strength) }
}

/// The white stones of an arm.
const HELD: [&str; 2] = ["left arm", "right arm"];

/// The two pieces of the blade on each side of his feet, and his columns, still
/// under the ground, anywhere.
fn grown(seam: (usize, usize), facing: Side) -> Vec<Cut> {
    let places = [((-76, -30, -68, 30), Side::Right), ((68, -30, 76, 30), Side::Left)];
    let blade = |(name, (place, works)): (&'static str, _)| {
        let place = faced(place, seam, facing);
        coming_later(name, Structure::exchanger(place, SHOT_LEVELS[2], VIOLET, turned_side(works, facing))).beside()
    };
    let columns = (0..COLUMNS).map(|_| coming_later(COLUMN, column(seam, true)).beside());
    BLADES.into_iter().zip(places).map(blade).chain(columns).collect()
}

/// A column with its middle there: red while it burns, else white. Six sides, as
/// those he is made of.
pub(crate) fn column((x, y): (usize, usize), burns: bool) -> Structure {
    let cells = (0..COLUMN_SIZE.1).flat_map(|row| {
        let cut = [5usize, 3, 1].get(row.min(COLUMN_SIZE.1 - 1 - row)).copied().unwrap_or(0);
        (cut..COLUMN_SIZE.0 - cut).map(move |column| (column, row))
    });
    let (shape, _) = Footprint::from_cells(cells).expect("a column has cells");
    let at = (x - COLUMN_SIZE.0 / 2, y - COLUMN_SIZE.1 / 2);
    if !burns {
        return Structure::scenery_shaped(at, shape);
    }
    let column = Structure::breakable_shaped(at, shape, SHOT_LEVELS[2]);
    let strength = column.strength().expect("it is breakable") * ULLIKUMMI_COLUMN;
    column.with_strength(strength)
}

/// The size of a column, in cells.
pub(crate) const COLUMN_SIZE: (usize, usize) = (13, 15);
