// SPDX-License-Identifier: GPL-3.0-or-later
//! Holding the player: they go where who holds them goes, and only aim and fire. A hold is
//! said again every tick, or it is over.

use crate::arena::Arena;
use crate::boss::drawing::MIRRORED;
use crate::boss::{BossKind, Mood};

/// How fast one is drawn in from the doorway, in cells per tick.
const DRAWN_IN: f32 = 0.6;

/// Water that turns round a point: how fast it goes in and round by it, in cells per tick, the
/// slower the farther, down to nothing `reaches` cells off.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Whirl {
    pub at: (f32, f32),
    pub inward: f32,
    /// The way what is drawn turns, on the screen: from the right to the bottom.
    pub round: f32,
    pub reaches: f32,
}

impl Whirl {
    /// How it pushes who is there.
    pub fn push(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let (dx, dy) = (x - self.at.0, y - self.at.1);
        let far = dx.hypot(dy).max(1.0);
        let less = (1.0 - far / self.reaches).clamp(0.0, 1.0).sqrt();
        let (inward, round) = (self.inward * less, self.round * less);
        ((-dx * inward - dy * round) / far, (-dy * inward + dx * round) / far)
    }
}

impl Arena {
    /// The water that turns round the boss, if it does.
    pub fn whirlpool(&self) -> Option<Whirl> {
        self.whirl
    }

    /// The water of all its room turns round the boss, for a tick.
    pub(crate) fn whirl_round_the_boss(&mut self, whirl: Whirl) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let (across, down) = ((room.2 - room.0) as f32, (room.3 - room.1) as f32);
        let at = self.points(0).0;
        self.whirl = Some(Whirl { at, reaches: 0.8 * across.hypot(down), ..whirl });
    }

    /// Whether something holds the player, who only aims and fires then.
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// Whether the player is that near to it, on the ground.
    pub(crate) fn is_touched(&self, near: f32) -> bool {
        self.held.is_none() && self.is_by_its_parts(near)
    }

    /// Holds the player there on one of its bodies, so far from the point it turns round as it
    /// is drawn: they go with it, and only aim and fire.
    pub(crate) fn hold_the_player_on(&mut self, body: usize, (sx, sy): (f32, f32)) {
        let ((x, y), angle) = self.boss_body(body).expect("a boss");
        let mirrored = self.boss.as_ref().expect("a boss").bodies[body].pose >= MIRRORED;
        let (sin, cos) = angle.sin_cos();
        let sx = if mirrored { -sx } else { sx };
        self.held = Some((x + sx * cos - sy * sin, y + sx * sin + sy * cos));
    }

    /// Where a boss that leaves no shelter in the way in draws who is still there, if it fights:
    /// into its room, slower than one flies: who wants to leave does.
    pub(in crate::arena) fn drawn_in(&self, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        let (boss, room) = (self.boss.as_ref()?, self.lair.as_ref()?.room);
        let fights = matches!(boss.mood, Mood::Fighting(_)) && self.held.is_none();
        let clears = matches!(boss.kind, BossKind::Kit(recipe) if recipe.room.clears_the_door);
        let toward = |v: f32, low: usize, high: usize| (low as f32 - v).max(0.0) - (v - high as f32).max(0.0);
        let (dx, dy) = (toward(x, room.0, room.2), toward(y, room.1, room.3));
        let far = dx.hypot(dy);
        (fights && clears && far > 0.0).then(|| (DRAWN_IN * dx / far, DRAWN_IN * dy / far))
    }
}
