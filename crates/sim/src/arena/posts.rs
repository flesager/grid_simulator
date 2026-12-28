// SPDX-License-Identifier: GPL-3.0-or-later
//! Listening posts: one hears a shot, and a moment later the ground it left from is struck.
//! Whoever is still there is shoved, not wounded. Once its lock is on, it is deaf.

use super::{Arena, Events, Zone};
use crate::structure::Rect;
use crate::tuning::{POST_AGAIN, POST_ANSWERS, POST_RADIUS};

/// A listening post of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Post {
    /// Its room, without the walls: it hears what is fired there.
    pub room: Rect,
    /// What it is, scenery, by number.
    pub body: usize,
    pub lock: usize,
}

/// What a post hears.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hearing {
    Deaf,
    Nothing,
    /// Its last shot, fired from there at that tick.
    Shot {
        at: (f32, f32),
        tick: u64,
    },
}

/// A post in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Listening {
    post: Post,
    heard: Hearing,
    /// The tick it can answer again at.
    answers_at: u64,
}

impl Listening {
    pub(super) fn new(post: Post) -> Self {
        Self { post, heard: Hearing::Nothing, answers_at: 0 }
    }
}

impl Arena {
    /// The posts, and what each hears.
    pub fn posts(&self) -> impl Iterator<Item = (Post, Hearing)> + '_ {
        let is_deaf = |p: &Listening| self.lock(p.post.lock).all(|(_, on)| on);
        self.posts.iter().map(move |p| (p.post, if is_deaf(p) { Hearing::Deaf } else { p.heard }))
    }

    /// They hear this tick's shots: the last one, whatever its color.
    pub(super) fn run_posts(&mut self, tick: u64, events: &Events) {
        let Some(shot) = events.fired.iter().chain(&events.fired_late).last() else { return };
        let at = (shot.at.0 as f32 + 0.5, shot.at.1 as f32 + 0.5);
        for k in 0..self.posts.len() {
            let Listening { post, answers_at, .. } = self.posts[k];
            if !self.is_in(post.room) || self.lock(post.lock).all(|(_, on)| on) {
                continue;
            }
            self.posts[k].heard = Hearing::Shot { at, tick };
            if tick >= answers_at {
                self.posts[k].answers_at = tick + POST_AGAIN;
                self.call_a_shove(Zone::Disc { at, radius: POST_RADIUS }, POST_ANSWERS);
            }
        }
    }

    /// The player is elsewhere: they forget.
    pub(super) fn silence_the_posts(&mut self) {
        self.posts.iter_mut().for_each(|p| *p = Listening::new(p.post));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};

    /// A post on the right, and a blue trigger far above it, for its lock.
    fn arena() -> Arena {
        let all = vec![
            Structure::scenery((300, 138, 324, 162)),
            Structure::trigger((400, 10, 424, 34), SHOT_LEVELS[0], 4),
            Structure::door((460, 200, 466, 224), 4),
        ];
        let mut map = Map::one_screen((150.0, 150.0), all);
        map.posts = vec![Post { room: (0, 0, 440, 300), body: 0, lock: 4 }];
        Arena::from_map(&map)
    }

    fn input(fires: bool, moves: (f32, f32)) -> Input {
        Input { fire: [fires, false], aim: (0.0, 1.0), move_dir: moves, ..Input::default() }
    }

    fn thrown(a: &Arena) -> bool {
        a.player().velocity().0.hypot(a.player().velocity().1) > 1.2
    }

    #[test]
    fn it_strikes_where_one_fired_from_and_only_shoves() {
        let mut a = arena();
        a.step(input(true, (0.0, 0.0)));
        let shoved = (1..400).find(|_| (a.step(input(false, (0.0, 0.0))), thrown(&a)).1);
        assert!(shoved.is_some_and(|t: u64| t.abs_diff(POST_ANSWERS) < 3), "{shoved:?}");
        assert_eq!(a.player().hull(), PLAYER_HULL);
        // Fire, then move: nothing.
        let mut a = arena();
        a.step(input(true, (0.0, 0.0)));
        (0..400).for_each(|_| assert!((a.step(input(false, (-1.0, 0.0))), !thrown(&a)).1));
        // Nor for who keeps silent.
        let mut a = arena();
        (0..900).for_each(|_| assert!((a.step(input(false, (0.0, 0.0))), a.strikes().is_empty()).1));
    }

    #[test]
    fn it_is_deaf_once_its_lock_is_on() {
        let mut a = arena();
        a.light(1);
        (0..600).for_each(|_| assert!((a.step(input(true, (0.0, 0.0))), a.strikes().is_empty()).1));
        assert!(a.posts().next().unwrap().1 == Hearing::Deaf);
    }
}
