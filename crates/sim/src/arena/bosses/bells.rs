// SPDX-License-Identifier: GPL-3.0-or-later
//! Bells of glass: one over the boss, one over the ship. They glow as they are blown; blue breaks
//! them then.

use crate::arena::Arena;
use crate::arena::panes::Pane;
use crate::arena::sand::Dust;
use crate::boss::kit::{Besides, Play};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far their rims go, out and in: his, then that of the ship.
pub(crate) const HIS: (f32, f32) = (45.0, 39.0);
pub(crate) const YOURS: (f32, f32) = (30.0, 25.0);

/// A bell, as it is drawn besides its glass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BellLook {
    pub at: Spot,
    pub radius: f32,
    /// How hot it is, from 0 to 1: only then blue breaks it.
    pub glows: f32,
    /// How near it is to break, from 0 to 1.
    pub cracks: f32,
    /// The sand in it, from 0 to 1, for one over the ship.
    pub fills: f32,
}

impl Arena {
    /// Holds the ring of a bell there; for one of two colors, red on this side of its middle, blue
    /// on the other, as he looks that way, in radians.
    pub(crate) fn hold_a_bell(&mut self, (x, y): Spot, (out, inside): (f32, f32), dust: Dust, halves: Option<f32>) {
        let ring = |keeps: &dyn Fn(Spot) -> bool, dust| {
            let mut runs = Vec::new();
            let top = (y - out).max(0.0) as usize;
            for row in top..=(y + out) as usize {
                let mut from = None;
                let left = (x - out).max(0.0) as usize;
                for column in left..=(x + out) as usize + 1 {
                    let (dx, dy) = (column as f32 + 0.5 - x, row as f32 + 0.5 - y);
                    let is_in = (inside..out).contains(&dx.hypot(dy)) && keeps((dx, dy));
                    match (is_in, from) {
                        (true, None) => from = Some(column),
                        (false, Some(first)) => {
                            runs.push((row, first, column));
                            from = None;
                        }
                        _ => {}
                    }
                }
            }
            Pane { dust, runs }
        };
        match halves {
            None => self.hold_a_pane(ring(&|_| true, dust)),
            Some(front) => {
                // Across his front: his hot heart is on the left of his drawing, that looks down.
                let (sin, cos) = front.sin_cos();
                let left = move |(dx, dy): Spot| dx * sin - dy * cos < 0.0;
                self.hold_a_pane(ring(&left, Dust::Red));
                self.hold_a_pane(ring(&move |p| !left(p), Dust::Blue));
            }
        }
    }

    /// The cold of the waves on the rim of a bell: that of the side it comes from.
    pub(crate) fn cold_on_a_circle(&self, (x, y): Spot, far: f32) -> f32 {
        let place = |k: usize| {
            let (sin, cos) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
            ((x + far * cos - 3.0).max(0.0) as usize, (y + far * sin - 3.0).max(0.0) as usize)
        };
        let mut all: Vec<f32> =
            (0..16).map(place).map(|(x, y)| self.cold_and_heat_over((x, y, x + 6, y + 6)).0).collect();
        all.sort_by(|a, b| b.total_cmp(a));
        all.iter().take(4).sum::<f32>() / 4.0
    }

    /// Whether the ship is all within so far of a point.
    pub(crate) fn has_the_ship_within(&self, (x, y): Spot, far: f32) -> bool {
        (self.player.x - x).hypot(self.player.y - y) < far
    }

    /// Whoever is under a bell that comes down is put out of it.
    pub(crate) fn put_out_of_there(&mut self, (x, y): Spot, far: f32) {
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let off = dx.hypot(dy);
        if off >= far {
            return;
        }
        let first = if off > 0.5 { dy.atan2(dx) } else { 0.0 };
        let around = (0..24).map(|k| first + if k % 2 == 0 { 0.13 } else { -0.13 } * k as f32);
        let mut places = around.map(|a| (x + (far + 1.0) * a.cos(), y + (far + 1.0) * a.sin()));
        if let Some(at) = places.find(|p| self.fits(p.0, p.1) && self.is_in_the_lair(p.0, p.1)) {
            (self.player.x, self.player.y) = at;
        }
    }

    /// One hull point, for who stayed shut in.
    pub(crate) fn choke_the_ship(&mut self, events: &mut crate::arena::Events) {
        self.hit_player((0.0, 0.0), events);
    }

    /// The bells there are now.
    pub fn bells(&self) -> Vec<BellLook> {
        match self.boss.as_ref().and_then(|b| b.besides(self.tick)) {
            Some(Besides::Bells { his, yours }) => {
                let his = his.map(|bell| BellLook { at: self.points(0).0, ..bell });
                his.into_iter().chain(yours).collect()
            }
            _ => Vec::new(),
        }
    }

    /// What a part lost comes back, down to this share of its strength lost.
    pub(crate) fn mend_down_to(&mut self, name: &'static str, share: f32) {
        let wear = self.wear_of(name);
        let parts: Vec<usize> = self.boss.as_ref().map_or(Vec::new(), |b| b.named(name).collect());
        if wear > share {
            parts.into_iter().for_each(|i| self.structures[i].mend(wear - share));
        }
    }
}

/// How `Play` keeps the cold a bell took, in millionths.
pub(crate) fn takes_cold(play: &mut Play, bell: usize, cold: f32) -> f32 {
    let took = play.acts[bell] as f32 / 1e6 * 0.995 + cold;
    play.acts[bell] = (took * 1e6) as u64;
    took
}
