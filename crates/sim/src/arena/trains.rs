// SPDX-License-Identifier: GPL-3.0-or-later
//! Small trains: an engine runs round and round on its rails, its wagons behind it, and
//! shoves whoever is before it. The trigger is on the tail, between two boards: one only
//! gets it from right behind. Once it is on, that wagon is no more, and the next one shows
//! its own; after the last, the engine stops, unless something else in its room is still to be set off.

use super::ice::ROUND_A_MACHINE;
use super::{Arena, Events, UNIT_RADIUS};
use crate::footprint::Footprint;
use crate::structure::{Rect, Structure, rects_overlap};
use crate::tuning::{TRAIN_SHOVE, TRAIN_SPEED};
use std::f32::consts::TAU;

/// How far the middle of the first wagon is behind that of the engine, and that of each
/// one behind the one before it, in cells.
const FIRST: f32 = 28.0;
const NEXT: f32 = 27.0;
/// The ticks between two places it takes.
const EVERY: u64 = 4;

/// A wagon, by the numbers of its parts: its boards, and the trigger between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wagon {
    pub hull: usize,
    pub trigger: usize,
}

/// A train of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Train {
    /// Its room, without the walls: it only runs while someone is there.
    pub room: Rect,
    /// Its rails, a point every cell, closed; the engine starts on the first one.
    pub rails: Vec<(f32, f32)>,
    pub engine: usize,
    /// From the tail to the engine.
    pub wagons: Vec<Wagon>,
}

impl Train {
    /// The bodies on its rails, its engine too.
    pub(super) fn hulls(&self) -> impl Iterator<Item = usize> + '_ {
        self.wagons.iter().map(|w| w.hull).chain([self.engine])
    }

    /// What one is made of as it starts on these rails: the engine, then the hull and the
    /// trigger of each wagon, from the tail, of these colors.
    pub fn parts(rails: &[(f32, f32)], colors: &[f32], lock: usize) -> Vec<Structure> {
        let mut parts = vec![engine_at(place(rails, 0.0))];
        for (k, &color) in colors.iter().enumerate() {
            let [hull, trigger] = wagon_at(place(rails, -behind(colors.len(), k)), color, lock);
            let mut trigger = trigger;
            if k > 0 {
                // Its turn comes once the one behind it is gone.
                trigger.fall();
            }
            parts.extend([hull, trigger]);
        }
        parts
    }
}

/// How far behind the engine a wagon is, by its place from the tail.
fn behind(wagons: usize, k: usize) -> f32 {
    FIRST + NEXT * (wagons - 1 - k) as f32
}

/// The point so many cells from the start of closed rails, and the way they go there.
fn place(rails: &[(f32, f32)], far: f32) -> ((f32, f32), f32) {
    let on = |v: f32| rails[(v.round() as i64).rem_euclid(rails.len() as i64) as usize];
    let ((ax, ay), (bx, by)) = (on(far - 6.0), on(far + 6.0));
    (on(far), (by - ay).atan2(bx - ax))
}

/// The cells of a shape there: `inside` says which, from how far ahead and aside they are.
fn shape((x, y): (f32, f32), way: f32, inside: impl Fn(f32, f32) -> bool) -> (Footprint, (usize, usize)) {
    const FAR: i64 = 22;
    let (sin, cos) = way.sin_cos();
    let near = |v: f32| (v as i64 - FAR).max(0) as usize..(v as i64 + FAR) as usize;
    let cells = near(y).flat_map(|j| near(x).map(move |i| (i, j))).filter(|&(i, j)| {
        let (dx, dy) = (i as f32 + 0.5 - x, j as f32 + 0.5 - y);
        inside(dx * cos + dy * sin, dx * -sin + dy * cos)
    });
    Footprint::from_cells(cells.collect::<Vec<_>>()).expect("it has cells")
}

/// The engine, its nose narrower.
fn engine_at((at, way): ((f32, f32), f32)) -> Structure {
    let inside =
        |ahead: f32, aside: f32| (-12.0..13.0).contains(&ahead) && aside.abs() <= 9.0 - 0.7 * (ahead - 6.0).max(0.0);
    let (shape, corner) = shape(at, way, inside);
    Structure::scenery_shaped(corner, shape)
}

