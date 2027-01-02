// SPDX-License-Identifier: GPL-3.0-or-later
//! The jerboa, of the City under the Sand: it comes by hops, to one side then to the other, and each third
//! one kicks up a heap of sand between it and the ship. It rests behind it, and throws a ball of sand over
//! it. Red makes a window of the heap, and blue goes through. Once its pack is dead, the wind takes them all.

use super::super::Arena;
use super::super::projectiles::Projectile;
use crate::tuning::{
    JERBOA_BALL, JERBOA_BALL_WAITS, JERBOA_HOPS, JERBOA_KICKS, JERBOA_LANDS, JERBOA_RESTS, SHOT_LEVELS,
};

/// How far before it its ball hangs, in cells.
const AHEAD: f32 = 10.0;

/// Where one is in its hops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::arena) struct Hops {
    /// How many it did.
    done: u32,
    /// Whether it is in one.
    hops: bool,
    /// The tick it does something else at.
    until: u64,
}

impl Hops {
    /// It just came out: those of a pack are a hop apart, so that they do not kick together.
    pub(super) fn new(tick: u64, member: usize) -> Self {
        Self { done: member as u32, hops: true, until: tick + JERBOA_HOPS }
    }

    pub(super) fn is_still(self) -> bool {
        !self.hops
    }

    /// The side it goes to, across its way, in this hop.
    pub(super) fn side(self) -> i64 {
        if self.done.is_multiple_of(2) { 1 } else { -1 }
    }
}

impl Arena {
    /// The step across its way a jerboa takes every second cell of a hop, when it would take this one: not
    /// near the ship, that it would miss, nor out of its room.
    pub(super) fn hops_aside(&self, i: usize, hops: Hops, (dx, dy): (i64, i64)) -> Option<(i64, i64)> {
        let s = &self.structures[i];
        let (x0, y0, x1, y1) = s.bounds();
        if !(x0 + y0).is_multiple_of(2) || self.is_on_the_ship(i) {
            return None;
        }
        let (ax, ay) = (dy * hops.side(), dx * hops.side());
        let room = self.dens.iter().map(|d| d.den.room).find(|&r| self.is_in(r))?;
        let within = |low: usize, high: usize, by: i64, from: usize, to: usize| {
            low as i64 + by >= from as i64 && high as i64 + by <= to as i64
        };
        (within(x0, x1, ax, room.0, room.2) && within(y0, y1, ay, room.1, room.3)).then_some((ax, ay))
    }

    /// Whether jerboa `i` is so near the ship that it runs at it, and does nothing else.
    fn is_on_the_ship(&self, i: usize) -> bool {
        const NEAR: f32 = 45.0;
        let (x, y) = self.structures[i].center();
        (x - self.player.x).hypot(y - self.player.y) < NEAR
    }

    /// Once no jerboa is out in den `k`, their heaps go.
    pub(super) fn tidy_the_sand(&mut self, k: usize) {
        let hops = |o: &super::Out| matches!(o.does, super::Doing::Hops(_)) && !self.structures[o.i].is_broken();
        if !self.dens[k].out.iter().any(hops) {
            self.blow_the_heaps_away(self.dens[k].den.room);
        }
    }

    /// What jerboa `i` does from this tick on.
    pub(super) fn run_a_jerboa(&mut self, i: usize, h: Hops, tick: u64) -> Hops {
        let is_near = self.is_on_the_ship(i);
        // Near the ship, it does not finish its rest.
        if tick < h.until && (h.hops || !is_near) {
            return h;
        }
        if !h.hops || is_near {
            return Hops { hops: true, until: tick + JERBOA_HOPS, ..h };
        }
        let done = h.done + 1;
        if !done.is_multiple_of(JERBOA_KICKS) {
            return Hops { done, hops: false, until: tick + JERBOA_LANDS };
        }
        let (x, y) = self.structures[i].center();
        self.kick_up_a_heap((x, y));
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let far = dx.hypot(dy).max(1.0);
        let goes = (JERBOA_BALL * dx / far, JERBOA_BALL * dy / far);
        // Before it, so that one sees both.
        let before = (x + AHEAD * dx / far, y + AHEAD * dy / far);
        let from = if self.has_room_to_fly(before.0, before.1) { before } else { (x, y) };
        self.projectiles.push(Projectile::new(from, goes, SHOT_LEVELS[0]).waiting(JERBOA_BALL_WAITS));
        Hops { done, hops: false, until: tick + JERBOA_RESTS }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Burrow, Den, Pack};
    use super::*;
    use crate::arena::{Input, SandState};
    use crate::footprint::Side;
    use crate::map::Map;
    use crate::structure::{Rect, Structure};
    use crate::waves::EnemyKind;

