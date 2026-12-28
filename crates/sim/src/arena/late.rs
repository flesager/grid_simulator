// SPDX-License-Identifier: GPL-3.0-or-later
//! The late one: where the lamps of the fair burn, somebody does again all that the player did a
//! few seconds ago. It goes through the very places the ship was at, aims and fires as it did,
//! and lets go again the charges it let go; its waves are as real. It is no wall, and nothing
//! wounds it: a blow only puts it out for a while.
//!
//! One shot in two of each of its cannons is upside down. Two ships that fire the same color at one
//! place would cancel out here and add up there, for as long as they stay (from a tenth to four
//! times what one gives, measured): so, they give twice what one does, wherever they are.
//!
//! Who hunts or watches the ship goes for the nearer of the two. In a room with lamps on its floor,
//! there is somebody only while one of them burns.
//!
//! What it does again is a track, not keys pressed once more: a door shut since, or a gust,
//! cannot lead it astray.

use std::collections::VecDeque;

use super::{Arena, Events, Unit};
use crate::structure::Rect;
use crate::tuning::{LATE_BY, LATE_HUSHED, LATE_OUT};

/// What the ship did in one tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    /// Where it was, in map cells.
    pub at: (f32, f32),
    /// Unit vector it aimed at.
    pub aim: (f32, f32),
    /// The cannons it fired.
    pub fired: [bool; 2],
    /// The color of the charge it let go.
    pub let_go: Option<f32>,
}

/// The rooms with lamps, and what the ship did lately in the one it is in.
#[derive(Clone, Debug, Default)]
pub struct Late {
    rooms: Vec<Rect>,
    /// Whether what lights the room of the boss is out.
    dark: bool,
    /// The room the track is of.
    here: Option<Rect>,
    /// The oldest first: what it is about to do.
    track: VecDeque<Moment>,
    /// What the ship let go this tick, before it is written down.
    lets: Option<f32>,
    /// Where it is, once there is somebody.
    now: Option<Moment>,
    out_until: u64,
    /// Who bit it, by number, and the tick each is itself again.
    dazed: Vec<(usize, u64)>,
    /// Whether the next shot of each of its cannons is upside down.
    turned: [bool; 2],
}

impl Late {
    pub(super) fn new(rooms: &[Rect]) -> Self {
        Self { rooms: rooms.to_vec(), ..Self::default() }
    }

    /// Nothing was done.
    pub(super) fn forget(&mut self) {
        *self = Self::new(&std::mem::take(&mut self.rooms));
    }

    /// The ship lets this go, this tick.
    pub(super) fn keep(&mut self, color: f32) {
        self.lets = Some(color);
    }
}

impl Arena {
    /// Lights the room of the boss, or not: it says so every tick.
    pub(crate) fn light_the_fair(&mut self, lit: bool) {
        self.late.dark = !lit;
    }

    /// Whether this is the room of the boss.
    pub fn is_the_lair(&self, room: Rect) -> bool {
        self.lair_room() == Some(room)
    }

    /// One room more has its lamps.
    pub(crate) fn hang_lamps(&mut self, room: Rect) {
        self.late.rooms.push(room);
    }

    /// The late one, and whether a blow put it out: `None` where there is none.
    pub fn late(&self) -> Option<(Moment, bool)> {
        self.late.now.map(|m| (m, self.tick < self.late.out_until))
    }

    /// The late one as a ship, where it is and aiming as it does; and whether a blow put it out.
    pub fn late_ship(&self) -> Option<(Unit, bool)> {
        self.late().map(|(m, out)| (Unit { x: m.at.0, y: m.at.1, aim: m.aim, ..self.player }, out))
    }

