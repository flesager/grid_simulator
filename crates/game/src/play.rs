// SPDX-License-Identifier: GPL-3.0-or-later
//! The ways to play: the adventure, a path to follow level after level; the survival mode, waves of
//! enemies on the field of a land; and those waves on a map of one's own.

use sim::adventure::{Adventure, Progress};
use sim::arena::{Arena, Events, Input};
use sim::survival::Survival;

/// A game under way, in either mode.
pub enum Play {
    Adventure(Box<Adventure>),
    Survival(Box<Survival>),
    /// On a map from a file.
    OpenMap(Box<Arena>),
}

impl Play {
    /// The map and all that is on it.
    pub fn arena(&self) -> &Arena {
        match self {
            Play::Adventure(a) => a.arena(),
            Play::Survival(s) => s.arena(),
            Play::OpenMap(arena) => arena,
        }
    }

    /// The adventure's level, if it is one.
    pub fn adventure(&self) -> Option<&Adventure> {
        if let Play::Adventure(a) = self { Some(a) } else { None }
    }

    pub fn survival(&self) -> Option<&Survival> {
        if let Play::Survival(s) = self { Some(s) } else { None }
    }

    /// The level whose land, look and music these are, and whose boss is there: none on a map from
    /// a file.
    pub fn level(&self) -> Option<u32> {
        match self {
            Play::Adventure(a) => Some(a.level()),
            Play::Survival(s) => Some(s.level()),
            Play::OpenMap(_) => None,
        }
    }

    /// Ticks since the game began: those of its arena, but in the survival mode, that has two.
    pub fn tick(&self) -> u64 {
        self.survival().map_or_else(|| self.arena().tick(), Survival::tick)
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> (Events, Progress) {
        match self {
            Play::Adventure(a) => a.step(input),
            Play::Survival(s) => {
                let events = s.step(input);
                (events, Progress { mended: s.tally().mended, ..Progress::default() })
            }
            Play::OpenMap(arena) => (arena.step(input), Progress::default()),
        }
    }

    /// Gives the player that many bombs.
    pub fn set_bombs(&mut self, bombs: u32) {
        match self {
            Play::Adventure(a) => a.set_bombs(bombs),
            Play::Survival(s) => s.set_bombs(bombs),
            Play::OpenMap(arena) => arena.set_bombs(bombs),
        }
    }

    /// Whether the game ended for good: never in the adventure, where the
    /// player comes back.
    pub fn is_over(&self) -> bool {
        self.adventure().is_none() && self.arena().is_over()
    }
}
