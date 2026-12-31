// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of the survival mode: one large den, whose packs are dealt again at each wave. Each
//! pack comes out of one burrow, far enough from the ship; from the nearest ones, one after the
//! other, for who stays in one place. A few rules are the field's own: both keys at once do not do
//! for all, water and sand go back to what they were, a lamp helps who fights by its light. And two of
//! its enemies are met nowhere else: the bell toad, that rings its color as it breaks, for who waited
//! until its weasels are near it; the ermine, that changes its coat.

use super::dens::{Pack, Tempo, next_coat};
use super::sand::SandState;
use super::{Absorbed, Arena, EmberHeat, Shot};
use crate::rng::Rng;
use crate::tuning::{
    BLENDED, BLENDS_FOR, ENEMY_SPEED, ERMINE_CHANGES, ERMINE_COAT, FIELD_HEAPS_UP, FIELD_NO_WAY, HUNT_APART,
    HUNT_CAMPS, HUNT_CAMPS_FOR, LAMP_BLOWN, LAMP_HELPS, LAMP_SHINES, SHOT_LEVELS, TOAD_RINGS,
};
use crate::waves::EnemyKind;
use std::collections::VecDeque;

/// Where the packs of a field come from.
#[derive(Clone, Debug)]
pub(super) struct Hunt {
    rng: Rng,
    /// The burrow the last pack came out of.
    last: Option<usize>,
    /// Where the ship has been staying, and since when.
    stays: ((f32, f32), u64),
    /// Since when nobody has had a way to the ship.
    no_way: Option<u64>,
    /// The shots fired lately, and by which cannon.
    shots: VecDeque<(u64, usize)>,
}

/// An ermine about to change its coat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChangingErmine {
    /// Its body, by number.
    pub body: usize,
    /// The coat it is about to have.
    pub next: f32,
    /// How near that is, from 0 to 1.
    pub near: f32,
}

impl Arena {
    /// Makes this map a field of the survival mode, its burrows drawn from `seed`.
    pub(crate) fn make_a_field(&mut self, seed: u64) {
        assert_eq!(self.dens.len(), 1, "a field is one den");
        let at = (self.player.x, self.player.y);
        self.hunt = Some(Hunt {
            rng: Rng::new(seed),
            last: None,
            stays: (at, self.tick),
            no_way: None,
            shots: VecDeque::new(),
        });
    }

    /// Whether it is a field of the survival mode.
    pub fn is_a_field(&self) -> bool {
        self.hunt.is_some()
    }

    /// The packs of a wave, that come with this tempo: after those of the last one if some are left.
    pub(crate) fn deal_a_wave(&mut self, packs: &[Pack], tempo: Tempo) {
        if self.is_the_wave_over() {
            self.dens[0].bury();
        }
        self.dens[0].deal(packs, tempo);
    }

    /// Whether all those of the field are dead, those to come too.
    pub(crate) fn is_the_wave_over(&self) -> bool {
        self.dens.first().is_none_or(|d| self.packs_of(d).all(|(_, dead)| dead))
    }

    /// Whether all the packs of the wave came out.
    pub(crate) fn are_all_out(&self) -> bool {
        self.dens.first().is_none_or(|d| d.next_pack().is_none())
    }

    /// Who structure `i` is, or was as it broke, if it lives in a den, and whether it rammed the
    /// ship.
    pub(crate) fn who_is(&self, i: usize) -> Option<(EnemyKind, bool)> {
        self.dens.iter().find_map(|d| d.who_is(i))
    }

