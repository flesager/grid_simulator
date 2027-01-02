// SPDX-License-Identifier: GPL-3.0-or-later
//! What the enemies do in the arena: waves come, generators send out
//! ships, ships head for the player's ship and ram it, and a breaking enemy
//! sends out a wave all around. The enemies themselves are structures (see
//! `Structure::as_enemy`); what each wave brings is in `waves`.

use super::{Arena, Events};
use crate::Burst;
use crate::structure::{Structure, rects_overlap};
use crate::tuning::{
    BOMB_EVERY_WAVES, DEATH_BURST_AMPLITUDE, DEATH_BURST_CYCLES, FLOCK_BURST_AMPLITUDES, SHIELD_MOVING, SHIELD_RESTING,
    SHOT_LEVELS,
};
use crate::waves::{self, EnemyKind, Waves};
use crate::weapon::shot_strength;

/// Room left between a generator and a ship it sends out, in cells.
const GENERATOR_GAP: usize = 12;
/// Tries to find a free place for each enemy of a wave, at the spawn
/// distance, then (small maps) anywhere far enough.
const PLACE_TRIES: usize = 60;
/// How far from the ship an enemy appears at least, on a small map.
const FALLBACK_DISTANCE: f32 = 150.0;
/// Room kept around a generator when a wave places it, in cells: its ships
/// must get round it, between it and its neighbors.
const GENERATOR_CLEARANCE: usize = 24;

/// What came of a seeker's step.
enum SeekStep {
    Moved,
    Blocked,
    Rammed,
}

impl Arena {
    /// No wave moves on any more: for tests of what goes about, several times faster.
    #[cfg(test)]
    pub(crate) fn still_the_waves(&mut self) {
        self.no_waves = true;
    }

    /// Structure `i` just broke: its cells free up and, if it was an
    /// enemy, it sends out a wave all around, of its own color (weaker for
    /// long waves, like the cannons' shots).
    pub(super) fn break_structure(&mut self, i: usize, events: &mut Events) {
        self.give_cells_back(i);
        events.broken.push(i);
        let s = &self.structures[i];
        let bursts = s.is_of_a_boss() && self.boss.as_ref().is_some_and(|b| b.bursts());
        if let (true, Some(color)) = (s.is_enemy() || s.is_sparrow() || bursts, s.color()) {
            let (cx, cy) = s.center();
            let (x, y) = ((cx as usize).min(self.width - 1), (cy as usize).min(self.height - 1));
            let burst = Burst::point(x, y, color);
            let level = SHOT_LEVELS.iter().position(|&l| l == color);
            let of_a_bird = level.filter(|_| bursts).map(|k| FLOCK_BURST_AMPLITUDES[k]);
            let high = of_a_bird.or_else(|| self.rings_a_bell(i)).unwrap_or(DEATH_BURST_AMPLITUDE);
            let amplitude = high * shot_strength(color);
            self.medium.emit(Burst { amplitude, cycles: DEATH_BURST_CYCLES, ..burst });
            self.lets_its_weasels_run(i);
        }
    }

    /// Generators send out their small ships, each on its own clock, when
    /// there is room next to them.
    pub(super) fn run_generators(&mut self) {
        let wave = self.waves.as_ref().map_or(1, Waves::number);
        for i in 0..self.structures.len() {
            if !self.structures[i].spawn_due() {
                continue;
            }
            let g = &self.structures[i];
            let spawner = g.spawner().expect("a generator");
            let alive = self.structures.iter().filter(|s| s.parent() == Some(i) && !s.is_broken()).count();
            if alive >= spawner.max_alive {
                continue;
            }
            let (x0, y0, x1, y1) = g.bounds();
            let color = g.color().expect("a generator is breakable");
            let size = waves::shape(EnemyKind::Ship).size();
            // Right, left, below, above the generator, its middle in line.
            let (mx, my) = ((x0 + x1) / 2, (y0 + y1) / 2);
            let places = [
                (Some(x1 + GENERATOR_GAP), my.checked_sub(size.1 / 2)),
                (x0.checked_sub(GENERATOR_GAP + size.0), my.checked_sub(size.1 / 2)),
                (mx.checked_sub(size.0 / 2), Some(y1 + GENERATOR_GAP)),
                (mx.checked_sub(size.0 / 2), y0.checked_sub(GENERATOR_GAP + size.1)),
            ];
            let ship = |at| waves::enemy(EnemyKind::Ship, at, color, wave, 0).sent_by(i);
            let free = places.into_iter().filter_map(|(x, y)| Some((x?, y?))).map(ship).find(|s| self.has_room(s));
            if let Some(s) = free {
                self.add_structure(s);
            }
        }
    }

