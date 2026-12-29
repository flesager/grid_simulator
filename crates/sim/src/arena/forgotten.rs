// SPDX-License-Identifier: GPL-3.0-or-later
//! What is only there while a wave touches it, and for a moment after: trunks and hedges, logs over
//! a brook, lark mirrors. Nobody calls: ships, enemies and waves go through where it was. A while
//! after the last wave was sent nothing is called any more: what still goes round is an echo. The
//! light of the lantern (`hand_lamp.rs`) keeps all that is near it there.

use super::{Arena, Events};
use crate::structure::{Rect, Structure, far_from, holds, middle, rects_overlap};
use crate::tuning::{WOOD_DEAF, WOOD_HEARS, WOOD_STAYS};

/// What kind of thing it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A wall, trunk or hedge.
    Trunk,
    /// A floor over a brook: its body is that piece of the brook, that goes as it comes.
    Log,
    Mirror,
}

/// A thing of the map that nobody remembers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Forgotten {
    /// Its room, without the walls.
    pub room: Rect,
    pub kind: Kind,
    /// Its body, by number.
    pub body: usize,
}

/// One, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForgottenLook {
    pub kind: Kind,
    /// Its body, by number: its cells are those, there or not.
    pub body: usize,
    /// The share of its time left, from 1 to 0, if it is there.
    pub left: Option<f32>,
}

/// One, in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Remembered {
    thing: Forgotten,
    is_there: bool,
    /// The tick it goes at.
    until: u64,
}

impl Remembered {
    pub(super) fn new(thing: Forgotten) -> Self {
        Self { thing, is_there: false, until: 0 }
    }
}

/// How far beside it a wave still touches it, in cells: none gets into what stands.
const BESIDE: usize = 2;
/// How far from the ends of a log one is on the bank, in cells.
const BANK: usize = 4;

