// SPDX-License-Identifier: GPL-3.0-or-later
//! The Hydra of Lerna, level 9: blue cuts a neck, red must close its stump, or two grow
//! in its place. Cutting them all at once is how one loses.

use super::{Move, Play, Recipe, Stage, Step};
use crate::arena::{Arena, Events, NeckAct};
use crate::boss::Role;
use crate::boss::drawing::{ALL, Blueprint, Piece, Spare, rows as rows_of};
use crate::structure::Rect;

/// Its necks, the three it starts with, then those that may come; their heads.
pub(crate) const NECKS: [&str; 5] = ["left neck", "middle neck", "right neck", "fourth neck", "fifth neck"];
const HEADS: [&str; 5] = ["left head", "middle head", "right head", "fourth head", "fifth head"];
/// The stumps, red, one for each place a neck grows from.
pub(crate) const STUMPS: [&str; 3] = ["left stump", "middle stump", "right stump"];
const ALL_OF_IT: &[&str] = &[NECKS[0], NECKS[1], NECKS[2], NECKS[3], NECKS[4], STUMPS[0], STUMPS[1], STUMPS[2]];

/// The drawing: the trunk, the stumps out of it, then each neck in two pieces, straight.
const WIDTH: usize = 117;
const PLACES: [usize; 3] = [20, 55, 90];
const STUMPS_AT: usize = 40;
const ROOTS_AT: usize = 70;
const ELBOWS_AT: usize = 118;
/// The joints, by neck: its root, its elbow, in rows.
const JOINTS: [f32; 2] = [72.0, 118.0];
/// From the root of a neck to its elbow, and to the tip of its nose, in cells.
pub(crate) const UPPER_AT: f32 = JOINTS[1] - JOINTS[0];
pub(crate) const REACH: f32 = 108.0;

/// The bodies of a neck: its lower half, then its upper one with its head. The trunk is
/// the first body.
pub(crate) const fn bodies_of(neck: usize) -> [usize; 2] {
    [1 + 2 * neck, 2 + 2 * neck]
}

pub(crate) static HYDRA: Recipe = Recipe {
    name: "THE HYDRA OF LERNA",
    epithet: "one color cuts, the other closes",
    blueprint: || {
        let mut pieces = Vec::new();
        for k in 0..3 {
            let (left, right) = (PLACES[k] - 15, PLACES[k] + 15);
            let lower: Rect = (left, ROOTS_AT, right, ELBOWS_AT);
            let upper: Rect = (left, ELBOWS_AT, right, usize::MAX);
            let [low, high] = bodies_of(k);
            pieces.push(Piece::new(NECKS[k], 'b', lower, Role::Limb).of_body(low));
            pieces.push(Piece::new(HEADS[k], '#', upper, Role::Armor).hanging_on(NECKS[k]).of_body(high));
            pieces.push(Piece::new(STUMPS[k], 'r', (left, STUMPS_AT, right, ROOTS_AT), Role::Core));
        }
        pieces.push(Piece::new("trunk", '#', ALL, Role::Armor));
        let shape = include_str!("../../../../../art/monsters/boss-hydra/shape.txt");
        let joint = |x: usize| JOINTS.map(|y| (x as f32, y));
        let middle = (WIDTH as f32 / 2.0, 22.0);
        let of_the_spares = PLACES[1];
        let pivots = PLACES.into_iter().chain([of_the_spares; 2]).flat_map(joint);
        Blueprint {
            reads: with_necks,
            // As the middle one, until they come.
            spares: [3, 4]
                .into_iter()
                .flat_map(|k| {
                    let name = [(NECKS[1], NECKS[k]), (HEADS[1], HEADS[k])];
                    [0, 1].map(|half| Spare { like: bodies_of(1)[half], body: bodies_of(k)[half], names: name })
                })
                .collect(),
            pivots: std::iter::once(middle).chain(pivots).collect(),
            ..Blueprint::new(shape, pieces, |letter| if letter == 'b' { 6.0 } else { 5.0 })
        }
    },
    stages: &[
        Stage { standing: 3, pace: 1.0, steps: &[SWAYS, AIMS, STRIKES] },
        Stage { standing: 2, pace: 1.1, steps: &[SWAYS, AIMS, STRIKES] },
        // Twice in a row.
        Stage { standing: 0, pace: 1.2, steps: &[SWAYS, AIMS, STRIKES, AIMS, STRIKES] },
    ],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: true,
    wants_room: true,
    rule: Some(moves),
};

const SWAYS: Step = Step { lasts: 290, moves: Move::Still, does: &[], open: ALL_OF_IT, warns: false, yields: false };
const AIMS: Step = Step { lasts: 190, ..SWAYS };
const STRIKES: Step = Step { lasts: 90, ..SWAYS };

/// The trunk, the stumps and the three first necks, their heads at the end.
fn with_necks(trunk: &[&str]) -> Vec<String> {
    let stump = rows_of(include_str!("../../../../../art/monsters/boss-hydra/shape-stump.txt"));
    let neck = rows_of(include_str!("../../../../../art/monsters/boss-hydra/shape-neck.txt"));
    let head = rows_of(include_str!("../../../../../art/monsters/boss-hydra/shape-head-thin.txt"));
    // The upper half ends in the head.
    const HEADS_AT: usize = 150;
    let mut all = vec![vec![b'.'; WIDTH]; HEADS_AT + head.len()];
    let mut lay = |piece: &[&str], (left, top): (usize, usize), rename: Option<u8>| {
        for (y, row) in piece.iter().enumerate() {
            for (x, c) in row.bytes().enumerate().filter(|&(_, c)| c != b'.') {
                all[top + y][left + x] = rename.filter(|_| c != b'o').unwrap_or(c);
            }
        }
    };
    lay(trunk, (0, 0), None);
    for x in PLACES {
        lay(&stump, (x - 15, STUMPS_AT), None);
        lay(&neck[2..ELBOWS_AT - ROOTS_AT + 2], (x - 8, ROOTS_AT), None);
        // Scales, not flesh: only the root of a neck is cut.
        lay(&neck[..HEADS_AT + 4 - ELBOWS_AT], (x - 8, ELBOWS_AT), Some(b'#'));
        lay(&head, (x - 14, HEADS_AT), None);
    }
    all.into_iter().map(|r| String::from_utf8(r).expect("a drawing in ASCII")).collect()
}

fn moves(arena: &mut Arena, play: &mut Play, tick: u64, _: &mut Events) {
    let act = match play.step {
        1 | 3 => NeckAct::Aims { lasts: play.until - play.from },
        2 | 4 => NeckAct::Strikes,
        _ => NeckAct::Sways,
    };
    arena.move_necks(act, tick == play.from, play);
}
