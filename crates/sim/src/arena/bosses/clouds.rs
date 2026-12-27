// SPDX-License-Identifier: GPL-3.0-or-later
//! A body of a boss that goes up into a cloud and comes down out of it: up there only a glow tells
//! where it is.

use crate::arena::Arena;
use crate::boss::drawing::pose_of;

/// A point of the map, in cells.
type Spot = (f32, f32);

impl Arena {
    /// It is out of reach from now on, over where it was.
    pub(crate) fn goes_aloft(&mut self, body: usize) {
        self.leave_the_ground(body);
    }

    /// Up there, it goes toward a point, so fast.
    pub(crate) fn drift_aloft(&mut self, body: usize, to: Spot, speed: f32) {
        // Whole cells at a time, one tick in so many.
        const EVERY: u64 = 4;
        let ((x, y), pose) = (self.points(body).0, self.boss.as_ref().expect("a boss").bodies[body].pose);
        let far = (to.0 - x).hypot(to.1 - y);
        if !self.is_body_aloft(body) || !self.tick.is_multiple_of(EVERY) || far < 3.0 {
            return;
        }
        let by = (speed * EVERY as f32).min(far);
        let at = (x + by * (to.0 - x) / far, y + by * (to.1 - y) / far);
        self.fly_there(body, self.within_the_walls(at, 40.0), pose);
    }

    /// It is down there at once, its front to a point: that place was made for it.
    pub(crate) fn lands_facing(&mut self, body: usize, at: Spot, front: Spot) {
        if !self.is_body_aloft(body) {
            self.leave_the_ground(body);
        }
        self.fly_there(body, at, pose_of((front.1 - at.1).atan2(front.0 - at.0)));
        self.come_down_there(body);
    }

    /// Where the boss glows in the cloud over its room, if it does.
    pub fn glows_at(&self) -> Option<Spot> {
        let climbs = self.recipe_in_play()?.climbs && self.is_body_aloft(0);
        climbs.then(|| self.points(0).0)
    }
}
