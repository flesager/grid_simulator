// SPDX-License-Identifier: GPL-3.0-or-later
//! A magic lantern against its wall: the slide before its mouths, the light it throws, the picture
//! that comes out of it.

use super::stinger::turned;
use crate::arena::panes::Pane;
use crate::arena::sand::Dust;
use crate::arena::{Arena, Events, Zone};
use crate::boss::drawing::MIRRORED;

/// A point, in cells, front downward from that of the lantern.
type Spot = (f32, f32);

/// Where the middle of each of its three mouths is across, how far before it the slide runs, and
/// half of how wide and how thick a pane is.
const MOUTHS: [f32; 3] = [-44.0, 0.0, 44.0];
const SLIDE: f32 = 24.0;
const HALF: Spot = (20.0, 3.0);
/// Its slide, over and over.
const PANES: [Dust; 5] = [Dust::Red, Dust::Blue, Dust::Plain, Dust::Red, Dust::Blue];

/// What is before a mouth once the slide has gone so many panes on.
pub(crate) fn pane_before(mouth: usize, gone: usize) -> Dust {
    PANES[(mouth + PANES.len() - gone % PANES.len()) % PANES.len()]
}

impl Arena {
    /// From a point of its drawing, front downward, to the map.
    fn before_it(&self, spot: Spot) -> Spot {
        let (at, angle) = self.points(0);
        let (dx, dy) = turned(spot, angle);
        (at.0 + dx, at.1 + dy)
    }

    /// Holds its slide before its mouths, so many panes on.
    pub(crate) fn hold_the_slide(&mut self, gone: usize) {
        for (k, x) in MOUTHS.into_iter().enumerate() {
            let (a, b) = (self.before_it((x - HALF.0, SLIDE - HALF.1)), self.before_it((x + HALF.0, SLIDE + HALF.1)));
            let cell = |v: f32| v.round().max(0.0) as usize;
            let bounds = (cell(a.0.min(b.0)), cell(a.1.min(b.1)), cell(a.0.max(b.0)), cell(a.1.max(b.1)));
            self.hold_a_pane(Pane::of_box(bounds, pane_before(k, gone)));
        }
    }

    /// Whoever got behind its slide as it slept is put before it.
    pub(crate) fn out_of_its_mouths(&mut self) {
        let ((x, y), angle) = self.points(0);
        let (across, ahead) = (turned((1.0, 0.0), angle), turned((0.0, 1.0), angle));
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let (aside, far) = (dx * across.0 + dy * across.1, dx * ahead.0 + dy * ahead.1);
        let clear = SLIDE + HALF.1 + 5.0;
        let behind = (SLIDE - 26.0..clear).contains(&far);
        if behind && MOUTHS.iter().any(|m| (aside - m).abs() < HALF.0 + 3.0) {
            (self.player.x, self.player.y) = self.before_it((aside, clear));
        }
    }

    /// Its light will fall before each mouth, to the other wall, in so many ticks.
    pub(crate) fn throw_its_light(&mut self, half: f32, after: u64) {
        let (wide, high) = self.size_of_the_lair();
        for x in MOUTHS {
            let (from, to) = (self.before_it((x, SLIDE + 6.0)), self.before_it((x, wide.max(high))));
            let to = self.on_to_the_wall(from, to);
            self.call_strike(Zone::Lane { from, to, half }, after);
        }
    }

    /// Where its picture comes out, for one that runs across at the player, and where it goes: from
    /// the left of its drawing or from the right.
    pub(crate) fn way_of_the_picture(&self, from_the_left: bool) -> (Spot, Spot) {
        let (at, angle) = self.points(0);
        let (across, ahead) = (turned((1.0, 0.0), angle), turned((0.0, 1.0), angle));
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        // At their height, clear of its slide.
        let far = (dx * ahead.0 + dy * ahead.1).max(SLIDE + 30.0);
        let row = (at.0 + far * ahead.0, at.1 + far * ahead.1);
        let way = if from_the_left { 1.0 } else { -1.0 };
        let end = |k: f32| {
            let to = (row.0 + 1000.0 * k * across.0, row.1 + 1000.0 * k * across.1);
            self.spot_for(1, self.on_to_the_wall(row, to))
        };
        (end(-way), end(way))
    }

    /// Its picture is there, and runs that way.
    pub(crate) fn show_the_picture(&mut self, at: Spot, from_the_left: bool, events: &mut Events) {
        let pose = if from_the_left { 0 } else { MIRRORED };
        if self.has_a_body(1) {
            let push = |by: f32| (by * (self.player.x - at.0).signum(), by * (self.player.y - at.1).signum());
            let pushes = [2.0, 5.0, 10.0, 18.0].map(push);
            self.place_bodies(&[(1, at, pose)], pushes);
            self.run_over(1, events);
        } else {
            self.show_a_body(1, 0, pose);
            self.place_bodies(&[(1, at, pose)], [(0.0, 0.0), (0.0, 12.0), (0.0, -12.0), (12.0, 0.0), (-12.0, 0.0)]);
        }
    }
}
