// SPDX-License-Identifier: GPL-3.0-or-later
//! Winds: they shove the player who is in their way, and wound nobody.

use super::{Arena, Zone};
use crate::structure::Rect;

/// A wind over some ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    pub zone: Zone,
    /// In cells per tick.
    pub push: (f32, f32),
    /// It blows from one tick to another.
    pub from: u64,
    pub until: u64,
    /// The room it blows in, and never pushes out of.
    pub room: Rect,
}

impl Arena {
    /// The winds that blow, or are about to.
    pub fn winds(&self) -> &[Wind] {
        &self.winds
    }

    /// Those of a room fall at once.
    pub(super) fn calm_the_winds_of(&mut self, room: Rect) {
        self.winds.retain(|w| w.room != room);
    }

    /// How far the winds push the player, in cells per tick.
    pub(super) fn blown(&self) -> (f32, f32) {
        let (x, y) = (self.player.x, self.player.y);
        let blows = |w: &&Wind| (w.from..w.until).contains(&self.tick) && w.zone.depth((x, y)) > 0.0;
        if let Some((dx, dy)) = self.drawn_in((x, y)) {
            return (dx, dy);
        }
        if let Some(whirl) = self.whirl {
            return whirl.push((x, y));
        }
        let all = self.winds.iter().filter(blows);
        let (px, py) = all.clone().fold((0.0, 0.0), |sum, w| (sum.0 + w.push.0, sum.1 + w.push.1));
        let keeps = |w: &Wind| is_in_or_its_niches(w.room, (x + 10.0 * px, y + 10.0 * py));
        if all.into_iter().all(keeps) { (px, py) } else { (0.0, 0.0) }
    }
}

/// Whether a point is in a room, the niches of its walls too.
pub(super) fn is_in_or_its_niches((left, top, right, bottom): Rect, (x, y): (f32, f32)) -> bool {
    let within = |v: f32, low: usize, high: usize| v >= low as f32 - NICHES && v < high as f32 + NICHES;
    within(x, left, right) && within(y, top, bottom)
}

/// How far into the rock around a room winds and looks go, in cells: the walls of rooms had
/// niches once, and the bosses were tuned with it.
pub(super) const NICHES: f32 = 12.0;

/// How far the wall of a room is from a point of it that way (a cell long), niches too.
pub(super) fn to_the_wall(room: Rect, (x, y): (f32, f32), (ux, uy): (f32, f32)) -> f32 {
    let [left, top] = [room.0, room.1].map(|v| v as f32 - NICHES);
    let [right, bottom] = [room.2, room.3].map(|v| v as f32 + NICHES);
    let across = if ux > 0.0 { right - x } else { left - x } / ux;
    let along = if uy > 0.0 { bottom - y } else { top - y } / uy;
    // Along an axis, the other one never ends it.
    let far = |v: f32| if v.is_finite() { v.max(0.0) } else { f32::MAX };
    far(across).min(far(along))
}
