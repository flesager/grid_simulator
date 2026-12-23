// SPDX-License-Identifier: GPL-3.0-or-later
//! The two ways to play: survival, waves of enemies on an open map; and the
//! adventure, a path to follow level after level.

use sim::adventure::{Adventure, Progress};
use sim::arena::{Arena, Events, Input};

/// A game under way, in either mode.
pub enum Play {
    Survival(Box<Arena>),
    Adventure(Box<Adventure>),
}

impl Play {
    /// The map and all that is on it.
    pub fn arena(&self) -> &Arena {
        match self {
            Play::Survival(arena) => arena,
            Play::Adventure(a) => a.arena(),
        }
    }

    /// The adventure's level, if it is one.
    pub fn adventure(&self) -> Option<&Adventure> {
        match self {
            Play::Survival(_) => None,
            Play::Adventure(a) => Some(a),
        }
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> (Events, Progress) {
        match self {
            Play::Survival(arena) => (arena.step(input), Progress::default()),
            Play::Adventure(a) => a.step(input),
        }
    }

    /// Adds points to the player's hull.
    pub fn add_hull(&mut self, points: u32) {
        match self {
            Play::Survival(arena) => arena.add_hull(points),
            Play::Adventure(a) => a.add_hull(points),
        }
    }

    /// Gives the player that many bombs.
    pub fn set_bombs(&mut self, bombs: u32) {
        match self {
            Play::Survival(arena) => arena.set_bombs(bombs),
            Play::Adventure(a) => a.set_bombs(bombs),
        }
    }

    /// Whether the game ended for good: never in the adventure, where the
    /// player comes back.
    pub fn is_over(&self) -> bool {
        match self {
            Play::Survival(arena) => arena.is_over(),
            Play::Adventure(_) => false,
        }
    }
}
