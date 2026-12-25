// SPDX-License-Identifier: GPL-3.0-or-later
//! The kit: a boss told as data. Its fight is a few stages, each a list of steps
//! gone through over and over: how long, how it moves, what it does and when, what
//! of it waves can hurt meanwhile. What no other boss does is a rule of its own, a
//! function beside its table. `arena::bosses::kit` plays it; each boss is a file
//! here.

use super::drawing::Blueprint;
use crate::arena::{Arena, Events, NeckAct, Shape};

mod birdcage;
mod claw_machine;
mod cracked_bell;
mod hut;
pub(crate) mod hydra;
mod moth;
pub(crate) mod murmuration;
mod nian;
mod night_train;
mod talos;
mod weathercock;

use birdcage::BIRDCAGE;
use claw_machine::CLAW_MACHINE;
use cracked_bell::CRACKED_BELL;
use hut::HUT;
use hydra::HYDRA;
use moth::MOTH;
use murmuration::MURMURATION;
use nian::NIAN;
pub(crate) use nian::is_used_to_it;
use night_train::NIGHT_TRAIN;
use talos::TALOS;
use weathercock::WEATHERCOCK;

/// All of them, in the order they are met, and the level each one ends.
pub(crate) const KIT: [(u32, &Recipe); 11] = [
    (1, &CRACKED_BELL),
    (3, &WEATHERCOCK),
    (5, &NIGHT_TRAIN),
    (7, &MOTH),
    (9, &HYDRA),
    (11, &CLAW_MACHINE),
    (13, &NIAN),
    (15, &TALOS),
    (17, &MURMURATION),
    (19, &HUT),
    (21, &BIRDCAGE),
];

/// A boss of the kit.
pub struct Recipe {
    /// Its name, as the player reads it: no two have the same.
    pub(crate) name: &'static str,
    /// Who it is, in a few words.
    pub(crate) epithet: &'static str,
    pub(super) blueprint: fn() -> Blueprint,
    /// From the first to the last: it is in the first that asks for no more
    /// colored parts than it has left.
    pub(crate) stages: &'static [Stage],
    /// Steps only its own rule leads to (see `ASIDE`); the first of its stage comes
    /// after.
    pub(crate) aside: &'static [Step],
    /// Whether it runs away in the end instead of breaking.
    pub(crate) flees: bool,
    /// Whether three lamps stand in its room, one for each color.
    pub(crate) lamps: bool,
    /// Whether its bodies follow one another: only the last of them can be hurt.
    pub(crate) chain: bool,
    /// Whether each part that breaks sends out its color, and wears those beside it.
    pub(crate) bursts: bool,
    /// Whether it has necks that grow back, its trunk against the wall: the stages only
    /// count what they grow from, shut while one stands there.
    pub(crate) necks: bool,
    /// Whether its room is larger than the others.
    pub(crate) wants_room: bool,
    /// Whether it is drawn as one sees it, wherever one comes in from: it would lie on its
    /// side.
    pub(crate) upright: bool,
    /// What it does besides, every tick.
    pub(crate) rule: Option<Rule>,
}

/// With nothing of its own: what a recipe does not say is as here.
pub(crate) const PLAIN: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || unreachable!("every boss has a drawing"),
    stages: &[],
    aside: &[],
    flees: false,
    lamps: false,
    chain: false,
    bursts: false,
    necks: false,
    wants_room: false,
    upright: false,
    rule: None,
};

/// The number of the first of the steps aside.
pub(crate) const ASIDE: usize = 100;

/// A rule of its own: it may write in `Play::notes`, and lead to a step aside.
pub(crate) type Rule = fn(&mut Arena, &mut Play, u64, &mut Events);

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
    pub(crate) does: &'static [Timed],
    /// The parts waves can hurt meanwhile, by name.
    pub(crate) open: &'static [&'static str],
    /// Whether it shows that it is about to act.
    pub(crate) warns: bool,
    /// Whether a rule of its own may cut it short: on its feet, free to do something
    /// else.
    pub(crate) yields: bool,
}

/// Something done so many ticks after the step began, then again every so many
/// ticks until it ends, or once (0).
pub(crate) struct Timed {
    pub(crate) at: u64,
    pub(crate) every: u64,
    pub(crate) does: Do,
}

impl Timed {
    /// As the step begins, once.
    pub(crate) const fn first(does: Do) -> Self {
        Self { at: 0, every: 0, does }
    }