    /// In a field, the burrow the next pack comes out of, as soon as it glows.
    pub(super) fn choose_a_mouth(&mut self, k: usize, tick: u64) {
        let Some(mut hunt) = self.hunt.take() else { return };
        let (px, py) = (self.player.x, self.player.y);
        let camps = tick >= hunt.stays.1 + HUNT_CAMPS_FOR;
        let d = &self.dens[k];
        if d.mouth.is_none() && d.next_at.is_some_and(|at| at <= tick + d.tempo.warns) {
            let far = |m: usize| {
                let (x, y) = d.den.burrows[m].at;
                (x - px).hypot(y - py)
            };
            let others = (0..d.den.burrows.len()).filter(|&m| Some(m) != hunt.last);
            let mut free: Vec<usize> = others.clone().filter(|&m| far(m) > HUNT_APART).collect();
            free.sort_by(|&a, &b| far(a).total_cmp(&far(b)));
            if camps {
                // No waiting for the others.
                free.truncate(1);
            }
            let mouth = if free.is_empty() { others.max_by(|&a, &b| far(a).total_cmp(&far(b))) } else { None };
            let mouth = mouth.or_else(|| Some(free[hunt.rng.below(free.len())]));
            hunt.last = mouth;
            self.dens[k].mouth = mouth;
        }
        self.hunt = Some(hunt);
    }

    /// Whether the player has been staying in one place: packs come from the nearest burrows, and run.
    pub(crate) fn camps(&self) -> bool {
        self.hunt.as_ref().is_some_and(|h| self.tick >= h.stays.1 + HUNT_CAMPS_FOR)
    }

    /// The ship is somewhere else at once: it has not been staying there.
    pub(super) fn starts_anew(&mut self) {
        let (at, tick) = ((self.player.x, self.player.y), self.tick);
        if let Some(hunt) = &mut self.hunt {
            (hunt.stays, hunt.no_way) = ((at, tick), None);
            // Nor is anybody to do again what was done before it left.
            self.late.forget();
        }
    }

    /// In a field, sees where the ship stays, and that nobody is out of reach: if no enemy has had a
    /// way to the ship for a while, or if it is dug in, all that the player can shut it with goes: water
    /// freezes again, and what sand is round the ship lies flat.
    pub(super) fn watch_the_field(&mut self, tick: u64, fired: &[Shot]) {
        let at = (self.player.x, self.player.y);
        let Some(hunt) = &mut self.hunt else { return };
        hunt.shots.extend(fired.iter().map(|shot| (tick, shot.cannon)));
        while hunt.shots.front().is_some_and(|shot| shot.0 + BLENDS_FOR < tick) {
            hunt.shots.pop_front();
        }
        let ((x, y), _) = hunt.stays;
        if (x - at.0).hypot(y - at.1) > HUNT_CAMPS {
            hunt.stays = (at, tick);
        }
        let hunters = self.structures.iter().filter(|s| s.is_enemy() && !s.is_broken());
        let mut ways = hunters.map(|s| self.flow.has_a_way(s.center())).peekable();
        let shut = ways.peek().is_some() && ways.all(|has_one| !has_one) || self.is_dug_in();
        let hunt = self.hunt.as_mut().expect("a field");
        let since = *hunt.no_way.get_or_insert(tick);
        if !shut {
            hunt.no_way = None;
        } else if tick >= since + FIELD_NO_WAY {
            hunt.no_way = None;
            self.freeze_again(true);
            for room in self.dens.iter().map(|d| d.den.room).collect::<Vec<_>>() {
                self.turn_sand(room, SandState::Litter, |p| (p.0 - at.0).hypot(p.1 - at.1) < FIELD_HEAPS_UP);
            }
        }
    }

    /// Whether the ship is in a hole in the sand while there are enemies: they go as far as the heap, not
    /// into it, though there is a way to the block beside.
    fn is_dug_in(&self) -> bool {
        const BESIDE: f32 = 12.0;
        let (x, y) = (self.player.x, self.player.y);
        let from = |v: f32| (v - BESIDE).max(0.0) as usize;
        let round = (from(x), from(y), (x + BESIDE) as usize, (y + BESIDE) as usize);
        self.enemies_left() > 0 && self.flow.is_in_a_nook() && self.is_in_sand(round)
    }

    /// Broken glass, and nothing else, where that holds.
    #[cfg(test)]
    pub(crate) fn lay_flat(&mut self, there: impl Fn((f32, f32)) -> bool) {
        let room = self.dens[0].den.room;
        self.turn_sand(room, SandState::Litter, there);
    }

    /// All its sand is glass.
    #[cfg(test)]
    pub(crate) fn turn_to_glass(&mut self) {
        let room = self.dens[0].den.room;
        self.turn_sand(room, SandState::Glass, |_| true);
    }