/// The hull and the trigger of a wagon.
fn wagon_at((at, way): ((f32, f32), f32), color: f32, lock: usize) -> [Structure; 2] {
    let is_trigger = |ahead: f32, aside: f32| (-11.0..3.0).contains(&ahead) && aside.abs() <= 7.0;
    let is_hull =
        |ahead: f32, aside: f32| (-11.0..11.0).contains(&ahead) && aside.abs() <= 10.0 && !is_trigger(ahead, aside);
    let ((hull, hull_at), (trigger, trigger_at)) = (shape(at, way, is_hull), shape(at, way, is_trigger));
    [Structure::scenery_shaped(hull_at, hull), Structure::trigger_shaped(trigger_at, trigger, color, lock)]
}

/// A train in the arena.
#[derive(Clone, Debug)]
pub(super) struct Running {
    pub(super) train: Train,
    /// Where the engine is on its rails, in cells from their start.
    at: f32,
}

impl Running {
    pub(super) fn new(train: Train) -> Self {
        Self { train, at: 0.0 }
    }
}

/// Where the player is once a train took its place, and how fast they go if it shoved them.
#[derive(Clone, Copy)]
struct Aside {
    at: (f32, f32),
    thrown: Option<(f32, f32)>,
}

/// How a train looks: its rails, where its engine is and the way it goes, the middle and
/// the way of each wagon left, from the tail; whether it still runs.
pub struct TrainLook<'a> {
    pub rails: &'a [(f32, f32)],
    pub engine: ((f32, f32), f32),
    pub wagons: Vec<((f32, f32), f32)>,
    pub runs: bool,
}

impl Arena {
    pub fn trains(&self) -> impl Iterator<Item = TrainLook<'_>> + '_ {
        self.trains.iter().map(|Running { train, at }| {
            let left = train.wagons.iter().enumerate().filter(|(_, w)| !self.structures[w.hull].is_broken());
            let wagons: Vec<_> = left.map(|(k, _)| place(&train.rails, at - behind(train.wagons.len(), k))).collect();
            TrainLook { rails: &train.rails, engine: place(&train.rails, *at), runs: self.goes_on(train), wagons }
        })
    }

    pub(super) fn run_trains(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.trains.len() {
            let Running { train, at } = self.trains[k].clone();
            self.uncouple(&train, events);
            let runs = self.goes_on(&train);
            let held = train.hulls().any(|h| {
                let hull = &self.structures[h];
                !hull.is_broken() && self.is_held_by_ice(hull.bounds(), ROUND_A_MACHINE)
            });
            if held || self.is_braked(train.room) || !runs || !tick.is_multiple_of(EVERY) || !self.is_in(train.room) {
                continue;
            }
            let at = (at + TRAIN_SPEED * EVERY as f32).rem_euclid(train.rails.len() as f32);
            if self.put_a_train(&train, at) {
                self.trains[k].at = at;
            }
        }
    }

    /// Whether a train still runs. Without a wagon left it stops, unless something else in its room is still
    /// to be set off: it could stand for good in the way.
    fn goes_on(&self, train: &Train) -> bool {
        let own = |i: usize| train.wagons.iter().any(|w| w.trigger == i);
        let waits = |s: &Structure| s.as_trigger().is_some() && !s.is_on() && !s.is_broken();
        let here = |s: &Structure| crate::structure::rects_overlap(s.bounds(), train.room);
        let mut others = self.structures.iter().enumerate().filter(|(i, s)| waits(s) && here(s) && !own(*i));
        train.wagons.iter().any(|w| !self.structures[w.hull].is_broken()) || others.next().is_some()
    }

    /// The wagon whose trigger is on is no more; the next one shows its own.
    fn uncouple(&mut self, train: &Train, events: &mut Events) {
        for (k, wagon) in train.wagons.iter().enumerate() {
            if !self.structures[wagon.trigger].is_on() || self.structures[wagon.hull].is_broken() {
                continue;
            }
            for i in [wagon.hull, wagon.trigger] {
                self.clear_cells(i);
                self.structures[i].fall();
            }
            events.broken.push(wagon.hull);
            if let Some(next) = train.wagons.get(k + 1) {
                self.structures[next.trigger].shows_up();
                self.fill_cells(next.trigger);
            }
        }
    }

