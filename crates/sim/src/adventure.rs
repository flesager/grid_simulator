// SPDX-License-Identifier: GPL-3.0-or-later
//! The adventure mode: a level is a path to follow (see `path_gen`), from
//! its start to its last room, through doors to open. Dying is not the end:
//! the player comes back at the last checkpoint passed, the doors it opened
//! staying open.

use crate::arena::{Arena, Events, Input};
use crate::path_gen::{self, MAX_LEVEL, PathMap, RoomKind};
use crate::tuning::{CHECKPOINT_EVERY, END_RADIUS, RESPAWN_PAUSE};

/// A level of the adventure being played.
pub struct Adventure {
    seed: u64,
    level: u32,
    path: PathMap,
    arena: Arena,
    /// The rooms that are checkpoints, in the order of the way: the start
    /// first. Passed as soon as the player is in the room.
    checkpoints: Vec<usize>,
    /// The last one passed.
    reached: usize,
    /// The tick the player died at, until it comes back.
    died_at: Option<u64>,
    completed: bool,
    /// Hull points added to the full hull (the Konami code): kept when the
    /// player comes back.
    extra_hull: u32,
}

/// What happened in a tick, besides the arena's events.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// A checkpoint was passed: its number.
    pub checkpoint: Option<usize>,
    /// The player came back at the last checkpoint.
    pub came_back: bool,
    /// The end of the path was reached.
    pub completed: bool,
}

impl Adventure {
    /// Level `level` (from 1, up to `MAX_LEVEL`) drawn from `seed`.
    pub fn new(seed: u64, level: u32) -> Self {
        let level = level.clamp(1, MAX_LEVEL);
        let path = path_gen::generate(seed, level);
        let arena = Arena::from_map(&path.map);
        let checkpoints = checkpoints(&path);
        Self { seed, level, path, arena, checkpoints, reached: 0, died_at: None, completed: false, extra_hull: 0 }
    }

    pub fn arena(&self) -> &Arena {
        &self.arena
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn path(&self) -> &PathMap {
        &self.path
    }

    /// Where the checkpoints are (map cells), and whether each was passed.
    pub fn checkpoints(&self) -> impl Iterator<Item = ((f32, f32), bool)> + '_ {
        let center = |room: usize| self.path.rooms[room].center;
        self.checkpoints.iter().enumerate().map(move |(k, &room)| (center(room), k <= self.reached))
    }

    /// Whether the end of the path was reached.
    pub fn is_completed(&self) -> bool {
        self.completed
    }

    /// Doors open, and how many there are.
    pub fn doors(&self) -> (usize, usize) {
        let open = |door: usize| self.arena.structures()[door].is_broken();
        (self.path.locks.iter().filter(|l| open(l.door)).count(), self.path.locks.len())
    }

    /// Adds points to the hull (see `Arena::add_hull`).
    pub fn add_hull(&mut self, points: u32) {
        self.arena.add_hull(points);
        self.extra_hull += points;
    }

