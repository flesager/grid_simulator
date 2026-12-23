// SPDX-License-Identifier: GPL-3.0-or-later
//! The kit: a boss told as data. Its fight is a few stages, each a list of steps
//! gone through over and over: how long, how it moves, what it does as the step
//! begins, what of it waves can hurt meanwhile. `arena::bosses::kit` plays it.

use super::drawing::Blueprint;

/// A boss of the kit.
pub struct Recipe {
    /// Its name, as the player reads it: no two have the same.
    pub(crate) name: &'static str,
    /// Who it is, in a few words.
    pub(crate) epithet: &'static str,
    pub(super) blueprint: fn() -> Blueprint,
    /// From the first to the last: it is in the first that asks for no more parts
    /// than it has left.
    pub(crate) stages: &'static [Stage],
}

/// A part of the fight.
pub(crate) struct Stage {
    /// It lasts while at least so many of its colored parts stand.
    pub(crate) standing: usize,
    /// How much faster than told its steps go.
    pub(crate) pace: f32,
    pub(crate) steps: &'static [Step],
}

/// What it does for a while.
pub(crate) struct Step {
    /// In ticks, at a pace of 1.
    pub(crate) lasts: u64,
    pub(crate) moves: Move,
    /// As the step begins.
    pub(crate) does: Do,
    /// The parts waves can hurt meanwhile, by name.
    pub(crate) open: &'static [&'static str],
    /// Whether it shows that it is about to act.
    pub(crate) warns: bool,
}

/// How it moves during a step.
#[expect(dead_code, reason = "its first bosses come next")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Move {
    Still,
    /// From one end of its room to the other along the long way, slow at both
    /// ends: this fast in the middle, in cells per tick. The next time, back.
    Swing(f32),
    /// Turns to the player, or to where they will be in so many ticks, one step
    /// of its drawing every so many ticks.
    Turn {
        every: u64,
        ahead: u64,
    },
}

/// What it does.
#[expect(dead_code, reason = "its first bosses come next")]
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Do {
    Nothing,
    /// So many bodies all around it, one straight at the player.
    Ring {
        count: usize,
        shot: Shot,
    },
    /// One from this part, at the player.
    Shoot {
        from: &'static str,
        shot: Shot,
    },
    /// A squall through the whole room where it points: it strikes once, in so
    /// many ticks, that far on each side, then pushes for a while.
    Squall {
        after: u64,
        half: f32,
        crossed: bool,
    },
    /// The wind of the squall called before: this strong, in cells per tick.
    Blow(f32),
}

/// What it throws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shot {
    /// 0 to 2: blue, green, red.
    pub(crate) color: usize,
    /// In cells per tick, then in cells.
    pub(crate) speed: f32,
    pub(crate) radius: f32,
    /// The ticks it hangs before it goes.
    pub(crate) waits: u32,
}

/// Where it is in its fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub(crate) stage: usize,
    pub(crate) step: usize,
    /// The ticks this step began and ends at.
    pub(crate) from: u64,
    pub(crate) until: u64,
    /// Which way it swings.
    pub(crate) way: i64,
}

impl Recipe {
    /// Its fight as it begins, at `tick`: a moment before its first step.
    pub(crate) fn first(&self, tick: u64) -> Play {
        Play { stage: 0, step: usize::MAX, from: tick, until: tick + 180, way: 1 }
    }

    /// The step under way; none before the first.
    pub(crate) fn step(&self, play: Play) -> Option<&'static Step> {
        self.stages[play.stage].steps.get(play.step)
    }
}

impl PartialEq for Recipe {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Recipe {}

impl std::fmt::Debug for Recipe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}
