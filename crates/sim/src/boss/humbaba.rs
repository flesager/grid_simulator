// SPDX-License-Identifier: GPL-3.0-or-later
//! Humbaba of the seven radiances, the guardian of the cedar forest: his
//! drawing cut into parts, the three trunks that serve the player, and what he
//! does.

use super::Role;
use super::drawing::{ALL, Blueprint, Cut, Piece, coming_later, faced, next};
use crate::footprint::Side;
use crate::structure::{Rect, Structure};
use crate::tuning::{HUMBABA_BLUE, HUMBABA_GREEN, HUMBABA_RED, HUMBABA_VIOLET, SHOT_LEVELS, VIOLET};

/// What he is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// He breathes in from tick `roars`, and claws at `claws`, once.
    Watching { roars: u64, claws: Option<u64> },
    /// About to roar, at tick `at`.
    Warning { at: u64 },
    /// His jaw is down until then.
    Roaring { until: u64 },
}

/// His radiances, by name: a pair of each color of the cannons, left then right,
/// in the order they light up; then the last one, over his head, violet.
pub(crate) const PAIRS: [[&str; 2]; 3] = [
    ["left blue radiance", "right blue radiance"],
    ["left green radiance", "right green radiance"],
    ["left red radiance", "right red radiance"],
];
pub(crate) const CROWN: &str = "violet radiance";
pub(crate) const MOUTH: &str = "mouth";
/// His lower jaw: broken while his mouth is open.
pub(crate) const JAW: &str = "jaw";
pub(crate) const HEAD: &str = "head";
/// The trunks of his last radiances once fallen, exchangers, and the radiance
/// each was. They are not there at first: broken, as if they had fallen (see
/// `bakunawa::FULL_MOON`).
pub(crate) const TRUNKS: [(&str, &str); 3] =
    [("left trunk", PAIRS[2][0]), ("right trunk", PAIRS[2][1]), ("middle trunk", CROWN)];
/// Where each falls, from the middle of the violet radiance, he facing down
/// (left, top, right, bottom), and the side it works on: the red ones beside
/// him, the violet one before him, all turned to him.
const PLACES: [((i64, i64, i64, i64), Side); 3] =
    [((-76, 2, -68, 62), Side::Right), ((68, 2, 76, 62), Side::Left), ((-30, 127, 30, 135), Side::Top)];

/// His drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    const LEFT: Rect = (0, 0, 59, usize::MAX);
    const RIGHT: Rect = (59, 0, usize::MAX, usize::MAX);
    let mut pieces = vec![
        Piece::new(CROWN, 'v', (0, 0, usize::MAX, 40), Role::Limb),
        Piece::new(MOUTH, 'v', ALL, Role::Core),
        Piece::new(JAW, '#', (40, 79, 78, 95), Role::Armor),
        Piece::new(HEAD, '#', ALL, Role::Armor),
    ];
    for (names, letter) in PAIRS.into_iter().zip(['b', 'g', 'r']) {
        pieces.push(Piece::new(names[0], letter, LEFT, Role::Limb));
        pieces.push(Piece::new(names[1], letter, RIGHT, Role::Limb));
    }
    let shape = include_str!("../../../../art/monsters/boss-houmbaba/shape.txt");
    let strength = |letter| match letter {
        'b' => HUMBABA_BLUE,
        'g' => HUMBABA_GREEN,
        'r' => HUMBABA_RED,
        _ => HUMBABA_VIOLET,
    };
    Blueprint { later: Some((CROWN, trunks as _)), ..Blueprint::new(shape, pieces, strength) }
}

/// The trunks, round him.
fn trunks(crown: (usize, usize), facing: Side) -> Vec<Cut> {
    let fallen = |((name, _), (place, works)): ((&'static str, &str), _)| {
        let place = faced(place, crown, facing);
        coming_later(name, Structure::exchanger(place, SHOT_LEVELS[2], VIOLET, turned_side(works, facing))).beside()
    };
    TRUNKS.into_iter().zip(PLACES).map(fallen).collect()
}

/// Where a side of the drawing is once he faces that way.
fn turned_side(side: Side, facing: Side) -> Side {
    // As many quarters of a turn as from the front of the drawing to his.
    let mut turned = (side, Side::Bottom);
    while turned.1 != facing {
        turned = (next(turned.0), next(turned.1));
    }
    turned.0
}