    const ROOM: Rect = (10, 10, 460, 290);

    /// The ship on the left of a bare room, and a pack of jerboas that come out of the right wall.
    fn arena() -> Arena {
        let mut map = Map::one_screen((60.0, 150.0), Vec::new());
        let burrow = Burrow { at: (450.0, 150.0), out: Side::Left, behind: false };
        let packs = vec![Pack::Of(EnemyKind::Jerboa, SHOT_LEVELS[0])];
        map.dens = vec![Den { room: ROOM, burrows: vec![burrow], packs, lock: 0, pace: 1.0 }];
        let mut a = Arena::from_map(&map);
        a.add_hull(20);
        a
    }

    fn heaps(a: &Arena) -> usize {
        a.sand().filter(|s| s.state == SandState::Heap).count()
    }

    fn alive(a: &Arena) -> Vec<usize> {
        let all = a.structures().iter().enumerate();
        all.filter(|(_, s)| s.is_enemy() && !s.is_broken()).map(|(i, _)| i).collect()
    }

    #[test]
    fn it_hides_behind_heaps_that_the_wind_takes_once_the_pack_is_dead() {
        let mut a = arena();
        let mut balls = 0;
        for _ in 0..180 * 8 {
            a.step(Input::default());
            balls = balls.max(a.projectiles().len());
        }
        assert!(heaps(&a) >= 8 && balls > 0, "{} blocks, {balls} balls", heaps(&a));
        for i in alive(&a) {
            a.break_part(i);
        }
        (0..3).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(a.sand().count(), 0);
    }

    #[test]
    fn the_heaps_go_with_their_pack_whoever_comes_next() {
        let mut a = arena();
        a.dens[0].deal(&[Pack::Alone(SHOT_LEVELS[2])], Default::default());
        (0..180 * 8).for_each(|_| drop(a.step(Input::default())));
        // Not the red one, if it is out already.
        let jerboas = alive(&a).into_iter().filter(|&i| a.structures()[i].color() == Some(SHOT_LEVELS[0]));
        for i in jerboas.collect::<Vec<_>>() {
            a.break_part(i);
        }
        (0..3).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(a.sand().count(), 0);
    }

    #[test]
    fn who_falls_finds_no_heap() {
        let mut a = arena();
        (0..180 * 8).for_each(|_| drop(a.step(Input::default())));
        a.put_player((60.0, 150.0));
        assert_eq!(a.sand().count(), 0);
    }

    #[test]
    fn they_get_to_the_ship_whatever_they_kick_up() {
        let mut a = arena();
        let hull = a.player().hull();
        (0..180 * 30).for_each(|_| drop(a.step(Input::default())));
        assert!(a.player().hull() < hull && alive(&a).is_empty(), "{:?}", alive(&a));
    }

    #[test]
    fn no_heap_shuts_a_way() {
        let mut a = arena();
        a.add_structure(Structure::scenery((180, 10, 260, 130)));
        a.add_structure(Structure::scenery((180, 160, 260, 290)));
        // In the gap between the two walls, there is no room for one and a way round it.
        a.kick_up_a_heap((230.0, 145.0));
        assert_eq!(a.sand().count(), 0);
        a.kick_up_a_heap((400.0, 145.0));
        assert_eq!(a.sand().count(), 8);
    }
}
