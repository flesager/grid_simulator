// SPDX-License-Identifier: GPL-3.0-or-later
//! The Sampo, the mill that no one stops: its drawing cut into parts, and what
//! it does.

use super::Role;
use super::drawing::{ALL, Blueprint, Piece, filled};
use crate::tuning::{SAMPO_FLOUR, SAMPO_MONEY, SAMPO_SALT};

/// What the mill is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    /// This stone grinds, by its number among `STONES`, until tick `until`; it
    /// throws what it grinds next at tick `throws`.
    Grinding { stone: usize, until: u64, throws: u64 },
    /// This one is next, from tick `at`: it shows. None grinds meanwhile.
    Changing { stone: usize, at: u64 },
}

/// Its millstones, by name, in the order they grind: blue, green, red.
pub(crate) const STONES: [&str; 3] = ["salt", "flour", "money"];

/// Its drawing, and what its cells are for.
pub(super) fn blueprint() -> Blueprint {
    let [salt, flour, money] = STONES;
    let pieces = vec![
        // All three to break.
        Piece::new(salt, 'b', ALL, Role::Core),
        Piece::new(flour, 'g', ALL, Role::Core),
        Piece::new(money, 'r', ALL, Role::Core),
        Piece::new("roots", '#', ALL, Role::Armor),
    ];
    let shape = include_str!("../../../../art/monsters/boss-sampo/shape.txt");
    let strength = |letter| match letter {
        'b' => SAMPO_SALT,
        'g' => SAMPO_FLOUR,
        _ => SAMPO_MONEY,
    };
    Blueprint { reads: filled, ..Blueprint::new(shape, pieces, strength) }
}
