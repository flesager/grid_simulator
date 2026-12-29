// SPDX-License-Identifier: GPL-3.0-or-later
//! A tree that knocks a few times, slowly, and wants to hear as many back: a key pressed as often,
//! any key, from where nothing stands between. Too many, too few, or a key held: it starts again.

use super::Arena;
use crate::structure::{Rect, Structure};
use crate::tuning::{KNOCK_EVERY, KNOCK_HELD, KNOCK_OVER, KNOCK_PAUSE, KNOCK_WAITS};

/// Such a tree of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knocker {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its body, by number.
    pub body: usize,
    pub times: u32,
    /// The lock it keeps shut.
    pub lock: usize,
}

/// Where a talk is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knocking {
    /// Nothing for a while.
    Rests,
    /// It knocks, since that tick.
    Knocks,
    /// It heard so many back, so far.
    Listens { heard: u32 },
    /// As many as it asked.
    Heard,
}

/// Somebody who knocks, and counts what comes back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Talk {
    pub(crate) does: Knocking,
    /// The tick that began at; that of the last press; whether a key was down a tick ago.
    pub(crate) since: u64,
    pressed: u64,
    was_down: bool,
}

impl Default for Talk {
    fn default() -> Self {
        Self::new(0)
    }
}

impl Talk {
    /// Starts to knock.
    pub(crate) fn new(tick: u64) -> Self {
        Self { does: Knocking::Knocks, since: tick, pressed: 0, was_down: true }
    }

    /// How many of its knocks were heard by now, and whether one is.
    pub(crate) fn knocks(&self, times: u32, tick: u64) -> (u32, bool) {
        match self.does {
            _ if tick < self.since => (0, false),
            Knocking::Rests => (0, false),
            Knocking::Knocks => {
                let since = tick.saturating_sub(self.since);
                ((since / KNOCK_EVERY + 1).min(times as u64) as u32, since % KNOCK_EVERY < KNOCK_EVERY / 2)
            }
            _ => (times, false),
        }
    }

    /// Whether one of its knocks sounds from this very tick.
    pub(crate) fn strikes(&self, times: u32, tick: u64) -> bool {
        let since = tick.saturating_sub(self.since);
        self.does == Knocking::Knocks
            && tick >= self.since
            && since < times as u64 * KNOCK_EVERY
            && since.is_multiple_of(KNOCK_EVERY)
    }

    /// Hears for one tick whether a key is down, and whether it could tell from there.
    pub(crate) fn hears(&mut self, times: u32, is_down: bool, clearly: bool, tick: u64) {
        let is_new = is_down && !self.was_down;
        self.was_down = is_down;
        let Some(since) = tick.checked_sub(self.since) else { return };
        let next = match self.does {
            Knocking::Rests if since >= KNOCK_PAUSE => Knocking::Knocks,
            Knocking::Knocks if since >= times as u64 * KNOCK_EVERY => Knocking::Listens { heard: 0 },
            Knocking::Listens { heard } => {
                let heard = heard + u32::from(is_new && clearly);
                if is_new {
                    self.pressed = tick;
                }
                let quiet = tick - self.pressed.max(self.since);
                match () {
                    _ if heard > times || is_down && quiet > KNOCK_HELD => Knocking::Rests,
                    _ if heard == times && !is_down && quiet >= KNOCK_OVER => Knocking::Heard,
                    // One may take its time, but for the last ones.
                    _ if quiet >= KNOCK_WAITS => Knocking::Rests,
                    _ => {
                        self.does = Knocking::Listens { heard };
                        return;
                    }
                }
            }
            _ => return,
        };
        // From the next tick on: its first knock is still to come.
        (self.does, self.since) = (next, if next == Knocking::Knocks { tick + 1 } else { tick });
    }
}

/// A knocking tree in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Asking {
    tree: Knocker,
    /// None until the player comes in.
    talk: Option<Talk>,
}

impl Asking {
    pub(super) fn new(tree: Knocker) -> Self {
        Self { tree, talk: None }
    }

    pub(super) fn is_done(&self) -> bool {
        self.talk.is_some_and(|t| t.does == Knocking::Heard)
    }
}