    /// Structure `i` goes down, as if ice melted under it.
    #[cfg(test)]
    pub(crate) fn sink(&mut self, i: usize) {
        let at = self.structures[i].bounds();
        self.drown(&[at], &mut super::Events::default());
    }

    /// Between two waves: the wind heaps up again all the sand that is far from the ship.
    pub(crate) fn heap_up_again(&mut self) {
        let at = (self.player.x, self.player.y);
        for room in self.dens.iter().map(|d| d.den.room).collect::<Vec<_>>() {
            self.turn_sand(room, SandState::Heap, |p| (p.0 - at.0).hypot(p.1 - at.1) > FIELD_HEAPS_UP);
        }
    }

    /// How high the wave of structure `i` is as it breaks, if it is a bell toad, as much higher as those
    /// of its wave are tougher (what a wave does goes as the square of its height): not one that threw
    /// itself on the ship, nor one that drowned.
    pub(super) fn rings_a_bell(&self, i: usize) -> Option<f32> {
        let level = SHOT_LEVELS.iter().position(|&l| Some(l) == self.structures[i].color())?;
        let rings = self.dens.iter().find(|d| d.who_is(i) == Some((EnemyKind::Toad, false)))?;
        Some(TOAD_RINGS[level] * rings.tempo.tough.sqrt())
    }

    /// The bell toad they walked with is dead: those that are left run.
    pub(super) fn lets_its_weasels_run(&mut self, i: usize) {
        if self.who_is(i).is_none_or(|who| who.0 != EnemyKind::Toad) {
            return;
        }
        let company = self.dens.iter().flat_map(|d| d.company_of(i).map(|j| (j, d.tempo.speed(ENEMY_SPEED))));
        for (j, speed) in company.filter(|c| !self.structures[c.0].is_broken()).collect::<Vec<_>>() {
            self.structures[j] = self.structures[j].clone().with_speed(speed);
        }
    }