impl Arena {
    /// The forgotten things of the map, there or not.
    pub fn forgotten(&self) -> impl Iterator<Item = ForgottenLook> + '_ {
        self.wood.iter().map(|r| {
            let left = r.until.saturating_sub(self.tick) as f32 / WOOD_STAYS as f32;
            ForgottenLook { kind: r.thing.kind, body: r.thing.body, left: r.is_there.then_some(left.min(1.0)) }
        })
    }

    /// For how many ticks nobody sent a wave, whoever it was.
    pub(crate) fn quiet_for(&self) -> u64 {
        self.medium.quiet_for()
    }

    /// Whether a key that fires is down.
    pub(crate) fn is_a_key_down(&self) -> bool {
        self.key_down
    }

    /// Nobody called for long: none of them is there.
    pub(super) fn forget_all(&mut self) {
        for k in 0..self.wood.len() {
            self.wood[k].until = 0;
            // The brooks are there from the start.
            if self.wood[k].is_there || self.wood[k].thing.kind != Kind::Log {
                self.leaves(k);
            }
        }
    }

    /// The last structure is one of them, in that room: not there, as nobody called yet.
    pub(super) fn forget_the_last(&mut self, room: Rect, kind: Kind) {
        let body = self.structures.len() - 1;
        self.wood.push(Remembered::new(Forgotten { room, kind, body }));
        if kind != Kind::Log {
            self.leaves(self.wood.len() - 1);
        }
    }

    /// Whether a trunk stands on that point now.
    pub(crate) fn is_shut_by_a_trunk(&self, at: (f32, f32)) -> bool {
        self.trunk_on(at).is_some_and(|k| self.wood[k].is_there)
    }

    /// Pushes the trunk on that point off, if it is there.
    pub(crate) fn open_a_trunk(&mut self, at: (f32, f32)) {
        if let Some(k) = self.trunk_on(at).filter(|&k| self.wood[k].is_there) {
            self.leaves(k);
        }
    }

    /// Whether a log is on that point now.
    pub(crate) fn is_borne_at(&self, at: (f32, f32)) -> bool {
        let mut there = self.wood.iter().filter(|r| r.is_there && r.thing.kind == Kind::Log);
        there.any(|r| holds(self.structures[r.thing.body].bounds(), at))
    }

    /// Whether a log bears the ship.
    pub(crate) fn is_ship_on_a_log(&self) -> bool {
        self.is_borne_at((self.player.x, self.player.y))
    }

    /// Whether a trunk stands so near a point.
    pub(crate) fn is_near_a_trunk(&self, (x, y): (f32, f32), far: f32) -> bool {
        self.wood.iter().filter(|r| r.is_there && r.thing.kind == Kind::Trunk).any(|r| {
            let (cx, cy) = self.structures[r.thing.body].center();
            (cx - x).hypot(cy - y) < far
        })
    }

    /// The dark somebody carries: what was only called is gone, that near; not what a lamp lights.
    pub(crate) fn swallow_the_dark(&mut self, round: (f32, f32), far: f32) {
        self.dark = Some((round, far));
    }

    /// The nearest point, on the way there, that a trunk lit by a lamp keeps from whoever comes along it, so
    /// wide on each side: where that way ends then.
    pub(crate) fn stopped_by_a_lit_trunk(&self, from: (f32, f32), to: (f32, f32), half: f32) -> Option<(f32, f32)> {
        let far = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let (ux, uy) = ((to.0 - from.0) / far, (to.1 - from.1) / far);
        let there = self.wood.iter().filter(|r| r.is_there && r.thing.kind == Kind::Trunk);
        let boxes = there.map(|r| self.structures[r.thing.body].bounds());
        let lit: Vec<Rect> = boxes.filter(|&b| self.is_by_a_lamp(b)).collect();
        let is_stopped = |d: usize| {
            let on = |by: f32| (from.0 + d as f32 * ux - by * uy, from.1 + d as f32 * uy + by * ux);
            [0.0, half, -half].into_iter().any(|by| lit.iter().any(|&b| holds(b, on(by))))
        };
        (0..far as usize).find(|&d| is_stopped(d)).map(|d| (from.0 + d as f32 * ux, from.1 + d as f32 * uy))
    }

    fn trunk_on(&self, at: (f32, f32)) -> Option<usize> {
        self.wood.iter().position(|r| holds(self.structures[r.thing.body].bounds(), at))
    }

    /// Whether a trunk stands between two points.
    pub fn is_shaded_by_a_trunk(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        self.trunk_between(from, to).is_some()
    }

    /// The middle of the trunk that stands between two points, if there is one: the nearest to the first.
    pub(crate) fn trunk_between(&self, from: (f32, f32), to: (f32, f32)) -> Option<(f32, f32)> {
        let there = self.wood.iter().filter(|r| r.is_there && r.thing.kind == Kind::Trunk);
        let boxes: Vec<Rect> = there.map(|r| self.structures[r.thing.body].bounds()).collect();
        let far = (to.0 - from.0).hypot(to.1 - from.1);
        let on = |d: usize| {
            let share = d as f32 / far.max(1.0);
            (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1))
        };
        (0..far as usize).find_map(|d| boxes.iter().find(|&&b| holds(b, on(d)))).map(|&b| middle(b))
    }

    /// They come and go for one tick.
    pub(super) fn run_forgotten(&mut self, tick: u64, events: &mut Events) {
        if self.wood.is_empty() {
            return;
        }
        let hears = self.medium.quiet_for() < WOOD_DEAF;
        let ship = self.player_cells();
        let dark = self.dark.take();
        for k in 0..self.wood.len() {
            let Remembered { thing, is_there, until } = self.wood[k];
            let at = self.structures[thing.body].bounds();
            let here = self.is_in(thing.room);
            // What bears the ship stays.
            let bears = thing.kind == Kind::Log && is_there && rects_overlap(at, ship);
            // In the dark somebody carries, only a lamp keeps it there.
            let is_swallowed = dark.is_some_and(|(round, far)| far_from(at, round) < far);
            if here && (hears && !is_swallowed && self.hears_a_call(at) || self.is_by_a_lamp(at)) || bears {
                self.wood[k].until = tick + 1 + WOOD_STAYS;
                // Not where somebody is, and nobody is shut in.
                if !is_there && (thing.kind == Kind::Log || !self.is_taken(at, ship)) {
                    self.comes(k);
                }
            } else if is_there && (is_swallowed || tick >= until) {
                self.leaves(k);
                if thing.kind == Kind::Log {
                    // Not those on the bank.
                    let (x0, y0, x1, y1) = at;
                    self.drown(&[(x0 + BANK, y0 + BANK, x1 - BANK, y1 - BANK)], events);
                }
            }
        }
    }

    /// Whether a wave touches these cells, or those beside them.
    fn hears_a_call(&self, (x0, y0, x1, y1): Rect) -> bool {
        let xs = (x0.saturating_sub(BESIDE), (x1 + BESIDE).min(self.width));
        let ys = y0.saturating_sub(BESIDE)..(y1 + BESIDE).min(self.height);
        ys.into_iter().any(|y| self.medium.highest(y, xs) > WOOD_HEARS)
    }

    /// Whether the ship, or somebody that lives there, is on these cells.
    fn is_taken(&self, at: Rect, ship: Rect) -> bool {
        let is_somebody = |s: &Structure| s.is_enemy() || s.is_of_a_boss() && !s.is_aloft();
        let mut enemies = self.structures.iter().filter(|s| is_somebody(s) && !s.is_broken());
        rects_overlap(at, ship) || enemies.any(|s| rects_overlap(at, s.bounds()))
    }

    fn comes(&mut self, k: usize) {
        let Forgotten { kind, body, .. } = self.wood[k].thing;
        self.wood[k].is_there = true;
        if kind == Kind::Log {
            self.structures[body].goes_away();
            // Those on foot see another way.
            self.obstacle_changes += 1;
        } else {
            self.structures[body].shows_up();
            self.fill_cells(body);
        }
    }

    fn leaves(&mut self, k: usize) {
        let Forgotten { kind, body, .. } = self.wood[k].thing;
        self.wood[k].is_there = false;
        if kind == Kind::Log {
            self.structures[body].shows_up();
            self.obstacle_changes += 1;
        } else {
            self.give_cells_back(body);
            self.structures[body].goes_away();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{HandLamp, Input};
    use crate::footprint::Footprint;
    use crate::map::Map;
    use crate::structure::Structure;

    const ROOM: Rect = (60, 30, 420, 270);

    /// A room of rock with these things nobody remembers, the ship on its left.
    fn arena(things: &[(Kind, Rect)], lamps: &[(f32, f32)]) -> Arena {
        let (x0, y0, x1, y1) = ROOM;
        let around = (0..300).flat_map(|y| (0..480).map(move |x| (x, y)));
        let around = around.filter(|&(x, y)| !(x0..x1).contains(&x) || !(y0..y1).contains(&y));
        let (shape, at) = Footprint::from_cells(around).unwrap();
        let make = |&(kind, r): &(Kind, Rect)| match kind {
            Kind::Trunk => Structure::scenery(r),
            Kind::Log => Structure::ditch_shaped((r.0, r.1), Footprint::rect(r.2 - r.0, r.3 - r.1)),
            Kind::Mirror => Structure::mirror_shaped((r.0, r.1), Footprint::rect(r.2 - r.0, r.3 - r.1)),
        };
        let all = std::iter::once(Structure::bedrock_shaped(at, shape)).chain(things.iter().map(make)).collect();
        let mut map = Map::one_screen((96.0, 150.0), all);
        map.forgotten = (0..things.len()).map(|k| Forgotten { room: ROOM, kind: things[k].0, body: k + 1 }).collect();
        map.hand_lamps = lamps.iter().map(|&hook| HandLamp { room: ROOM, hook }).collect();
        Arena::from_map(&map)
    }

    fn there(a: &Arena) -> usize {
        a.forgotten().filter(|f| f.left.is_some()).count()
    }

    fn wait(a: &mut Arena, ticks: u64) {
        (0..ticks).for_each(|_| drop(a.step(Input::default())));
    }

    const RIGHT: Input =
        Input { move_dir: (0.0, 0.0), fire: [true, false], aim: (1.0, 0.0), bomb: false, action: false };

    /// Eight trunks about: whatever one fires, from wherever, all are gone less than 3.3 s after the last
    /// shot; and what one keeps firing at stays.
    #[test]
    fn all_is_gone_once_one_counts_to_three() {
        let places = [(150, 60), (240, 50), (330, 60), (130, 190), (200, 220), (290, 210), (360, 150), (240, 130)];
        let trunks = places.map(|(x, y)| (Kind::Trunk, (x, y, x + 24, y + 24)));
        for (k, fire) in [[true, false], [true, true], [false, true]].into_iter().enumerate() {
            for (n, from) in [(96.0, 150.0), (210.0, 100.0), (320.0, 180.0), (180.0, 250.0)].into_iter().enumerate() {
                let mut a = arena(&trunks, &[]);
                a.move_player_to(from);
                assert_eq!(there(&a), 0);
                let aim = [(1.0, 0.1), (-1.0, 0.6), (0.2, -1.0)][(k + n) % 3];
                (0..360).for_each(|_| drop(a.step(Input { fire, aim, ..RIGHT })));
                let called = there(&a);
                let gone = (0..1200).find(|_| (a.step(Input::default()), there(&a) == 0).1);
                println!("{fire:?} from {from:?}: {called} there, all gone after {gone:?} ticks");
                assert!(called > 0 && gone.is_some_and(|t| t <= 594), "{fire:?}, {from:?}: {called}, {gone:?}");
            }
        }
        let mut a = arena(&[(Kind::Trunk, (200, 138, 212, 162))], &[]);
        let came = (0..180).find(|_| (a.step(RIGHT), there(&a) == 1).1).expect("it comes");
        assert!(came < 120, "after {came}");
        assert!((0..180 * 20).all(|_| (a.step(RIGHT), there(&a) == 1).1), "for as long as one fires at it");
    }

    #[test]
    fn a_trunk_does_not_come_where_the_ship_is() {
        let mut a = arena(&[(Kind::Trunk, (120, 138, 144, 162)), (Kind::Trunk, (200, 138, 212, 162))], &[]);
        a.move_player_to((132.0, 150.0));
        (0..300).for_each(|_| drop(a.step(RIGHT)));
        assert_eq!(there(&a), 1);
        assert!(!a.is_wall(132, 150) && a.is_wall(205, 150));
        // Nor anything while nobody calls, wherever one goes.
        wait(&mut a, 600);
        assert!(!a.is_wall(205, 150) && a.fits(205.0, 150.0));
    }

    /// On a log, quiet, one stays on it as long as one likes; a trunk at its end goes.
    #[test]
    fn a_log_bears_the_ship_while_all_else_goes() {
        let brook = (Kind::Log, (150, 138, 222, 162));
        let mut a = arena(&[brook, (Kind::Trunk, (222, 138, 234, 162))], &[]);
        assert!(!a.fits(180.0, 150.0), "a brook");
        (0..120).for_each(|_| drop(a.step(RIGHT)));
        assert!(a.fits(180.0, 150.0) && there(&a) == 2);
        a.move_player_to((180.0, 150.0));
        wait(&mut a, 1500);
        assert!(a.fits(180.0, 150.0) && there(&a) == 1);
        a.move_player_to((260.0, 150.0));
        wait(&mut a, WOOD_STAYS + 2);
        assert!(there(&a) == 0 && !a.fits(180.0, 150.0));
    }

    #[test]
    fn the_lantern_keeps_there_what_is_near_it() {
        let mut a =
            arena(&[(Kind::Trunk, (150, 138, 174, 162)), (Kind::Trunk, (300, 138, 324, 162))], &[(96.0, 150.0)]);
        assert!(a.lamp_in_reach());
        wait(&mut a, 10);
        assert_eq!(there(&a), 0, "too far from it");
        let act = Input { action: true, ..Input::default() };
        assert!(a.step(act).taken && !a.lamp_in_reach());
        a.move_player_to((130.0, 150.0));
        wait(&mut a, 2);
        assert_eq!(there(&a), 1);
        assert!(a.step(act).let_go);
        a.move_player_to((230.0, 250.0));
        wait(&mut a, 3000);
        assert_eq!(there(&a), 1, "for as long as it burns there");
        // Whoever comes back finds it on its hook.
        a.put_player((230.0, 250.0));
        wait(&mut a, 2);
        assert!(there(&a) == 0 && a.hand_lamps().next().unwrap().at == (96.0, 150.0));
    }
}
