// SPDX-License-Identifier: GPL-3.0-or-later
//! The field of the survival mode: one large den, whose packs are dealt again at each wave. Each
//! pack comes out of one burrow, far enough from the ship; from the nearest ones, one after the
//! other, for who stays in one place. A few rules are the field's own: both keys at once do not do
//! for all, water and sand go back to what they were, a lamp helps who fights by its light. And two of
//! its enemies were first met there: the bell toad, that rings its color as it breaks, for who waited
//! until its weasels are near it; the ermine, that changes its coat.

use super::dens::{Pack, Tempo, next_coat};
use super::sand::SandState;
use super::{Absorbed, Arena, EmberHeat, Shot};
use crate::rng::Rng;
use crate::tuning::{
    BLENDED, BLENDS_FOR, ENEMY_SPEED, ERMINE_CHANGES, ERMINE_COAT, FIELD_HEAPS_UP, FIELD_NO_WAY, HUNT_APART,
    HUNT_CAMPS, HUNT_CAMPS_FOR, HUNT_HIDES, HUNT_TOUCHES, HUNT_TOUCHES_AT_MOST, HUNT_TOUCHES_MORE, LAMP_BLOWN,
    LAMP_HELPS, LAMP_SHINES, SHOT_LEVELS, TOAD_RINGS, VIOLET, YELLOW,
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
    /// The same, much nearer.
    hides: ((f32, f32), u64),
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
            hides: (at, self.tick),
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

    /// The step that takes structure `i` of the field onto the ship, once it is beside it: the way round by
    /// blocks may lead it off, where two in a corner stop each other. And whether it is so near that it
    /// touches it, even if a rock or another stops it there: from a little farther as time goes, on a ship
    /// that hides and that nobody reaches.
    pub(super) fn onto_the_ship(&self, i: usize) -> Option<((i64, i64), bool)> {
        const BESIDE: usize = 6;
        if !self.is_a_field() || self.spares_the_ship(i) {
            return None;
        }
        let ((x0, y0, x1, y1), (a0, b0, a1, b1)) = (self.structures[i].bounds(), self.player_cells());
        let (is_over, is_level) = (x0 < a1 && a0 < x1, y0 < b1 && b0 < y1);
        if is_over && is_level {
            // The corner of its box is in the ship's, its shape is not: as near as can be.
            let ((x, y), (px, py)) = (self.structures[i].center(), (self.player.x, self.player.y));
            let way = |from: f32, to: f32| if to < from { -1 } else { 1 };
            let is_wide = (px - x).abs() > (py - y).abs();
            return Some((if is_wide { (way(x, px), 0) } else { (0, way(y, py)) }, true));
        }
        // How far from the end of one to the start of the other, if it is that way.
        let ways = [
            (is_over, b0.checked_sub(y1), (0, 1)),
            (is_over, y0.checked_sub(b1), (0, -1)),
            (is_level, a0.checked_sub(x1), (1, 0)),
            (is_level, x0.checked_sub(a1), (-1, 0)),
        ];
        let near = ways.into_iter().filter(|way| way.0).find_map(|(_, gap, step)| Some((gap?, step)));
        let since = self.safe_until.max(self.hunt.as_ref()?.hides.1 + HUNT_CAMPS_FOR);
        let unreached = if self.hides() { self.tick.saturating_sub(since) } else { 0 };
        let touches = (HUNT_TOUCHES + (unreached / HUNT_TOUCHES_MORE) as usize).min(HUNT_TOUCHES_AT_MOST);
        near.filter(|way| way.0 < BESIDE.max(touches)).map(|(gap, step)| (step, gap < touches))
    }

    /// Those of the field in a color no key has, and which: yellow, that only both voices break, unless
    /// through leaves of their color, or violet, that only plates send.
    pub fn strangers(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        let all = self.structures.iter().enumerate().filter(|(_, s)| self.is_a_field() && s.is_enemy());
        let colors = all.filter(|(_, s)| !s.is_broken()).filter_map(|(i, s)| Some((i, s.color()?)));
        colors.filter(|&(_, color)| color == YELLOW || color == VIOLET)
    }

    /// Whether the player has been staying in one place: packs come from the nearest burrows, and run.
    pub(crate) fn camps(&self) -> bool {
        self.hunt.as_ref().is_some_and(|h| self.tick >= h.stays.1 + HUNT_CAMPS_FOR)
    }

    /// Whether the player hardly moved for as long, in a corner or behind who shoves: nobody spares them
    /// any more. One who fights in a small circle does not hide.
    pub(super) fn hides(&self) -> bool {
        self.hunt.as_ref().is_some_and(|h| self.tick >= h.hides.1 + HUNT_CAMPS_FOR)
    }

    /// The ship is somewhere else at once: it has not been staying there.
    pub(super) fn starts_anew(&mut self) {
        let (at, tick) = ((self.player.x, self.player.y), self.tick);
        if let Some(hunt) = &mut self.hunt {
            (hunt.stays, hunt.hides, hunt.no_way) = ((at, tick), (at, tick), None);
            // Nor is anybody to do again what was done before it left.
            self.late.forget();
            self.call_the_hands_back();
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
        for (place, near) in [(&mut hunt.stays, HUNT_CAMPS), (&mut hunt.hides, HUNT_HIDES)] {
            let ((x, y), _) = *place;
            if (x - at.0).hypot(y - at.1) > near {
                *place = (at, tick);
            }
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
        let company =
            self.dens.iter().flat_map(|d| d.company_of(i).map(|j| (j, d.tempo.speed(ENEMY_SPEED * d.den.pace))));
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
        let mut a = Arena::from_map(&crate::path_gen::first_field(4, 5).expect("the North"));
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
        let mut a = Arena::from_map(&crate::path_gen::first_field(1, 5).expect("the village"));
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

    /// The field of a land, the ship here, with one weasel of this color there, that stays there.
    fn one_there(land: u32, ship: (f32, f32), at: (f32, f32), color: f32) -> (Arena, usize) {
        let mut a = Arena::from_map(&crate::path_gen::first_field(land, 5).expect("a field"));
        a.make_a_field(1);
        a.move_player_to(ship);
        a.add_structure(enemy(EnemyKind::Weasel, (at.0 as usize - 7, at.1 as usize - 4), color, 1, 0));
        let one = a.structures.len() - 1;
        a.still(one);
        (a, one)
    }

    /// How long these keys take to break it, in seconds.
    fn takes((mut a, one): (Arena, usize), fire: [bool; 2]) -> Option<f32> {
        let (at, from) = (a.structures[one].center(), (a.player.x, a.player.y));
        let input = Input { aim: toward(from, at), fire, ..Input::default() };
        (0..180 * 6).find(|_| (a.step(input), a.structures[one].is_broken()).1).map(|t| t as f32 / 180.0)
    }

    fn toward(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        ((to.0 - from.0) / far, (to.1 - from.1) / far)
    }

    #[test]
    fn a_small_voice_strikes_as_red_through_red_leaves() {
        let [blue, _, red] = SHOT_LEVELS;
        let (garden, _) = one_there(9, (360.0, 225.0), (360.0, 300.0), red);
        let tree = middle(garden.trees().find(|t| t.color == red).expect("a red tree").at);
        let sides = ((tree.0, tree.1 - 48.0), (tree.0, tree.1 + 48.0));
        let took = |color| takes(one_there(9, sides.0, sides.1, color), [true, false]);
        let (reds, blues) = (took(red), took(blue));
        // What goes round the tree is still blue.
        assert!(reds.is_some_and(|r| r < 3.0 && blues.is_none_or(|b| b > 1.5 * r)), "{reds:?}, {blues:?}");
    }

    #[test]
    fn a_small_voice_strikes_as_green_by_a_red_lantern() {
        let [_, green, red] = SHOT_LEVELS;
        let from = (366.0, 231.0);
        let (shore, _) = one_there(3, from, (366.0, 300.0), green);
        let lamp = shore.lanterns().find(|l| l.0.color == red).expect("a red one").0.at;
        let (dx, dy) = toward(lamp, from);
        let there = |far: f32| (lamp.0 + far * dx, lamp.1 + far * dy);
        let took = takes(one_there(3, there(145.0), there(45.0), green), [true, false]);
        assert!(took.is_some_and(|t| t < 2.5), "{took:?}");
        // Away from any light, blue does nothing to green.
        assert_eq!(takes(one_there(1, (360.0, 225.0), (360.0, 325.0), green), [true, false]), None);
    }

    #[test]
    fn whoever_mends_stays_back_but_not_in_a_hush() {
        let mut a = Arena::from_map(&crate::path_gen::first_field(10, 5).expect("the Silence"));
        a.make_a_field(1);
        a.still_the_waves();
        a.add_hull(100);
        a.deal_a_wave(&[Pack::Trio], Tempo { crowd: 9, ..Tempo::default() });
        assert!((0..180 * 8).any(|_| (a.step(Input::default()), a.enemies_left() == 3).1));
        let green = |s: &crate::structure::Structure| s.is_enemy() && s.color() == Some(SHOT_LEVELS[1]);
        let mender = a.structures.iter().position(green).expect("one mends");
        let hush = a.hushes().next().expect("a hush").at;
        let (x, y) = middle(hush);
        a.move_player_to((x, hush.3 as f32 + 12.0));
        for (at, waits) in [((x, y), false), ((x, hush.3 as f32 + 40.0), true)] {
            a.structures[mender].move_to((at.0 as usize - 7, at.1 as usize - 4));
            assert_eq!(a.stays_back(mender), waits, "at {at:?}");
        }
    }

    #[test]
    fn who_answers_the_hand_is_free_before_the_beast_is_there() {
        // As at waves 8, 18 and 31.
        for (pace, tough) in [(1.6, 1.28), (1.97, 1.68), (1.97, 2.2)] {
            let mut a = Arena::from_map(&crate::path_gen::first_field(3, 5).expect("the shore"));
            a.make_a_field(1);
            a.deal_a_wave(&[Pack::Hands(1)], Tempo { crowd: 9, pace, tough, ..Tempo::default() });
            let caught = (0..180 * 30).any(|_| (a.step(Input::default()), a.held_by_a_hand().is_some()).1);
            assert!(caught, "{tough}");
            // It takes a quarter of a second to see it, then flees and fires at the hand.
            for t in 0..180 * 3 {
                let here = (a.player.x, a.player.y);
                let Some((beast, hand)) = a.tails().next().map(|t| (a.structures[t.0].center(), t.1)) else { break };
                let answer = Input {
                    move_dir: toward(beast, here),
                    aim: toward(here, hand),
                    fire: [true, false],
                    ..Input::default()
                };
                assert!(!a.step(if t < 45 { Input::default() } else { answer }).hit, "{tough}, after {t} ticks");
                if a.held_by_a_hand().is_none() {
                    break;
                }
            }
            assert!(a.held_by_a_hand().is_none(), "{tough}");
        }
    }

    #[test]
    fn who_fights_in_a_small_circle_does_not_hide() {
        let mut a = Arena::from_map(&crate::path_gen::first_field(1, 1).expect("the village"));
        a.make_a_field(1);
        a.still_the_waves();
        for t in 0..180 * 30 {
            let (sin, cos) = (t as f32 / 35.0).sin_cos();
            a.step(Input { move_dir: (cos, sin), ..Input::default() });
            assert!(!a.hides(), "after {t} ticks");
        }
        assert!(a.camps(), "it stays round there all the same");
    }

    #[test]
    fn no_corner_is_a_shelter() {
        for at in [(99.0, 52.0), (741.0, 399.0), (393.0, 255.0)] {
            let mut a = Arena::from_map(&crate::path_gen::first_field(1, 1).expect("the village"));
            a.make_a_field(1);
            a.still_the_waves();
            a.add_hull(1000);
            a.move_player_to(at);
            a.deal_a_wave(&[Pack::Trio; 6], Tempo { crowd: 9, ..Tempo::default() });
            let (mut last, mut longest) = (0, 0);
            for t in 0..180 * 90 {
                let events = a.step(Input::default());
                if events.hit || a.is_the_wave_over() {
                    last = t;
                }
                if events.hit {
                    let ship = (a.player.x, a.player.y);
                    let far = |&i: &usize| {
                        let (x, y) = middle(a.structures[i].bounds());
                        (x - ship.0).abs().max((y - ship.1).abs())
                    };
                    let nearest = events.broken.iter().map(far).fold(f32::MAX, f32::min);
                    // Half of each, and the gap.
                    assert!(nearest < 14.0 + HUNT_TOUCHES_AT_MOST as f32, "from {nearest} cells");
                }
                longest = longest.max(t - last);
            }
            assert!(longest < 180 * 35, "{} s without a wound at {at:?}", longest / 180);
        }
    }

    /// A box has corners its shape does not fill: whoever is stopped with one in the ship's touches it too.
    #[test]
    fn whoever_has_a_corner_in_the_box_of_the_ship_touches_it() {
        let ship = (360.0, 220.0);
        let mut corners = 0;
        for (x, y) in (-16..=16).flat_map(|x| (-16..=16).map(move |y| (x, y))) {
            let (a, i) = one_there(1, ship, (ship.0 + x as f32, ship.1 + y as f32), SHOT_LEVELS[1]);
            let (s, cells) = (&a.structures[i], a.player_cells());
            if !crate::structure::rects_overlap(s.bounds(), cells) || s.covers_any(cells) {
                continue;
            }
            corners += 1;
            assert!(a.onto_the_ship(i).is_some_and(|(_, touches)| touches), "at {x}, {y}");
        }
        assert!(corners > 10, "{corners} places");
    }

    #[test]
    fn no_hand_holds_who_comes_back_from_the_pit() {
        let mut a = Arena::from_map(&crate::path_gen::first_field(3, 5).expect("the shore"));
        a.make_a_field(1);
        a.still_the_waves();
        a.add_hull(100);
        a.deal_a_wave(&[Pack::Hands(1)], Tempo { crowd: 9, ..Tempo::default() });
        let home = (a.player.x, a.player.y);
        assert!((0..180 * 30).any(|_| (a.step(Input::default()), a.held_by_a_hand().is_some()).1), "it catches it");
        let pit = Arena::from_map(&crate::path_gen::first_field(1, 5).expect("any other"));
        a.take_over(&pit, Some(home));
        assert!(a.held_by_a_hand().is_none());
    }
}
