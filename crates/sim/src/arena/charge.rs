// SPDX-License-Identifier: GPL-3.0-or-later
//! Wells, that hold a wave no cannon makes, and the charge the player takes there: one
//! at a time, let go where they aim. A well fills again a little after.

use super::{Arena, Events, Unit};
use crate::Burst;
use crate::tuning::{BURST_AMPLITUDE, BURST_CYCLES, CHARGE_LASTS, WELL_FILLS, WELL_RADIUS};
use crate::weapon::beam_aperture;

/// A well of the map: flat on the ground, one flies over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Well {
    /// Its middle, in map cells.
    pub at: (f32, f32),
    /// The wavelength it holds.
    pub color: f32,
}

/// What the player carries.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Carried {
    /// The well it comes from, by number.
    well: usize,
    color: f32,
    until: u64,
}

impl Arena {
    /// The wells, and how full each one is, 0 to 1: one can only take from a full one.
    pub fn wells(&self) -> impl Iterator<Item = (Well, f32)> + '_ {
        self.wells.iter().enumerate().map(|(k, &(well, full_at))| {
            let taken = self.carried.is_some_and(|c| c.well == k);
            let left = full_at.saturating_sub(self.tick) as f32 / WELL_FILLS as f32;
            (well, if taken { 0.0 } else { 1.0 - left.min(1.0) })
        })
    }

    /// The color of the charge the player carries, and the share of its time left.
    pub fn charge(&self) -> Option<(f32, f32)> {
        self.carried.map(|c| (c.color, c.until.saturating_sub(self.tick) as f32 / CHARGE_LASTS as f32))
    }

    /// The well the player could take from now, if any.
    pub fn well_in_reach(&self) -> Option<Well> {
        self.reach().map(|k| self.wells[k].0).filter(|_| self.carried.is_none())
    }

    fn reach(&self) -> Option<usize> {
        let near = |w: &Well| (w.at.0 - self.player.x).hypot(w.at.1 - self.player.y) < WELL_RADIUS;
        self.wells.iter().position(|(well, full_at)| near(well) && self.tick >= *full_at)
    }

    /// Jars are empty at first.
    pub(super) fn empty_the_jars(&mut self) {
        for k in (0..self.wells.len()).filter(|&k| self.is_a_jar(k)).collect::<Vec<_>>() {
            self.wells[k].1 = u64::MAX;
        }
    }

    /// The action key: takes the charge of the well that is there, or lets go the one
    /// carried, a wave as wide as red and as high as blue, whatever its color.
    pub(super) fn act(&mut self, tick: u64, events: &mut Events) {
        // One thing in hand, one key: no room has two of a well, a lantern and a tub.
        if self.act_on_a_lamp(events) || self.act_on_a_tub(events) {
            return;
        }
        if let Some(charge) = self.carried {
            self.let_go(self.player, charge.color);
            self.late.keep(charge.color);
            self.put_out_the_charge();
            events.let_go = true;
        } else if let Some(well) = self.reach() {
            let color = self.wells[well].0.color;
            self.carried = Some(Carried { well, color, until: tick + CHARGE_LASTS });
            events.taken = true;
        }
    }

    /// A charge of this color, let go by this ship.
    pub(super) fn let_go(&mut self, ship: Unit, color: f32) {
        let (x, y) = self.muzzle_of(&ship, 0);
        let x = (x.max(0.0) as usize).min(self.width - 1);
        let y = (y.max(0.0) as usize).min(self.height - 1);
        let beam = Burst::beam(x, y, color, ship.aim, beam_aperture(color));
        self.medium.emit(Burst { amplitude: BURST_AMPLITUDE, cycles: BURST_CYCLES, ..beam });
    }

    /// The charge goes out by itself after a while; the player hit, it goes off all
    /// around, once.
    pub(super) fn run_charge(&mut self, tick: u64, events: &Events) {
        let Some(charge) = self.carried else { return };
        if events.hit {
            let (x, y) = (self.player.x as usize, self.player.y as usize);
            let around = Burst::point(x, y, charge.color);
            self.medium.emit(Burst { amplitude: BURST_AMPLITUDE, cycles: BURST_CYCLES, ..around });
        }
        if events.hit || tick >= charge.until {
            self.put_out_the_charge();
        }
    }

    /// The charge is gone; its well fills again.
    pub(crate) fn put_out_the_charge(&mut self) {
        if let Some(charge) = self.carried.take() {
            // Only lightning fills a jar.
            let jar = self.is_a_jar(charge.well);
            self.wells[charge.well].1 = if jar { u64::MAX } else { self.tick + WELL_FILLS };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::VIOLET;

    /// A well under the ship, and a violet trigger a little farther.
    fn arena() -> Arena {
        let trigger = Structure::trigger((250, 138, 274, 162), VIOLET, 0);
        let mut map = Map::one_screen((92.0, 150.0), vec![trigger]);
        map.wells = vec![Well { at: (92.0, 150.0), color: VIOLET }];
        Arena::from_map(&map)
    }

    const ACT: Input = Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (1.0, 0.0), bomb: false, action: true };

    #[test]
    fn a_charge_is_taken_and_let_go_where_one_aims() {
        let mut a = arena();
        assert!(a.well_in_reach().is_some());
        assert!(a.step(ACT).taken && a.charge().is_some_and(|(color, _)| color == VIOLET));
        assert!(a.well_in_reach().is_none() && a.wells().all(|(_, full)| full == 0.0), "one at a time");
        assert!(a.step(ACT).let_go && a.charge().is_none());
        let on = (0..720).any(|_| !a.step(Input::default()).triggered.is_empty());
        assert!(on, "it sets off the violet trigger");
        (0..WELL_FILLS).for_each(|_| drop(a.step(Input::default())));
        assert!(a.well_in_reach().is_some(), "full again");
    }

    #[test]
    fn it_goes_out_after_a_while_and_with_the_ship() {
        let mut a = arena();
        a.step(ACT);
        (0..CHARGE_LASTS + 1).for_each(|_| drop(a.step(Input::default())));
        assert!(a.charge().is_none() && a.well_in_reach().is_none(), "the well fills first");
        (0..WELL_FILLS).for_each(|_| drop(a.step(Input::default())));
        assert!(a.step(ACT).taken);
        a.put_player((92.0, 150.0));
        assert!(a.charge().is_none());
    }

    #[test]
    fn it_goes_off_around_a_ship_that_is_hit() {
        let mut a = arena();
        a.step(ACT);
        a.run_charge(a.tick(), &Events { hit: true, ..Events::default() });
        assert!(a.charge().is_none());
        (0..120).for_each(|_| drop(a.step(Input::default())));
        // As far behind the ship as before it.
        let high = |x: usize| (0..12).map(|k| a.value(x + 4 * k, 150).abs()).fold(0.0, f32::max);
        let around = [high(20), high(130)];
        assert!(around.iter().all(|&v| v > 0.02), "{around:?}");
    }

    #[test]
    fn far_from_a_well_the_key_does_nothing() {
        let mut a = arena();
        a.move_player_to((160.0, 150.0));
        let events = a.step(ACT);
        assert!(!events.taken && !events.let_go && a.charge().is_none());
    }
}