    /// Whether a structure fits where it is: on the map, clear of the
    /// other standing structures and of the player's ship.
    pub(super) fn has_room(&self, s: &Structure) -> bool {
        let (_, _, x1, y1) = s.bounds();
        x1 <= self.width
            && y1 <= self.height
            && !self.structures.iter().any(|o| !o.is_broken() && o.overlaps(s))
            && !s.covers_any(self.player_cells())
            && !self.is_over_water(s.bounds())
            && !self.is_in_sand(s.bounds())
    }

    /// Whether no standing structure comes within `margin` cells of `s`
    /// (by their boxes).
    fn has_clearance(&self, s: &Structure, margin: usize) -> bool {
        let (x0, y0, x1, y1) = s.bounds();
        let (a0, b0, a1, b1) = (x0.saturating_sub(margin), y0.saturating_sub(margin), x1 + margin, y1 + margin);
        !self.structures.iter().filter(|o| !o.is_broken()).any(|o| {
            let (c0, d0, c1, d1) = o.bounds();
            a0 < c1 && c0 < a1 && b0 < d1 && d0 < b1
        })
    }

    /// Brings the next wave when it is due, and counts down to it once the
    /// wave under way is cleared.
    pub(super) fn run_waves(&mut self, tick: u64, events: &mut Events) {
        let left = self.enemies_left();
        let Some(waves) = self.waves.as_mut() else { return };
        if waves.start_due(tick) {
            let n = waves.number();
            events.wave = Some(n);
            self.spawn_wave(n);
        } else if waves.next_at().is_none() && left == 0 {
            waves.cleared(tick);
            if waves.number().is_multiple_of(BOMB_EVERY_WAVES) {
                self.win_bombs(1, events);
            }
        }
    }

    /// Places the enemies of wave `n` around the player's ship, at random
    /// free places about `SPAWN_DISTANCE` away and on the map; on a map too
    /// small for that, anywhere at least `FALLBACK_DISTANCE` away. An enemy
    /// that finds no room is left out.
    fn spawn_wave(&mut self, n: u32) {
        let from = (self.player.x, self.player.y);
        let map = (self.width, self.height);
        let cycle = SHIELD_MOVING + SHIELD_RESTING;
        for (k, kind) in Waves::enemies(n).into_iter().enumerate() {
            let size = waves::shape(kind).size();
            for attempt in 0..2 * PLACE_TRIES {
                let rng = self.waves.as_mut().expect("playing in waves").rng();
                let place = if attempt < PLACE_TRIES {
                    waves::random_place(rng, from, size, map)
                } else {
                    waves::any_place(rng, from, size, map, FALLBACK_DISTANCE)
                };
                let color = waves::random_color(rng);
                let Some(at) = place else { continue };
                // Shields out of step, so that they do not all rest at once.
                let enemy = waves::enemy(kind, at, color, n, (k as u32 * 37) % cycle);
                let clear = kind != EnemyKind::Generator || self.has_clearance(&enemy, GENERATOR_CLEARANCE);
                if clear && self.has_room(&enemy) {
                    self.add_structure(enemy);
                    break;
                }
            }
        }
    }

