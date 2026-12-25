// SPDX-License-Identifier: GPL-3.0-or-later
//! What is only drawn of a boss, that neither the waves nor the player meet: a file for each.

mod birdcage;

use crate::shapes::Part;
use sim::arena::Arena;

/// What goes with the boss of the map, asleep or not, first part first.
pub fn with_the_boss(arena: &Arena) -> Vec<Part> {
    match arena.boss().map(|b| b.kind().name()) {
        Some("THE BIRDCAGE") => birdcage::wires(arena),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::adventure::Adventure;

    #[test]
    fn a_cage_has_wires_and_a_bell_none() {
        let drawn = |level| with_the_boss(Adventure::new(1, level).arena()).len();
        assert!(drawn(21) > 40, "the name of a boss changed: {}", drawn(21));
        assert_eq!(drawn(1), 0);
    }
}
