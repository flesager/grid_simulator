// SPDX-License-Identifier: GPL-3.0-or-later
//! What lives in the shells of others: its shells, each by its pool, the ice that shuts one, and
//! the way in and out of them. Its first body is the one that lives there, the others are shells.

use crate::arena::Arena;
use crate::boss::drawing::pose_of;
use crate::boss::kit::Play;
use crate::structure::{Structure, middle};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far before the point of a shell that of its guest is, and the middle of its door; how wide
/// the ground before the door is.
const GUEST: f32 = 9.0;
const DOOR: f32 = 34.0;
const SILL: f32 = 16.0;
/// How many blocks of ice before a door shut it.
const SHUTS: usize = 7;

impl Arena {
    /// Whether that shell stands.
    pub(crate) fn has_a_shell(&self, shell: usize) -> bool {
        self.body_box(shell).is_some()
    }

    /// The point so far before the door of a shell, as it is turned.
    fn before_the_shell(&self, shell: usize, far: f32) -> Spot {
        let ((x, y), angle) = self.points(shell);
        (x + far * angle.cos(), y + far * angle.sin())
    }

    /// Where one stands to go into it.
    pub(crate) fn sill_of(&self, shell: usize) -> Spot {
        self.before_the_shell(shell, DOOR + 12.0)
    }

    /// Whether ice shuts its door.
    pub(crate) fn is_shut_by_ice(&self, shell: usize) -> bool {
        let at = self.before_the_shell(shell, DOOR);
        let near = |p: Spot| (p.0 - at.0).hypot(p.1 - at.1) < SILL;
        self.ice().filter(|b| b.frozen && near(middle(b.bounds))).count() >= SHUTS
    }

    /// The doors that ice shuts: their middle, and the way they look.
    pub fn doors_shut_by_ice(&self) -> Vec<((f32, f32), f32)> {
        let shut = |&k: &usize| self.has_a_shell(k) && self.is_shut_by_ice(k);
        (1..self.body_count()).filter(shut).map(|k| (self.before_the_shell(k, 24.0), self.points(k).1)).collect()
    }

    /// Breaks the ice before its door.
    pub(crate) fn break_the_ice_before(&mut self, shell: usize) {
        let at = self.before_the_shell(shell, DOOR);
        self.turn_the_waters(false, |p| (p.0 - at.0).hypot(p.1 - at.1) < SILL + 6.0);
    }

    /// Its guest is in that shell, its claws out.
    pub(crate) fn live_in(&mut self, shell: usize) {
        let at = self.before_the_shell(shell, GUEST);
        let pose = self.boss.as_ref().expect("a boss").bodies[shell].pose;
        self.place_bodies(&[(0, at, pose)], [(0.0, 0.0), (3.0, 0.0), (-3.0, 0.0), (0.0, 3.0), (0.0, -3.0)]);
    }

    /// Turns a shell so that its door is to the middle of the room, at once.
    pub(crate) fn turn_to_the_middle(&mut self, shell: usize) {
        let (at, _) = self.points(shell);
        let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let pose = pose_of((cy - at.1).atan2(cx - at.0));
        self.place_bodies(&[(shell, at, pose)], [(0.0, 0.0)]);
    }

    /// A shell that broke is there again, as new, by its pool: false if something is where it goes.
    pub(crate) fn wash_up(&mut self, shell: usize) -> bool {
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let home = lair.boss.bodies[shell];
        let at = (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1);
        let (cx, cy) = middle(lair.room);
        let pose = pose_of((cy - at.1).atan2(cx - at.0));
        let parts: Vec<(usize, Structure)> = self.drawn_parts_at(shell, at, pose);
        let player = self.box_around_player(6.0);
        let taken = |o: &Structure| !o.is_broken() && parts.iter().any(|(_, s)| o.overlaps(s));
        if parts.iter().any(|(_, s)| s.covers_any(player)) || self.structures.iter().any(taken) {
            return false;
        }
        for (i, s) in parts {
            self.structures[i] = s;
            self.fill_cells(i);
        }
        let body = &mut self.boss.as_mut().expect("a boss").bodies[shell];
        (body.corner, body.pose) = (home.corner, pose);
        true
    }

    /// Where a shell is by its pool.
    pub(crate) fn pool_of(&self, shell: usize) -> Spot {
        let home = self.lair.as_ref().expect("a boss has a lair").boss.bodies[shell];
        (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1)
    }

    /// The nearest shell to its guest that stands, but for one.
    pub(crate) fn nearest_shell(&self, but: usize) -> Option<usize> {
        let at = self.points(0).0;
        let far = |k: &usize| (self.points(*k).0.0 - at.0).hypot(self.points(*k).0.1 - at.1);
        let shells = (1..self.body_count()).filter(|&k| k != but && self.has_a_shell(k));
        shells.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Runs its guest toward a point, its front ahead, into a shell or not: whether it is there.
    pub(crate) fn runs_naked(&mut self, play: &mut Play, to: Spot, speed: f32) -> bool {
        let ((x, y), at) = (self.points(0).0, play.runs[0].at);
        if (at.0 - x).hypot(at.1 - y) > 2.0 {
            self.takes_its_mark(play, 0);
        }
        play.runs[0].to = to;
        self.run_on(play, 0, speed, 5)
    }
}