    /// Puts the player back at the last checkpoint passed, hull full, the
    /// waves gone. Also for a player who wants to: a way out, whatever
    /// happens.
    pub fn come_back(&mut self) {
        self.died_at = None;
        self.arena.put_player(self.path.rooms[self.checkpoints[self.reached]].center);
        self.arena.add_hull(self.extra_hull);
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> (Events, Progress) {
        let events = self.arena.step(input);
        let mut progress = Progress::default();
        let tick = self.arena.tick();
        if self.arena.is_over() {
            let at = *self.died_at.get_or_insert(tick);
            if tick >= at + RESPAWN_PAUSE {
                self.come_back();
                progress.came_back = true;
            }
            return (events, progress);
        }
        let (x, y) = (self.arena.player().x, self.arena.player().y);
        let inside = |room: usize| {
            let (left, top, right, bottom) = self.path.rooms[room].bounds;
            (left as f32..right as f32).contains(&x) && (top as f32..bottom as f32).contains(&y)
        };
        // Any one further on: going back never moves it back.
        let passed = (self.reached + 1..self.checkpoints.len()).rev().find(|&k| inside(self.checkpoints[k]));
        if let Some(k) = passed {
            self.reached = k;
            progress.checkpoint = Some(k);
        }
        let end = self.path.rooms.iter().find(|r| r.kind == RoomKind::End).expect("a path has an end");
        let near = (x - end.center.0).hypot(y - end.center.1) < END_RADIUS;
        if !self.completed && near {
            self.completed = true;
            progress.completed = true;
        }
        (events, progress)
    }
}

/// The rooms that are checkpoints on a path: its start, the rooms right after a
/// door, and others so that there is one every `CHECKPOINT_EVERY` rooms at
/// least. None in the last room: the boss's.
fn checkpoints(path: &PathMap) -> Vec<usize> {
    let after_a_door = |room: usize| path.locks.iter().any(|l| path.passages[l.passage].to == room);
    let mut since = 0;
    let way = path.rooms.iter().enumerate().take_while(|(_, r)| r.kind != RoomKind::End);
    way.filter(|&(k, _)| {
        since += 1;
        let here = k == 0 || after_a_door(k) || since >= CHECKPOINT_EVERY;
        if here {
            since = 0;
        }
        here
    })
    .map(|(k, _)| k)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tuning::PLAYER_HULL;

    /// Puts the player there, as if it had flown.
    fn go(a: &mut Adventure, at: (f32, f32)) -> Progress {
        a.arena.put_player(at);
        a.step(Input::default()).1
    }

    #[test]
    fn a_checkpoint_after_every_door_and_never_far_apart() {
        for level in 1..=MAX_LEVEL {
            for seed in 0..5 {
                let a = Adventure::new(seed, level);
                let rooms = &a.path.rooms;
                let marked = |room: usize| a.checkpoints.contains(&room);
                assert_eq!(rooms[a.checkpoints[0]].center, a.path.map.start);
                for l in &a.path.locks {
                    let after = a.path.passages[l.passage].to;
                    assert_eq!(marked(after), rooms[after].kind != RoomKind::End, "seed {seed}, level {level}");
                }
                let way = rooms.iter().filter(|r| r.kind != RoomKind::Side).count() - 1;
                for k in 0..way.saturating_sub(CHECKPOINT_EVERY - 1) {
                    assert!((k..k + CHECKPOINT_EVERY).any(marked), "seed {seed}, level {level}: none from {k}");
                }
            }
        }
    }

    #[test]
    fn the_player_comes_back_at_the_last_checkpoint_and_doors_stay_open() {
        let mut a = Adventure::new(3, 4);
        let [first, second] = [1, 2].map(|k| a.path.rooms[a.checkpoints[k]].center);
        assert_eq!(go(&mut a, second).checkpoint, Some(2));
        // Going back to an earlier one changes nothing.
        assert_eq!(go(&mut a, first).checkpoint, None);
        // The first door opens, by its triggers.
        let lock = a.path.locks[0].clone();
        for t in &lock.triggers {
            a.arena.put_player(t.from);
            let color = |k: usize| (t.color - a.arena.player().cannons()[k].wavelength()).abs() < 0.1;
            let both = !color(0) && !color(1);
            let input = Input {
                fire: [both || color(0), both || color(1)],
                aim: (t.at.0 - t.from.0, t.at.1 - t.from.1),
                ..Input::default()
            };
            assert!((0..1000).any(|_| !a.step(input).0.triggered.is_empty()), "{t:?}");
        }
        assert_eq!(a.doors().0, 1);
        a.arena.wound_player(PLAYER_HULL);
        let back = (0..RESPAWN_PAUSE + 1).filter(|_| a.step(Input::default()).1.came_back).count();
        assert_eq!(back, 1);
        let p = a.arena.player();
        assert_eq!(((p.x, p.y), p.hull(), a.doors().0), (second, PLAYER_HULL, 1));
        let gate = a.path.passages[lock.passage].gate;
        assert!(!a.arena.is_wall((gate.0 + gate.2) / 2, (gate.1 + gate.3) / 2), "the door closed again");
        // It can still fly and fire.
        let events = a.step(Input { fire: [true, true], move_dir: (1.0, 0.0), ..Input::default() }).0;
        assert_eq!(events.fired.len(), 2);
    }

    #[test]
    fn the_last_room_completes_the_level_once() {
        let mut a = Adventure::new(1, 1);
        assert!(!a.is_completed());
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
        assert!(go(&mut a, end).completed && a.is_completed());
        assert!(!a.step(Input::default()).1.completed);
    }

    #[test]
    fn coming_back_never_costs_hull_points() {
        let mut a = Adventure::new(1, 1);
        a.add_hull(5);
        a.come_back();
        assert_eq!(a.arena.player().hull(), PLAYER_HULL + 5);
    }

    #[test]
    fn a_checkpoint_cannot_be_flown_past() {
        // From the way in to the way out of its room, cutting the corner: it
        // counts from anywhere in the room.
        let mut a = Adventure::new(3, 8);
        for k in 1..a.checkpoints.len() {
            let room = a.path.rooms[a.checkpoints[k]];
            let (x0, y0, x1, y1) = room.bounds;
            let far = |p: (f32, f32)| (p.0 - room.center.0).hypot(p.1 - room.center.1);
            // The free place of the room farthest from its center.
            let places = (x0 + 4..x1 - 4).step_by(6).flat_map(|x| (y0 + 4..y1 - 4).step_by(6).map(move |y| (x, y)));
            let places = places.map(|(x, y)| (x as f32, y as f32)).filter(|&p| a.arena.fits(p.0, p.1));
            let edge = places.max_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap();
            assert!(far(edge) > 60.0, "{room:?}");
            assert_eq!(go(&mut a, edge).checkpoint, Some(k), "{edge:?} in {room:?}");
        }
    }
}