    /// Puts the train there on its rails, the player shoved aside: false, and nothing
    /// done, if someone else is in its way, or the player has nowhere to go.
    fn put_a_train(&mut self, train: &Train, at: f32) -> bool {
        let (engine, way) = place(&train.rails, at);
        let mut parts = vec![(train.engine, engine_at((engine, way)))];
        for (k, wagon) in train.wagons.iter().enumerate() {
            let Some(trigger) = self.structures[wagon.trigger].as_trigger() else { continue };
            let there = place(&train.rails, at - behind(train.wagons.len(), k));
            let [hull, tail] = wagon_at(there, trigger.color, trigger.lock);
            parts.extend([(wagon.hull, hull), (wagon.trigger, tail)]);
        }
        // Those that are not there only follow.
        let stands = |i: usize| !self.structures[i].is_broken();
        let standing: Vec<usize> = parts.iter().map(|p| p.0).filter(|&i| stands(i)).collect();
        let in_the_way = |o: &usize| {
            let other = &self.structures[*o];
            let meets = |(i, s): &(usize, Structure)| standing.contains(i) && other.overlaps(s);
            !other.is_broken() && !parts.iter().any(|p| p.0 == *o) && parts.iter().any(meets)
        };
        for o in (0..self.structures.len()).filter(in_the_way).collect::<Vec<_>>() {
            if !self.shove_an_enemy(o, &parts, &standing, engine) {
                return false;
            }
        }
        standing.iter().for_each(|&i| self.clear_cells(i));
        let aside = self.aside_of(&parts, engine, way);
        if let Some(Aside { at, thrown }) = aside {
            for (i, part) in parts {
                self.structures[i].turn_into(part);
            }
            if let Some(velocity) = thrown {
                (self.player.x, self.player.y) = at;
                self.player.velocity = velocity;
            }
        }
        standing.iter().for_each(|&i| self.fill_cells(i));
        aside.is_some()
    }

    /// Moves an enemy out of the way of a train, to the nearest free place, away from its
    /// engine first: false if there is none, or it is no enemy.
    fn shove_an_enemy(
        &mut self,
        o: usize,
        parts: &[(usize, Structure)],
        train: &[usize],
        (ex, ey): (f32, f32),
    ) -> bool {
        let s = &self.structures[o];
        // Behind its shield, one stops a train, but in a field or a room: nothing stops those there.
        if !s.is_enemy() || s.is_shielded() && !self.lives_here(s) {
            return false;
        }
        let ((x, y), (cx, cy)) = (s.position(), s.center());
        let away = (cy - ey).atan2(cx - ex);
        let turns = [0.0f32, 0.8, -0.8, 1.6, -1.6, 2.4, -2.4, 3.1];
        let places = (1..30).flat_map(|far| {
            turns.map(|turn| {
                let (sin, cos) = (away + turn).sin_cos();
                (x as f32 + far as f32 * cos, y as f32 + far as f32 * sin)
            })
        });
        let player = self.player_cells();
        let (x0, y0, x1, y1) = s.bounds();
        // Put into the shape of another, neither would get out.
        let hooks = |at: (usize, usize), other: &Structure| {
            let boxed = (at.0, at.1, at.0 + x1 - x0, at.1 + y1 - y0);
            self.is_a_field() && self.keep_apart(s, other) && rects_overlap(boxed, other.bounds())
        };
        let is_free = |at: &(usize, usize)| {
            let mut others = self.structures.iter().enumerate().filter(|(i, s)| *i != o && !s.is_broken());
            !s.covers_any_at(*at, player)
                && !parts.iter().any(|(i, p)| train.contains(i) && s.overlaps_at(*at, p))
                && !others.any(|(i, other)| !train.contains(&i) && (s.overlaps_at(*at, other) || hooks(*at, other)))
        };
        let places = places.filter(|&(x, y)| x >= 0.0 && y >= 0.0).map(|(x, y)| (x as usize, y as usize));
        let Some(at) = places.into_iter().find(is_free) else { return false };
        self.clear_cells(o);
        self.structures[o].move_to(at);
        self.fill_cells(o);
        true
    }