    /// Moves seeker `i` one cell toward the player's ship. It heads for the
    /// neighboring block the flow field says is nearest the ship (straight
    /// at the ship when it is out of reach), along the axis where that is
    /// farther. When that way is blocked, it slides across it, keeping the
    /// same side until the way ahead is clear (turning back if that side
    /// is blocked too). In a field, once beside the ship, it goes straight
    /// onto it (see `onto_the_ship`). Reaching the ship, it rams it: the
    /// ship takes a hit and the seeker breaks.
    pub(super) fn seek(&mut self, i: usize, events: &mut Events) {
        if self.is_dazed(i) {
            return;
        }
        self.look_at_the_ship(i);
        if self.stays_back(i) {
            return;
        }
        let s = &self.structures[i];
        let (cx, cy) = s.center();
        let (tx, ty) = self.flow.next_toward((cx, cy)).unwrap_or_else(|| self.nearer_of_two((cx, cy)));
        let (dx, dy) = (tx - cx, ty - cy);
        let (sx, sy) = (dx.signum() as i64, dy.signum() as i64);
        let (main, other) = if dx.abs() >= dy.abs() { ((sx, 0), (0, sy)) } else { ((0, sy), (sx, 0)) };
        // Sliding across the main axis: the way it already slides, else
        // toward the target, else down or right.
        let slide = s.detour().unwrap_or(match other {
            (0, 0) => (main.1.abs(), main.0.abs()),
            o => o,
        });
        let back = (-slide.0, -slide.1);
        // Two that head for the same place from both ends of it: on to the next one.
        let lives_here = self.lives_here(&self.structures[i]);
        let beyond = self.flow.next_toward((tx, ty)).filter(|_| lives_here).map(|(bx, by)| {
            let (dx, dy) = (bx - cx, by - cy);
            if dx.abs() >= dy.abs() { (dx.signum() as i64, 0) } else { (0, dy.signum() as i64) }
        });
        let beyond = beyond.filter(|&b| b != main).unwrap_or((0, 0));
        let (onto, touches) = self.onto_the_ship(i).unwrap_or(((0, 0), false));
        let aside = self.steps_aside(i, main).unwrap_or((0, 0));
        for (step, detour) in
            [(onto, None), (aside, None), (main, None), (beyond, None), (slide, Some(slide)), (back, Some(back))]
        {
            if step == (0, 0) {
                continue;
            }
            match self.try_seek_step(i, step) {
                SeekStep::Blocked if step != onto || !touches => continue,
                SeekStep::Blocked | SeekStep::Rammed => {
                    if !self.shoves(i) {
                        self.ram(i, events);
                    }
                    return;
                }
                SeekStep::Moved => {
                    self.structures[i].set_detour(detour);
                    return;
                }
            }
        }
    }

    /// Whether these two enemies keep the boxes of their shapes apart: in a field all do, elsewhere those that
    /// live in a room.
    pub(super) fn keep_apart(&self, one: &Structure, other: &Structure) -> bool {
        self.lives_here(one) && self.lives_here(other)
    }

    /// Whether it is an enemy of this field, or of a room.
    pub(super) fn lives_here(&self, s: &Structure) -> bool {
        s.is_enemy() && (self.is_a_field() || s.lives_in_a_room())
    }

    /// Seeker `i`, if it is drawn from the side, turns to whom it goes for, where it has room to.
    fn look_at_the_ship(&mut self, i: usize) {
        /// So near above or below, it does not turn from side to side.
        const ABOVE: f32 = 4.0;
        /// Nor more often than that, in ticks: halfway between the ship and the late one, it would.
        const KEEPS: u64 = 30;
        let Some((looks_right, since)) = self.structures[i].looks_right() else { return };
        let center = self.structures[i].center();
        let across = self.nearer_of_two(center).0 - center.0;
        if across.abs() < ABOVE || (across > 0.0) == looks_right || since.is_some_and(|t| self.tick < t + KEEPS) {
            return;
        }
        let mut turned = self.structures[i].clone();
        turned.turn_round(self.tick);
        let mut others = self.structures.iter().enumerate().filter(|&(j, o)| j != i && !o.is_broken());
        if others.any(|(j, o)| turned.overlaps(o) && !self.is_a_hand(j)) || turned.covers_any(self.player_cells()) {
            return;
        }
        self.clear_cells(i);
        self.structures[i] = turned;
        self.fill_cells(i);
    }