impl Arena {
    /// The knocking trees, what each does, how many knocks it made and whether one sounds now.
    pub fn knockers(&self) -> impl Iterator<Item = (Knocker, Knocking, (u32, bool))> + '_ {
        self.knockers.iter().map(|k| match k.talk {
            Some(talk) => (k.tree, talk.does, talk.knocks(k.tree.times, self.tick)),
            None => (k.tree, Knocking::Rests, (0, false)),
        })
    }

    /// The body of one, by its place among them.
    pub(super) fn body_of_knocker(&self, k: usize) -> usize {
        self.knockers[k].tree.body
    }

    /// Its marks, and whether it was answered.
    pub(super) fn state_of_knocker(&self, k: usize) -> (u32, bool) {
        (self.knockers[k].tree.times, self.knockers[k].is_done())
    }

    pub(super) fn run_knockers(&mut self, is_down: bool, tick: u64, events: &mut super::Events) {
        for k in 0..self.knockers.len() {
            let Asking { tree, talk } = self.knockers[k];
            if self.knockers[k].is_done() {
                continue;
            }
            if !self.is_in(tree.room) {
                self.knockers[k].talk = None;
                continue;
            }
            let clearly = self.sees_the_ship(tree.body);
            // It only talks to whom it sees: another one, behind a door, would beat its own time.
            if !clearly && talk.is_none_or(|t| t.does == Knocking::Rests) {
                self.knockers[k].talk = None;
                continue;
            }
            let mut talk = talk.unwrap_or(Talk::new(tick + KNOCK_PAUSE / 2));
            events.knocked += u32::from(talk.strikes(tree.times, tick));
            if talk.since <= tick {
                talk.hears(tree.times, is_down, clearly, tick);
            }
            self.knockers[k].talk = Some(talk);
            if talk.does == Knocking::Heard {
                self.open_doors(tree.lock, events);
            }
        }
    }

    /// Whether nothing stands between the ship and that body.
    pub(super) fn sees_the_ship(&self, body: usize) -> bool {
        let (to, from) = (self.structures[body].center(), (self.player.x, self.player.y));
        let far = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let (ux, uy) = ((to.0 - from.0) / far, (to.1 - from.1) / far);
        let own = self.structures[body].bounds();
        let stands = |(x, y): (usize, usize)| {
            let cell = (x, y, x + 1, y + 1);
            let is_own = crate::structure::rects_overlap(own, cell);
            let wall = |s: &Structure| !s.is_enemy() && !s.is_broken() && s.stops_waves() && s.covers_any(cell);
            !is_own && self.is_wall(x, y) && self.structures.iter().any(wall)
        };
        (0..far as usize).all(|d| !stands(((from.0 + d as f32 * ux) as usize, (from.1 + d as f32 * uy) as usize)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What comes of these presses, each from a tick to another after it began to listen.
    fn says(times: u32, presses: &[(u64, u64)]) -> Knocking {
        let mut talk = Talk::new(0);
        let start = times as u64 * KNOCK_EVERY + 1;
        for tick in 0..start + 1200 {
            let is_down = presses.iter().any(|&(a, b)| (start + a..start + b).contains(&tick));
            talk.hears(times, is_down, true, tick);
            if talk.does == Knocking::Heard || tick > start && talk.does == Knocking::Rests {
                return talk.does;
            }
        }
        talk.does
    }

    #[test]
    fn as_many_as_it_knocked_and_no_key_held() {
        assert_eq!(says(2, &[(30, 40), (80, 90)]), Knocking::Heard);
        assert_eq!(says(3, &[(30, 40), (80, 90), (130, 135)]), Knocking::Heard);
        assert_eq!(says(2, &[(30, 40)]), Knocking::Rests, "too few");
        assert_eq!(says(2, &[(30, 40), (80, 90), (130, 140)]), Knocking::Rests, "too many");
        assert_eq!(says(1, &[(30, 400)]), Knocking::Rests, "a key held");
        assert_eq!(says(2, &[]), Knocking::Rests);
    }

    /// Slowly, one press a second.
    #[test]
    fn one_may_take_ones_time() {
        assert_eq!(says(4, &[(200, 230), (290, 300), (380, 390), (470, 480)]), Knocking::Heard);
    }
}