    /// Where the player goes as the train takes this place, and how fast, if it shoves
    /// them; `None` if there is nowhere. The train is off the walls meanwhile.
    fn aside_of(&self, parts: &[(usize, Structure)], (ex, ey): (f32, f32), way: f32) -> Option<Aside> {
        let (x, y) = (self.player.x, self.player.y);
        let body = |(x, y): (f32, f32)| {
            let r = UNIT_RADIUS;
            ((x - r) as usize, (y - r) as usize, (x + r) as usize + 1, (y + r) as usize + 1)
        };
        let stands = |i: usize| !self.structures[i].is_broken();
        let clear = |at: (f32, f32)| !parts.iter().any(|(i, s)| stands(*i) && s.covers_any(body(at)));
        if clear((x, y)) {
            return Some(Aside { at: (x, y), thrown: None });
        }
        // To the side they are on, then ahead, then the other side.
        let (sin, cos) = way.sin_cos();
        let side = if (x - ex) * -sin + (y - ey) * cos < 0.0 { -1.0 } else { 1.0 };
        let ways = [(0.8, 0.6 * side), (0.2, side), (1.0, 0.0), (0.2, -side), (-0.7, 0.7 * side)];
        let ways = ways.map(|(a, s)| (a * cos - s * sin, a * sin + s * cos));
        let free = |far: i32, (dx, dy): (f32, f32)| {
            let at = (x + far as f32 * dx, y + far as f32 * dy);
            (clear(at) && self.fits(at.0, at.1)).then_some((at, (dx, dy)))
        };
        let nearest = (1..16).find_map(|far| ways.into_iter().find_map(|to| free(far, to)));
        // In a field, whatever the crowd leaves all round, over its heads: a train there waits for nobody. Its
        // rails are to stay farther than that from any thin wall. The hollow of a wagon is no place to be.
        let in_a_wagon = |at| parts.iter().any(|(i, s)| stands(*i) && rects_overlap(s.bounds(), body(at)));
        let all_round = || {
            let ways = (0..24).map(|k| (k as f32 * TAU / 24.0).sin_cos()).map(|(sin, cos)| (cos, sin));
            (1..30).find_map(|far| ways.clone().find_map(|to| free(far, to).filter(|&(at, _)| !in_a_wagon(at))))
        };
        nearest
            .or_else(|| if self.is_a_field() { all_round() } else { None })
            .map(|(at, (dx, dy))| Aside { at, thrown: Some((TRAIN_SHOVE * dx, TRAIN_SHOVE * dy)) })
    }
}