    /// The rooms of the fair, and whether their lamps burn.
    pub fn fairs(&self) -> impl Iterator<Item = (Rect, bool)> + '_ {
        self.late.rooms.iter().map(|&room| (room, self.has_light(room)))
    }

    /// All it is about to do, the next first: up to where the ship is.
    pub fn late_track(&self) -> impl ExactSizeIterator<Item = &Moment> + DoubleEndedIterator + '_ {
        self.late.track.iter()
    }

    /// Whether it is too near the ship to be heard.
    pub fn is_late_hushed(&self) -> bool {
        self.late.now.is_some_and(|m| (m.at.0 - self.player.x).hypot(m.at.1 - self.player.y) < LATE_HUSHED)
    }

    /// Where it will be in so many ticks, whatever the ship does.
    pub(crate) fn late_soon_at(&self, ticks: u64) -> Option<(f32, f32)> {
        self.late_at()?;
        self.late.track.get(ticks as usize).map(|m| m.at)
    }

    /// Where it is, if it is there for others to see.
    pub(super) fn late_at(&self) -> Option<(f32, f32)> {
        self.late().filter(|(_, out)| !out).map(|(m, _)| m.at)
    }

    /// Whom somebody there would go for: the nearer of the two.
    pub(crate) fn nearer_of_two(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let ship = (self.player.x, self.player.y);
        let far = |p: (f32, f32)| (p.0 - x).hypot(p.1 - y);
        self.late_at().filter(|&l| far(l) < far(ship)).unwrap_or(ship)
    }

    /// A blow puts it out for a while.
    pub(super) fn put_out_the_late_one(&mut self) {
        self.late.out_until = self.tick + LATE_OUT;
    }

    /// Whoever goes for it goes through it, and stands there dazed.
    pub(super) fn bites_the_late_one(&mut self, i: usize) {
        let Some((x, y)) = self.late_at() else { return };
        let (x, y) = (x as usize, y as usize);
        if self.structures[i].covers_any((x, y, x + 1, y + 1)) {
            self.put_out_the_late_one();
            self.late.dazed.push((i, self.tick + LATE_OUT));
        }
    }

    pub(super) fn is_dazed(&self, i: usize) -> bool {
        self.late.dazed.iter().any(|&(who, until)| who == i && self.tick < until)
    }

    /// Whether the lamps of a room of the fair burn: those on its floor, if it has some.
    pub(super) fn has_light(&self, room: Rect) -> bool {
        if self.late.dark && self.is_the_lair(room) {
            return false;
        }
        let mut on_the_floor = self.lamps_of(room).peekable();
        on_the_floor.peek().is_none() || on_the_floor.any(|lit| lit)
    }

    /// Writes down what the ship did this tick, and does again what it did long enough ago.
    pub(super) fn run_late(&mut self, tick: u64, events: &mut Events) {
        let lets = self.late.lets.take();
        let here = self.late.rooms.iter().copied().find(|&room| self.is_in(room) && self.has_light(room));
        if here != self.late.here {
            self.late.forget();
            self.late.here = here;
        }
        if here.is_none() {
            return;
        }
        let fired = [0, 1].map(|cannon| events.fired.iter().any(|s| s.cannon == cannon));
        let ship = self.player;
        self.late.track.push_back(Moment { at: (ship.x, ship.y), aim: ship.aim, fired, let_go: lets });
        if self.late.track.len() <= LATE_BY {
            return;
        }
        let Some(m) = self.late.track.pop_front() else { return };
        self.late.now = Some(m);
        // From inside a wall that was not there before, a shot is lost.
        if tick < self.late.out_until || self.is_late_hushed() || !self.is_open(m.at.0, m.at.1) {
            return;
        }
        let late = Unit { x: m.at.0, y: m.at.1, aim: m.aim, ..self.player };
        for cannon in (0..2).filter(|&c| m.fired[c]) {
            let upside_down = self.late.turned[cannon];
            self.late.turned[cannon] = !upside_down;
            events.fired_late.push(self.shoot(late, cannon, upside_down));
        }
        if let Some(color) = m.let_go {
            self.let_go(late, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{Events, Input};
    use crate::map::Map;

    const NOTHING: Input =
        Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (0.0, 0.0), bomb: false, action: false };

    /// A room with lamps, all of a map of one screen.
    fn fair() -> Arena {
        Arena::from_map(&Map { fairs: vec![(0, 0, 480, 300)], ..Map::one_screen((100.0, 150.0), Vec::new()) })
    }

    #[test]
    fn it_does_again_what_the_ship_did() {
        let mut a = fair();
        let mut done: Vec<(Moment, usize)> = Vec::new();
        for t in 0..3 * LATE_BY {
            let move_dir = ((t as f32 / 200.0).cos(), (t as f32 / 130.0).sin());
            let fire = [t % 400 < 90, t % 700 < 60];
            let events: Events = a.step(Input { move_dir, fire, aim: (1.0, (t as f32 / 90.0).sin()), ..NOTHING });
            let p = a.player();
            let fired = [0, 1].map(|c| events.fired.iter().any(|s| s.cannon == c));
            done.push((Moment { at: (p.x, p.y), aim: p.aim(), fired, let_go: None }, events.fired.len()));
            assert_eq!(a.late().map(|l| l.0), t.checked_sub(LATE_BY).map(|then| done[then].0), "tick {t}");
            if t >= LATE_BY {
                let then = done[t - LATE_BY].1;
                assert_eq!(events.fired_late.len(), if a.is_late_hushed() { 0 } else { then }, "tick {t}");
            }
        }
        assert_eq!(a.late_track().len(), LATE_BY);
    }

    #[test]
    fn there_is_nobody_where_no_lamp_burns() {
        let mut a = Arena::from_map(&Map { fairs: vec![(0, 0, 60, 60)], ..Map::one_screen((100.0, 150.0), vec![]) });
        (0..2 * LATE_BY).for_each(|_| assert!(a.step(Input { fire: [true; 2], ..NOTHING }).fired_late.is_empty()));
        assert!(a.late().is_none() && a.late_track().len() == 0);
    }

    /// What reaches a wall, from the ship and the late one that fire the same color from two places,
    /// against the ship alone.
    #[test]
    fn its_shots_never_undo_those_of_the_ship() {
        for (cannon, every) in [(0, 30), (1, 88)] {
            for (dx, dy) in [(0.0, 0.0), (-20.0, 9.0), (-31.0, -24.0), (-7.0, 40.0)] {
                let reaches = |two: bool| {
                    let mut a = fair();
                    let aimed = |x: f32, y: f32| Unit {
                        aim: crate::arena::unit((240.0 - x, 150.0 - y)).unwrap(),
                        ..Unit::new((x, y))
                    };
                    let mut sum = 0.0;
                    for t in 0..616 {
                        if t % every == 0 {
                            a.shoot(aimed(130.0, 150.0), cannon, false);
                            if two {
                                a.shoot(aimed(130.0 + dx, 150.0 + dy), cannon, t / every % 2 == 1);
                            }
                        }
                        a.step(NOTHING);
                        if t >= 88 {
                            sum += (138..162).map(|y| a.value(230, y).powi(2)).sum::<f32>();
                        }
                    }
                    sum
                };
                let more = reaches(true) / reaches(false);
                println!("cannon {cannon}, ({dx}, {dy}) apart: {more:.2} times one");
                assert!((1.4..2.5).contains(&more), "cannon {cannon}, ({dx}, {dy}) apart: {more}");
            }
        }
    }

    /// One voice each: red from one place and blue from another make green where they meet.
    #[test]
    fn two_voices_from_two_places_make_green() {
        use crate::structure::Structure;
        use crate::tuning::SHOT_LEVELS;
        for apart in [0.0f32, 45.0, 90.0] {
            let on = |cannons: &[usize]| {
                let button = Structure::trigger((228, 138, 252, 162), SHOT_LEVELS[1], 0);
                let mut a = Arena::from_map(&Map::one_screen((20.0, 280.0), vec![button]));
                (0..180 * 4).find(|t| {
                    for &cannon in cannons.iter().filter(|&&c| t % [30, 88][c] == 0) {
                        let (sin, cos) = (apart * cannon as f32).to_radians().sin_cos();
                        let ship = Unit { aim: (-cos, -sin), ..Unit::new((240.0 + 80.0 * cos, 150.0 + 80.0 * sin)) };
                        a.shoot(ship, cannon, false);
                    }
                    a.step(NOTHING);
                    a.structures()[0].is_on()
                })
            };
            assert!(on(&[0, 1]).is_some_and(|t| t < 270), "{apart} degrees: {:?}", on(&[0, 1]));
            assert!(on(&[0]).is_none() && on(&[1]).is_none(), "{apart} degrees: one is not enough");
        }
    }

    #[test]
    fn it_is_silent_near_the_ship_and_when_a_blow_put_it_out() {
        let mut a = fair();
        let blue = Input { fire: [true, false], aim: (1.0, 0.0), ..NOTHING };
        let still: usize = (0..2 * LATE_BY).map(|_| a.step(blue).fired_late.len()).sum();
        assert_eq!(still, 0, "at the same place");
        let mut a = fair();
        let away = Input { move_dir: (0.0, 1.0), ..NOTHING };
        let mut fires = |out: bool| {
            (0..180).for_each(|_| drop(a.step(blue)));
            (0..90).for_each(|_| drop(a.step(away)));
            (0..LATE_BY - 270).for_each(|_| drop(a.step(NOTHING)));
            if out {
                a.put_out_the_late_one();
            }
            (0..180).map(|_| a.step(NOTHING).fired_late.len()).sum::<usize>()
        };
        assert_eq!(fires(false), 6);
        assert_eq!(fires(true), 0);
    }

    /// It is nearer than the ship: they go for it, and one that bites it stands there for a while.
    #[test]
    fn an_enemy_goes_for_the_nearer_of_the_two() {
        let mut a = fair();
        a.player = Unit::new((60.0, 150.0));
        (0..LATE_BY).for_each(|_| drop(a.step(NOTHING)));
        a.player = Unit::new((440.0, 150.0));
        // From nearer to it than to the ship.
        let ship = crate::waves::enemy(crate::waves::EnemyKind::Ship, (180, 144), 15.0, 1, 0);
        a.structures.push(ship);
        let i = a.structures.len() - 1;
        let bitten = (0..LATE_BY - 60).any(|_| {
            a.step(NOTHING);
            a.is_dazed(i)
        });
        assert!(bitten && a.late().is_some_and(|(_, out)| out), "at {:?}", a.structures[i].center());
        let at = a.structures[i].center();
        (0..90).for_each(|_| drop(a.step(NOTHING)));
        let now = a.structures[i].center();
        assert!((now.0 - at.0).hypot(now.1 - at.1) < 4.0, "it stands there, from {at:?} to {now:?}");
    }
}