    /// The ermines about to change their coat.
    pub fn changing_ermines(&self) -> impl Iterator<Item = ChangingErmine> + '_ {
        let all = self.dens.iter().flat_map(|d| d.ermines(self.tick));
        all.filter(|&(i, _)| !self.structures[i].is_broken()).filter_map(|(i, wears)| {
            let left = ERMINE_COAT - wears % ERMINE_COAT;
            let color = self.structures[i].color()?;
            let near = 1.0 - left as f32 / ERMINE_CHANGES as f32;
            (left <= ERMINE_CHANGES).then(|| ChangingErmine { body: i, next: next_coat(color), near })
        })
    }

    pub(super) fn changes_its_coat(&self, i: usize) -> bool {
        self.changing_ermines().any(|e| e.body == i)
    }

    /// Ermines change their coat, each on its own clock.
    pub(super) fn run_the_ermines(&mut self, tick: u64) {
        let all = self.dens.iter().flat_map(|d| d.ermines(tick + 1));
        let due = all.filter(|(_, wears)| wears.is_multiple_of(ERMINE_COAT)).map(|one| one.0);
        for i in due.filter(|&i| !self.structures[i].is_broken()).collect::<Vec<_>>() {
            if let Some(color) = self.structures[i].color() {
                self.structures[i].recolor(next_coat(color));
            }
        }
    }

    /// What an enemy of a field takes in: little blue or red from both keys at once, that make
    /// green; more by the light of a lamp.
    pub(super) fn felt_in_the_field(&self, i: usize, absorbed: Absorbed) -> Absorbed {
        let s = &self.structures[i];
        if self.hunt.is_none() || absorbed.energy == 0.0 || !s.is_enemy() {
            return absorbed;
        }
        let pure = s.color().is_some_and(|c| c == SHOT_LEVELS[0] || c == SHOT_LEVELS[2]);
        let share = if pure && self.blends() { BLENDED } else { 1.0 };
        let light = if self.is_in_lamplight(s.center()) { LAMP_HELPS } else { 1.0 };
        Absorbed { energy: absorbed.energy * share * light, ..absorbed }
    }

    /// Whether both cannons have been firing by turns lately: one of them before and after the other.
    /// Going from a color to the next is no such thing.
    fn blends(&self) -> bool {
        let shots = self.hunt.iter().flat_map(|h| &h.shots).map(|shot| shot.1);
        let turns = shots.clone().zip(shots.skip(1)).filter(|(a, b)| a != b).count();
        turns > 1
    }

    /// Where the lamps that burn in a field are.
    pub fn lamplights(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        let embers = self.embers().filter(|_| self.hunt.is_some());
        embers.filter(|e| matches!(e.heat, EmberHeat::Lamp { lit: true, .. })).map(|e| self.structures[e.body].center())
    }

    fn is_in_lamplight(&self, (x, y): (f32, f32)) -> bool {
        self.lamplights().any(|at| (at.0 - x).hypot(at.1 - y) < LAMP_SHINES)
    }

    /// Whether a blue enemy of a field is so near a lamp there that it blows it out.
    pub(super) fn is_blown_by_an_enemy(&self, (x, y): (f32, f32)) -> bool {
        let is_near = |at: (f32, f32)| (at.0 - x).hypot(at.1 - y) < LAMP_BLOWN;
        let blue = |c: Option<f32>| c == Some(SHOT_LEVELS[0]);
        let mut all = self.structures.iter().filter(|s| s.is_enemy() && !s.is_broken());
        self.hunt.is_some() && all.any(|s| blue(s.color()) && is_near(s.center()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::structure::middle;
    use crate::waves::enemy;

    #[test]
    fn nobody_stays_out_of_reach_on_a_floe() {
        let mut a = Arena::from_map(&crate::path_gen::field(4, 5).expect("the North"));
        a.make_a_field(1);
        a.still_the_waves();
        let lake: Vec<_> = a.ice().map(|b| middle(b.bounds)).collect();
        // The one with the most ice around it.
        let around = |p: &(f32, f32)| lake.iter().filter(|b| (b.0 - p.0).hypot(b.1 - p.1) < 46.0).count();
        let (x, y) = *lake.iter().max_by_key(|p| around(p)).expect("a lake");
        a.move_player_to((x, y));
        let room = a.dens[0].den.room;
        // Nothing but water around: whoever comes stops at its edge.
        let melted = a.turn_blocks(room, false, |b| (12.0..46.0).contains(&(b.0 - x).hypot(b.1 - y)));
        assert!(melted > 60, "{melted}");
        a.add_structure(enemy(EnemyKind::Weasel, (x as usize - 100, y as usize), SHOT_LEVELS[0], 1, 0));
        let reached = (0..180 * 20).find(|_| a.step(Input::default()).hit);
        assert!(reached.is_some_and(|t| t > FIELD_NO_WAY as usize), "once all is frozen again: {reached:?}");
    }

    #[test]
    fn who_stays_in_one_place_gets_the_nearest_burrows() {
        let mut a = Arena::from_map(&crate::path_gen::field(1, 5).expect("the village"));
        a.make_a_field(1);
        a.still_the_waves();
        a.add_hull(1000);
        a.deal_a_wave(
            &[Pack::Sprats(SHOT_LEVELS[0]); 40],
            Tempo { crowd: 100, wakes: 270, every: 300, few: 1, warns: 270, ..Tempo::default() },
        );
        let from = (a.player().x, a.player().y);
        let near = |a: &Arena| {
            let mut all: Vec<f32> = a.burrows().map(|b| (b.0.at.0 - from.0).hypot(b.0.at.1 - from.1)).collect();
            all.retain(|&far| far > HUNT_APART);
            all.sort_by(f32::total_cmp);
            all[1]
        };
        let lit = |a: &Arena| a.burrows().find(|b| b.1.is_some()).map(|b| b.0.at);
        let mut late = Vec::new();
        for t in 0..180 * 40 {
            a.step(Input::default());
            if let Some(at) = lit(&a).filter(|at| t > HUNT_CAMPS_FOR + 400 && late.last() != Some(at)) {
                late.push(at);
            }
        }
        assert!(late.len() > 4, "{late:?}");
        let nearest = near(&a);
        assert!(late.iter().all(|at| (at.0 - from.0).hypot(at.1 - from.1) <= nearest + 1.0), "{late:?}");
    }
}