    pub(crate) fn is_due(&self, since: u64) -> bool {
        since == self.at || (self.every > 0 && since > self.at && (since - self.at).is_multiple_of(self.every))
    }
}

/// How it moves during a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Move {
    Still,
    /// To the other end of its room along the long way, slow at both ends, in the
    /// time the step lasts: it stops so many cells before the wall. The next time,
    /// back.
    Swing {
        margin: f32,
    },
    /// Off the ground, its shadow slides over the player, or where they will be in
    /// so many ticks, along one axis then the other: this fast, in cells per tick.
    Stalk {
        speed: f32,
        ahead: u64,
    },
    /// Goes to where it aimed (`Do::Aim`), over everything, there by that tick of the
    /// step.
    Leap {
        by: u64,
    },
    /// Faces the player, keeps that far from them and goes round them: this fast,
    /// in cells per tick, then in cells.
    Prowl {
        speed: f32,
        far: f32,
    },
    /// A flock: each of its bodies flies to its place in that shape, shown while the step
    /// warns, on its way after.
    Flock(Shape),
    /// A train: it follows its rails, laid ahead of it, this fast, in cells per tick; its
    /// engine alone runs backward.
    Rails {
        speed: f32,
        backward: bool,
    },
    /// Necks on a trunk: what they do together.
    Necks(NeckAct),
    /// Flutters over everything to what draws it (`Play::prey`), this fast, in cells
    /// per tick.
    Flutter {
        speed: f32,
    },
    /// Stays there and turns its front away from the player, one step of its drawing
    /// every so many ticks.
    Hide {
        every: u64,
    },
    /// Turns its back to the player and runs.
    Bolt {
        speed: f32,
    },
    /// Turns on itself, so many steps of its drawing in all, one every so many ticks.
    Spin {
        every: u64,
        steps: u64,
    },
    /// Turns to the player, or to where they will be in so many ticks, one step
    /// of its drawing every so many ticks: what points at them is that far beside
    /// its pivot, in cells.
    Turn {
        every: u64,
        ahead: u64,
        beside: f32,
    },
}

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Do {
    /// So many bodies all around it, one of them straight at the player, or at where
    /// they will be in so many ticks.
    Ring {
        count: usize,
        shot: Shot,
        ahead: u64,
    },
    /// So many side by side, that far apart, in radians: the middle one as in a ring.
    Fan {
        count: usize,
        spread: f32,
        shot: Shot,
        ahead: u64,
    },
    /// One from this part, at the player or ahead of them too.
    Shoot {
        from: &'static str,
        shot: Shot,
        ahead: u64,
    },
    /// Aims at the player, or where they will be in so many ticks, as near as it can
    /// land: its middle that far at least from the walls of its room, in cells.
    Aim {
        ahead: u64,
        apart: f32,
    },
    /// Leaves the ground, or comes back to it where it is.
    TakeOff,
    Land,
    /// Strikes the ground there, in so many ticks.
    Strike {
        ground: Ground,
        after: u64,
    },
    /// A wind blows there, in so many ticks, for so many: that strong, in cells per
    /// tick, the way it points.
    Wind {
        ground: Ground,
        after: u64,
        lasts: u64,
        strong: f32,
    },
}

/// Some ground, from where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ground {
    /// All round where it aimed, between two circles.
    Shock { inner: f32, outer: f32 },
    /// Round who it aimed at: in a corner, it cannot land on them itself.
    Prey { radius: f32 },
    /// Round where it aimed.
    Aimed { radius: f32 },
    /// All that its body covers where it aimed, and so many cells beyond.
    Sole { beyond: f32 },
    /// Under it, round its middle.
    Under { radius: f32 },
    /// From wall to wall where it points, that far on each side, so many cells
    /// beside its pivot; across it instead.
    Lane { half: f32, beside: f32, across: bool },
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
    /// How many times it bounces off a wall.
    pub(crate) bounces: u32,
}

/// Where it is in its fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub(crate) stage: usize,
    pub(crate) step: usize,
    /// The ticks this step began and ends at.
    pub(crate) from: u64,
    pub(crate) until: u64,
    /// Which way it swings, and from how far to how far this time, in cells.
    pub(crate) way: i64,
    pub(crate) swings: f32,
    /// Where it aimed, and from where, in map cells.
    pub(crate) aimed: (f32, f32),
    pub(crate) left: (f32, f32),
    /// Where whom it aimed at was, or was going.
    pub(crate) prey: (f32, f32),
    /// The body its steps are about: a rule of its own may choose another.
    pub(crate) body: usize,
    /// What its own rule keeps in mind.
    pub(crate) notes: [i32; 4],
}