/// Closed rails through these corners, a point every cell, rounded there.
pub fn smooth(corners: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let sides = corners.iter().zip(corners.iter().cycle().skip(1));
    let square: Vec<(f32, f32)> = sides
        .flat_map(|(&(ax, ay), &(bx, by))| {
            let long = (bx - ax).abs() + (by - ay).abs();
            (0..long as usize).map(move |k| (ax + k as f32 * (bx - ax) / long, ay + k as f32 * (by - ay) / long))
        })
        .collect();
    // The mean of the points around each: a bend of about that length.
    const BEND: i64 = 10;
    let count = square.len() as i64;
    (0..count)
        .map(|k| {
            let around = (-BEND..=BEND).map(|d| square[(k + d).rem_euclid(count) as usize]);
            let (x, y) = around.fold((0.0, 0.0), |sum, p| (sum.0 + p.0, sum.1 + p.1));
            (x / (2 * BEND + 1) as f32, y / (2 * BEND + 1) as f32)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};

    /// Square rails, that turn to the right, their corners cut.
    fn rails() -> Vec<(f32, f32)> {
        let corners = [(120.0, 80.0), (300.0, 80.0), (300.0, 220.0), (120.0, 220.0)];
        smooth(&corners)
    }

    fn arena(at: (f32, f32), colors: &[f32]) -> Arena {
        let rails = rails();
        let mut all = vec![Structure::door((400, 20, 406, 44), 5)];
        all.extend(Train::parts(&rails, colors, 5));
        let wagons = (0..colors.len()).map(|k| Wagon { hull: 2 + 2 * k, trigger: 3 + 2 * k }).collect();
        let mut map = Map::one_screen(at, all);
        map.trains = vec![Train { room: (0, 0, 480, 300), rails, engine: 1, wagons }];
        Arena::from_map(&map)
    }

    #[test]
    fn it_goes_round_and_comes_back() {
        let mut a = arena((210.0, 150.0), &[SHOT_LEVELS[0]]);
        let start = a.trains().next().unwrap().engine.0;
        let mut farthest = 0.0f32;
        let round = (rails().len() as f32 / TRAIN_SPEED) as u64;
        for _ in 0..round + EVERY {
            a.step(Input::default());
            let now = a.trains().next().unwrap().engine.0;
            farthest = farthest.max((now.0 - start.0).hypot(now.1 - start.1));
        }
        let now = a.trains().next().unwrap().engine.0;
        println!("round in {:.1} s", round as f32 / 180.0);
        assert!(farthest > 200.0 && (now.0 - start.0).hypot(now.1 - start.1) < 5.0, "{farthest} {now:?}");
        // Its walls are where it is, and nowhere else.
        let covered =
            |x: usize, y: usize| a.structures().iter().any(|s| !s.is_broken() && s.covers_any((x, y, x + 1, y + 1)));
        assert!((60..240).all(|y| (100..320).all(|x| a.is_wall(x, y) == covered(x, y))));
    }

    #[test]
    fn it_shoves_who_is_before_it_and_does_not_wound() {
        let mut a = arena((210.0, 80.0), &[SHOT_LEVELS[0]]);
        let mut shoved = false;
        for _ in 0..180 * 6 {
            a.step(Input::default());
            let v = a.player().velocity();
            shoved |= v.0.hypot(v.1) > 1.0;
            assert!(a.fits(a.player().x, a.player().y), "never in it");
        }
        assert!(shoved && a.player().hull() == PLAYER_HULL);
    }

    /// Flies behind the last wagon, on the rails, and fires at it.
    fn chases(a: &Arena, k: usize) -> Input {
        let look = a.trains().next().unwrap();
        let Some(&((x, y), way)) = look.wagons.first() else { return Input::default() };
        let (px, py) = (a.player().x, a.player().y);
        let to = (x - 44.0 * way.cos(), y - 44.0 * way.sin());
        Input { move_dir: (to.0 - px, to.1 - py), fire: [k == 0, k == 1], aim: (x - px, y - py), ..Input::default() }
    }

    #[test]
    fn from_behind_wagon_after_wagon_goes_and_the_engine_stops() {
        let mut a = arena((130.0, 160.0), &[SHOT_LEVELS[0], SHOT_LEVELS[2]]);
        let (mut on, mut opened) = (Vec::new(), None);
        for t in 0..180 * 40 {
            let events = a.step(chases(&a, on.len()));
            on.extend(events.triggered);
            if events.opened == [0] {
                opened = Some(t);
                break;
            }
        }
        println!("over after {:?} s", opened.map(|t| t as f32 / 180.0));
        assert!(opened.is_some() && on == [3, 5], "{on:?}");
        a.step(Input::default());
        let stops = a.trains().next().unwrap().engine.0;
        (0..100).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(a.trains().next().unwrap().engine.0, stops);
    }

    #[test]
    fn it_shoves_enemies_and_never_waits_for_them() {
        use crate::waves::{EnemyKind, enemy};
        let mut a = arena((210.0, 150.0), &[SHOT_LEVELS[0]]);
        // Too slow to get off its rails.
        for x in [150, 200, 250] {
            a.add_structure(enemy(EnemyKind::Weasel, (x, 75), SHOT_LEVELS[2], 1, 0).with_speed(0.001));
        }
        let start = a.trains().next().unwrap().engine.0;
        (0..180 * 4).for_each(|_| drop(a.step(Input::default())));
        let now = a.trains().next().unwrap().engine.0;
        assert!((now.0 - start.0).hypot(now.1 - start.1) > 150.0, "{now:?}");
        assert_eq!(a.enemies_left(), 3);
        let alive: Vec<&Structure> = a.structures().iter().filter(|s| !s.is_broken()).collect();
        assert!(alive.iter().enumerate().all(|(i, s)| !alive[..i].iter().any(|o| o.overlaps(s))));
    }

    #[test]
    fn from_the_side_nothing_happens() {
        let mut a = arena((210.0, 150.0), &[SHOT_LEVELS[0]]);
        for _ in 0..180 * 3 {
            let ((x, y), _) = a.trains().next().unwrap().wagons[0];
            // Square to it, along the first side only.
            let aim = (x - a.player().x, y - a.player().y);
            let square = (x - a.player().x).abs() < 20.0;
            assert!(a.step(Input { fire: [square, false], aim, ..Input::default() }).triggered.is_empty());
        }
    }
}