    /// Tries to move seeker `i` by `step` (one cell).
    fn try_seek_step(&mut self, i: usize, (ox, oy): (i64, i64)) -> SeekStep {
        let s = &self.structures[i];
        let (x, y) = s.position();
        let (_, _, x1, y1) = s.bounds();
        let (nx, ny) = (x as i64 + ox, y as i64 + oy);
        if nx < 0 || ny < 0 || nx as usize + (x1 - x) > self.width || ny as usize + (y1 - y) > self.height {
            return SeekStep::Blocked;
        }
        let at = (nx as usize, ny as usize);
        // Those of a room, or of a field, keep their boxes apart: their shapes would hook on each other.
        let boxed = |at: (usize, usize)| (at.0, at.1, at.0 + (x1 - x), at.1 + (y1 - y));
        let hooks = |o: &Structure| {
            self.keep_apart(s, o) && rects_overlap(boxed(at), o.bounds()) && !rects_overlap(boxed((x, y)), o.bounds())
        };
        let blocks = |o: &Structure| s.overlaps_at(at, o) || hooks(o);
        if self.structures.iter().enumerate().any(|(j, o)| j != i && !o.is_broken() && blocks(o) && !self.is_a_hand(j))
        {
            return SeekStep::Blocked;
        }
        if self.wades_in((x, y, x1, y1), boxed(at)) || self.is_in_sand(boxed(at)) {
            return SeekStep::Blocked;
        }
        if s.covers_any_at(at, self.player_cells()) {
            if self.spares_the_ship(i) {
                return SeekStep::Blocked;
            }
            return SeekStep::Rammed;
        }
        self.clear_cells(i);
        self.structures[i].move_to(at);
        self.fill_cells(i);
        self.bites_the_late_one(i);
        SeekStep::Moved
    }

    /// Seeker `i` rams the player's ship.
    fn ram(&mut self, i: usize, events: &mut Events) {
        self.player.hull = self.player.hull.saturating_sub(1);
        events.hit = true;
        events.game_over = self.player.hull == 0;
        self.structures[i].wreck();
        self.rammed(i);
        self.break_structure(i, events);
    }

    /// Enemies still standing.
    pub fn enemies_left(&self) -> usize {
        self.structures.iter().filter(|s| s.is_enemy() && !s.is_broken()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::tuning::SHOT_LEVELS;
    use crate::waves::{EnemyKind, enemy};

    /// The ship at (100, 150), and a weasel there that goes for it.
    fn with_a_weasel(at: (usize, usize), walls: &[Structure]) -> Arena {
        let weasel = enemy(EnemyKind::Weasel, at, SHOT_LEVELS[0], 1, 0);
        Arena::with_layout((100.0, 150.0), &[&[weasel], walls].concat())
    }

    fn after(mut a: Arena, ticks: usize) -> Structure {
        (0..ticks).for_each(|_| drop(a.step(Input::default())));
        a.structures()[0].clone()
    }

    #[test]
    fn a_weasel_looks_at_the_ship() {
        let drawn = enemy(EnemyKind::Weasel, (0, 0), SHOT_LEVELS[0], 1, 0);
        for (x, looks_right) in [(30, true), (160, false)] {
            let s = after(with_a_weasel((x, 145), &[]), 20);
            assert_eq!(s.looks_right().map(|l| l.0), Some(looks_right));
            assert_eq!(s.shape() == drawn.shape(), !looks_right);
            assert_eq!(s.shape().area(), drawn.shape().area());
        }
    }

    #[test]
    fn it_does_not_turn_into_a_wall() {
        // A corner of rock where its sickle would go.
        let weasel = enemy(EnemyKind::Weasel, (30, 145), SHOT_LEVELS[0], 1, 0);
        let free = (40, 145, 41, 149);
        let corner = Structure::scenery(free);
        assert!(!weasel.overlaps(&corner), "it stands there as it is drawn");
        let mut a = with_a_weasel((30, 145), &[corner]);
        a.look_at_the_ship(0);
        assert_eq!(a.structures()[0].looks_right(), Some((false, None)));
    }

    #[test]
    fn turned_twice_it_is_as_before() {
        let mut s = enemy(EnemyKind::Weasel, (30, 145), SHOT_LEVELS[0], 1, 0);
        let was = s.clone();
        s.turn_round(1);
        assert_ne!((s.shape(), s.marks()), (was.shape(), was.marks()));
        s.turn_round(2);
        assert_eq!((s.shape(), s.marks()), (was.shape(), was.marks()));
    }
}