impl Recipe {
    /// Its fight as it begins, at `tick`: a moment before its first step.
    pub(crate) fn first(&self, tick: u64) -> Play {
        Play {
            stage: 0,
            step: usize::MAX,
            from: tick,
            until: tick + 180,
            way: 1,
            swings: 0.0,
            aimed: (0.0, 0.0),
            left: (0.0, 0.0),
            prey: (0.0, 0.0),
            body: 0,
            notes: [0; 4],
        }
    }

    /// The step under way; none before the first.
    pub(crate) fn step(&self, play: Play) -> Option<&'static Step> {
        match play.step.checked_sub(ASIDE) {
            Some(k) => self.aside.get(k),
            None => self.stages[play.stage].steps.get(play.step),
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::{BossKind, Role};
    use crate::footprint::Side;

    /// What a slip in a table would break without a word: a part that no step
    /// opens can never be hurt.
    #[test]
    fn every_recipe_holds_together() {
        for (k, (level, recipe)) in KIT.iter().enumerate() {
            assert!(KIT[..k].iter().all(|(l, r)| l < level && r.name != recipe.name), "two {recipe:?}");
            assert!(!recipe.name.is_empty() && !recipe.epithet.is_empty(), "level {level}: who is it?");
            let parts = BossKind::Kit(recipe).parts((200, 200), Side::Bottom);
            let colored: Vec<&str> = parts.iter().filter(|p| p.structure.is_breakable()).map(|p| p.name).collect();
            assert!(parts.iter().any(|p| p.role == Role::Core), "{recipe:?} cannot be beaten");
            // What no piece claims is of the first body.
            let several = parts.iter().any(|p| p.body > 0);
            assert!(!several || parts.iter().all(|p| p.name != "armor"), "{recipe:?}: whose armor?");
            let last = recipe.stages.last().expect("a stage");
            assert_eq!(last.standing, 0, "{recipe:?}: no stage for the end");
            assert!(recipe.stages.windows(2).all(|s| s[0].standing > s[1].standing), "{recipe:?}: stages in order");
            for step in recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside) {
                assert!(step.lasts > 0, "{recipe:?}: a step without end");
                for name in step.open {
                    assert!(colored.contains(name), "{recipe:?}: no part to open called {name}");
                }
                for timed in step.does {
                    assert!(timed.at < step.lasts, "{recipe:?}: {:?} comes after its step", timed.does);
                    if let Do::Shoot { from, .. } = timed.does {
                        assert!(parts.iter().any(|p| p.name == from), "{recipe:?}: no part called {from}");
                    }
                }
            }
            assert_eq!(crate::adventure::boss_of(*level), Some(BossKind::Kit(recipe)), "{recipe:?}");
            for stage in recipe.stages {
                // Off the ground, then down with a blow, before anything is open.
                let mut aloft = false;
                for step in stage.steps {
                    aloft |= step.does.iter().any(|t| t.does == Do::TakeOff);
                    assert!(!aloft || several || step.open.is_empty(), "{recipe:?}: open while it is off the ground");
                    for land in step.does.iter().filter(|t| t.does == Do::Land) {
                        let falls = |t: &Timed| matches!(t.does, Do::Strike { after, .. } if t.at + after == land.at);
                        assert!(aloft && step.does.iter().any(falls), "{recipe:?}: it lands without a warning");
                        aloft = false;
                    }
                }
                // Down in a step aside, for one its own rule leads there.
                let lands = |s: &Step| s.does.iter().any(|t| t.does == Do::Land);
                assert!(!aloft || recipe.aside.iter().any(lands), "{recipe:?}: it never comes down");
            }
            for core in parts.iter().filter(|p| p.role == Role::Core) {
                let opened = last.steps.iter().chain(recipe.aside).any(|s| s.open.contains(&core.name));
                assert!(opened, "{recipe:?}: {} is shut at the end", core.name);
            }
            for timed in recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside).flat_map(|s| s.does) {
                if let Do::Strike { after, .. } = timed.does {
                    assert!(after >= 144, "{recipe:?}: struck in {after} ticks, too soon to get away");
                }
            }
            for name in colored {
                let opened =
                    recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside).any(|s| s.open.contains(&name));
                assert!(opened, "{recipe:?}: nothing ever opens {name}");
            }
        }
    }
}
