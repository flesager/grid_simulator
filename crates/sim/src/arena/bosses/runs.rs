// SPDX-License-Identifier: GPL-3.0-or-later
//! What runs front first, seen from above: a fox, a wolf, a ship. Several bodies may, each on a
//! way of its own.

use super::middle;
use crate::arena::{Arena, Events, unit};
use crate::boss::drawing::POSES;
use crate::boss::kit::Play;
use crate::structure::{Rect, Structure};
use std::f32::consts::{PI, TAU};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// How far from one's side of it one is run over, in cells.
const TOUCHES: f32 = 2.0;

/// How much narrower its head is than its widest, for how near a wall it gets.
const NARROW: f32 = 0.5;

/// Where a body that runs is, to a hair, and where it goes to.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Run {
    pub(crate) at: Spot,
    pub(crate) to: Spot,
}

impl Run {
    /// Where it is so many cells farther on, never beyond where it goes, and how far that was.
    pub(crate) fn on_by(&self, speed: f32) -> (Spot, f32) {
        let (dx, dy) = (self.to.0 - self.at.0, self.to.1 - self.at.1);
        let far = dx.hypot(dy);
        let by = speed.min(far) / far.max(0.01);
        ((self.at.0 + by * dx, self.at.1 + by * dy), far)
    }
}

/// The way along the walls of a room, as near them as a body holds: a rectangle.
struct Bank {
    middle: Spot,
    half: Spot,
    long: f32,
}

impl Bank {
    fn of(room: Rect, reach: f32) -> Self {
        let half = |low: usize, high: usize| ((high - low) as f32 / 2.0 - reach - 2.0).max(1.0);
        let half = (half(room.0, room.2), half(room.1, room.3));
        Self { middle: middle(room), half, long: 4.0 * (half.0 + half.1) }
    }

    /// How far along it the nearest place to a point is, from its upper left corner, clockwise.
    fn along(&self, (x, y): Spot) -> f32 {
        let (w, h) = self.half;
        let (x, y) = (x - self.middle.0, y - self.middle.1);
        let (nx, ny) = (x.clamp(-w, w), y.clamp(-h, h));
        // To the nearest of its sides, in cells.
        let sides = [
            (ny + h, nx + w),
            (w - nx, 2.0 * w + ny + h),
            (h - ny, 3.0 * w + 2.0 * h - nx),
            (nx + w, 4.0 * w + 3.0 * h - ny),
        ];
        sides.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(0.0, |s| s.1)
    }

    fn spot(&self, along: f32) -> Spot {
        let ((w, h), (cx, cy)) = (self.half, self.middle);
        let s = along.rem_euclid(self.long);
        let (x, y) = match s {
            s if s < 2.0 * w => (s - w, -h),
            s if s < 2.0 * (w + h) => (w, s - 2.0 * w - h),
            s if s < 4.0 * w + 2.0 * h => (3.0 * w + 2.0 * h - s, h),
            s => (-w, 4.0 * w + 3.0 * h - s),
        };
        (cx + x, cy + y)
    }
}

impl Arena {
    /// Where one gets to in a tick that goes round the ship, that far from it, as fast as that.
    pub(crate) fn round_the_ship(&self, body: usize, at: Spot, far: f32, way: f32, speed: f32) -> Spot {
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        let away = dx.hypot(dy).max(1.0);
        let back = ((away - far) * 0.04).clamp(-1.0, 1.0);
        let (x, y) = (way * -dy / away + back * dx / away, way * dx / away + back * dy / away);
        let long = x.hypot(y).max(1.0);
        self.spot_for(body, (at.0 + speed * x / long, at.1 + speed * y / long))
    }

    /// Whether the ship fires at that point now: keys down, and nothing said of what is between.
    pub(crate) fn is_fired_at(&self, (x, y): Spot, wide: f32) -> bool {
        let (dx, dy) = (x - self.player.x, y - self.player.y);
        let (ux, uy) = self.player.aim;
        let along = dx * ux + dy * uy;
        self.key_down && along > 0.0 && (dy * ux - dx * uy).abs() < wide
    }

    /// It gets ready from where it is: where it goes is said later.
    pub(crate) fn takes_its_mark(&self, play: &mut Play, body: usize) {
        play.runs[body].at = self.points(body).0;
    }

    /// Settles its way: through where the player will be in so many ticks, on to the wall.
    pub(crate) fn settle_a_run(&self, play: &mut Play, body: usize, ahead: u64) {
        self.takes_its_mark(play, body);
        let (from, to) = (play.runs[body].at, self.player_soon_at(ahead));
        play.runs[body].to = self.end_of_a_run(body, from, (to.0 - from.0, to.1 - from.1));
    }

    /// It goes backward, away from a point, that much, as it is turned.
    pub(crate) fn backs_away(&mut self, play: &mut Play, body: usize, (x, y): Spot, by: f32) {
        let at = play.runs[body].at;
        let far = (at.0 - x).hypot(at.1 - y).max(1.0);
        let next = (at.0 + by * (at.0 - x) / far, at.1 + by * (at.1 - y) / far);
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        if self.put_a_runner(body, next, pose) {
            play.runs[body].at = next;
        }
    }

    /// What stands on the way it settled ends it there: it shows no more than it will run.
    pub(crate) fn stop_before_what_stands(&self, play: &mut Play, body: usize) {
        const EVERY: f32 = 4.0;
        let Run { at, to } = play.runs[body];
        let long = (to.0 - at.0).hypot(to.1 - at.1);
        let pose = self.pose_facing(body, (to.0 - at.0, to.1 - at.1), POSES);
        let on = |far: f32| (at.0 + far * (to.0 - at.0) / long, at.1 + far * (to.1 - at.1) / long);
        // Once it has turned: it is free where it is.
        let blocked = |k: &usize| {
            let there = self.drawn_parts_at(body, on(EVERY * *k as f32), pose).into_iter();
            !self.is_clear(&there.filter(|(i, _)| !self.structures[*i].is_broken()).collect::<Vec<_>>())
        };
        if let Some(k) = (4..(long / EVERY) as usize).find(blocked) {
            play.runs[body].to = on(EVERY * (k as f32 - 1.5));
        }
    }

    /// Whatever it was about to do, it goes on the way it faces, to the wall.
    pub(crate) fn keep_straight_on(&self, play: &mut Play, body: usize) {
        self.takes_its_mark(play, body);
        let (at, angle) = self.points(body);
        play.runs[body].to = self.end_of_a_run(body, at, (100.0 * angle.cos(), 100.0 * angle.sin()));
    }

    /// Where it gets to that way, its nose at the wall.
    pub(crate) fn end_of_a_run(&self, body: usize, from: Spot, (dx, dy): Spot) -> Spot {
        let (ux, uy) = unit((dx, dy)).unwrap_or((1.0, 0.0));
        let (room, (ahead, _, aside)) = (self.lair.as_ref().expect("a boss has a lair").room, self.measures(body));
        // How far on each side of its point it goes, across the map and down, as it runs that way.
        let aside = NARROW * aside;
        let (wide, high) = (ahead * ux.abs() + aside * uy.abs() + 2.0, ahead * uy.abs() + aside * ux.abs() + 2.0);
        let left = |v: f32, d: f32, low: f32, high: f32| match d {
            d if d > 0.01 => ((high - v) / d).max(0.0),
            d if d < -0.01 => ((low - v) / d).max(0.0),
            _ => f32::MAX,
        };
        let across = left(from.0, ux, room.0 as f32 + wide, room.2 as f32 - wide);
        let long = across.min(left(from.1, uy, room.1 as f32 + high, room.3 as f32 - high));
        let to = |back: f32| (from.0 + (long - back).max(0.0) * ux, from.1 + (long - back).max(0.0) * uy);
        // Then as far as its very shape goes, turned that way.
        let (first, pose) = (to(0.0), self.pose_facing(body, (ux, uy), POSES));
        let there: Vec<_> = self.drawn_parts_at(body, first, pose).into_iter().collect();
        let there: Vec<_> = there.into_iter().filter(|(i, _)| !self.structures[*i].is_broken()).collect();
        let holds = |at: &Spot| {
            let by = ((at.0 - first.0).round() as i64, (at.1 - first.1).round() as i64);
            let moved = |(i, s): &(usize, Structure)| (*i, super::bodies::moved_with(s, (0, 0), by));
            self.is_off_the_rock(&there.iter().map(moved).collect::<Vec<_>>())
        };
        (0..20).map(|k| to(2.0 * k as f32)).find(holds).unwrap_or_else(|| to(40.0))
    }

    /// How far ahead of the point it turns round it goes, how far behind, and how far on each side,
    /// as it is drawn: what stands of it.
    fn measures(&self, body: usize) -> (f32, f32, f32) {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let home = &lair.boss.bodies[body];
        let (cx, cy) = (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1);
        let (fx, fy) = crate::structure::outward(lair.boss.facing);
        let parts = boss.parts.iter().zip(&lair.structures).filter(|(p, _)| p.body == body);
        let boxes = parts.filter(|(p, _)| !self.structures[p.number].is_broken()).map(|(_, s)| s.bounds());
        let corners = boxes.flat_map(|(x0, y0, x1, y1)| [(x0, y0), (x1, y0), (x0, y1), (x1, y1)]);
        corners.fold((0.0f32, 0.0f32, 0.0f32), |(ahead, behind, aside), (x, y)| {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let (along, across) = (dx * fx + dy * fy, (dx * fy - dy * fx).abs());
            (ahead.max(along), behind.max(-along), aside.max(across))
        })
    }

    /// The nearest place to a point where that body holds in its room, however it is turned.
    pub(crate) fn spot_for(&self, body: usize, at: Spot) -> Spot {
        self.spot_with(self.reach_of(body), at)
    }

    /// The same for one that goes so far from the point it turns round: measured once, if one asks
    /// for many places.
    pub(super) fn spot_with(&self, reach: f32, (x, y): Spot) -> Spot {
        let (room, reach) = (self.lair.as_ref().expect("a boss has a lair").room, reach + 2.0);
        let hold = |v: f32, low: usize, high: usize| {
            let (low, high) = (low as f32 + reach, high as f32 - reach);
            if low < high { v.clamp(low, high) } else { (low + high) / 2.0 }
        };
        (hold(x, room.0, room.2), hold(y, room.1, room.3))
    }

    /// Turns to face where it goes, so many steps of its drawing at most.
    pub(crate) fn turn_to_its_way(&mut self, play: &Play, body: usize, most: u32) {
        let Run { at, to } = play.runs[body];
        let pose = self.pose_facing(body, (to.0 - at.0, to.1 - at.1), most);
        self.put_a_runner(body, at, pose);
    }

    /// Goes on toward where it goes, that fast, in cells per tick, turning so many steps at most:
    /// whether it is there. Rock in its way ends it too.
    pub(crate) fn run_on(&mut self, play: &mut Play, body: usize, speed: f32, most: u32) -> bool {
        let Run { at, to } = play.runs[body];
        let (dx, dy) = (to.0 - at.0, to.1 - at.1);
        let far = dx.hypot(dy);
        if far < 1.0 {
            return true;
        }
        let by = speed.min(far);
        let next = (at.0 + by * dx / far, at.1 + by * dy / far);
        let pose = self.pose_facing(body, (dx, dy), most);
        if self.put_a_runner(body, next, pose) {
            play.runs[body].at = next;
            return far <= speed;
        }
        true
    }

    /// Puts it at the nearest place where it holds, however it turns.
    pub(crate) fn off_the_walls(&mut self, body: usize) {
        let (at, pose) = (self.points(body).0, self.boss.as_ref().expect("a boss").bodies[body].pose);
        self.put_a_runner(body, self.spot_for(body, at), pose);
    }

    /// Off the wall it got too near to turn: a step to the middle of its room.
    fn back_off(&mut self, play: &mut Play, body: usize) {
        let at = self.points(body).0;
        let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let far = (cx - at.0).hypot(cy - at.1).max(1.0);
        let next = (at.0 + 1.5 * (cx - at.0) / far, at.1 + 1.5 * (cy - at.1) / far);
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        self.put_a_runner(body, next, pose);
        self.takes_its_mark(play, body);
    }

    /// Goes round its room, its front ahead, as near the walls as it holds: `way` is 1 or -1.
    pub(crate) fn lap(&mut self, play: &mut Play, body: usize, speed: f32, way: f32) {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let ((cx, cy), reach) = (middle(room), self.reach_of(body) + 3.0);
        let (wide, high) = ((room.2 - room.0) as f32 / 2.0 - reach, (room.3 - room.1) as f32 / 2.0 - reach);
        let at = play.runs[body].at;
        let angle = ((at.1 - cy) / high).atan2((at.0 - cx) / wide) + way * 0.4;
        play.runs[body].to = (cx + wide * angle.cos(), cy + high * angle.sin());
        if self.run_on(play, body, speed, 5) {
            self.back_off(play, body);
        }
    }

    /// Its first body is at the nearest place to that point from now on, as long as nobody comes.
    pub(crate) fn wait_there(&mut self, at: Spot) {
        let (to, from) = (self.spot_for(0, at), self.points(0).0);
        let by = ((to.0 - from.0).round() as i64, (to.1 - from.1).round() as i64);
        let numbers = self.numbers_of(0);
        let moved = |s: &Structure| super::bodies::moved_with(s, (0, 0), by);
        let parts = numbers.iter().map(|&i| (i, moved(&self.structures[i]))).collect();
        if !self.place_parts(parts, None) {
            return;
        }
        let (boss, lair) = (self.boss.as_mut().expect("a boss"), self.lair.as_mut().expect("a boss has a lair"));
        for body in [&mut boss.bodies[0], &mut lair.boss.bodies[0]] {
            body.corner = (body.corner.0 + by.0, body.corner.1 + by.1);
        }
        for (part, s) in lair.boss.parts.iter().zip(&mut lair.structures).filter(|(p, _)| p.body == 0) {
            *s = moved(s);
            debug_assert!(numbers.contains(&part.number));
        }
    }

    /// Goes to the player: straight there by land or by ice, else along the bank to the nearest
    /// place.
    pub(crate) fn walk_by_land_or_ice(&mut self, play: &mut Play, body: usize, speed: f32) {
        let ((x, y), at) = (self.points(body).0, play.runs[body].at);
        if (at.0 - x).hypot(at.1 - y) > 2.0 {
            self.takes_its_mark(play, body);
        }
        let (at, me) = (play.runs[body].at, (self.player.x, self.player.y));
        let far = (me.0 - at.0).hypot(me.1 - at.1);
        // Nearly there: they may stand in a corner it does not hold in.
        if self.dry_way(at, me) >= far - 2.0 {
            let to = self.spot_for(body, me);
            if (to.0 - at.0).hypot(to.1 - at.1) > 2.0 {
                play.runs[body].to = to;
                self.run_on(play, body, speed, 3);
            } else {
                play.runs[body].to = me;
                self.turn_to_its_way(play, body, 3);
            }
        } else {
            self.follow_the_bank(play, body, speed, 0.0);
        }
    }

    /// How far off the way it faces a point is from a body, in radians, on either side.
    pub(crate) fn off_the_bow(&self, body: usize, (px, py): Spot) -> f32 {
        let ((x, y), angle) = self.points(body);
        (((py - y).atan2(px - x) - angle + PI).rem_euclid(TAU) - PI).abs()
    }

    /// Goes on the way it faces, as a ship does, and turns to its way round the room, a step of
    /// its drawing every so many ticks: never if that is 0. It only turns where the room ends.
    pub(crate) fn sail(&mut self, play: &mut Play, body: usize, speed: f32, turns_every: u64) {
        let ((x, y), angle) = self.points(body);
        let at = play.runs[body].at;
        let at = if (at.0 - x).hypot(at.1 - y) > 2.0 { (x, y) } else { at };
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let ((cx, cy), reach) = (middle(room), self.reach_of(body) + 3.0);
        let (wide, high) = ((room.2 - room.0) as f32 / 2.0 - reach, (room.3 - room.1) as f32 / 2.0 - reach);
        let (wide, high) = (wide.max(20.0), high.max(20.0));
        // Ahead on an oval, the way she goes round.
        let ahead = ((at.1 - cy) / high).atan2((at.0 - cx) / wide) + play.way as f32 * 0.9;
        let to = (cx + 0.9 * wide * ahead.cos(), cy + 0.9 * high * ahead.sin());
        let turns = turns_every > 0 && self.tick.is_multiple_of(turns_every);
        let pose = self.pose_facing(body, (to.0 - at.0, to.1 - at.1), u32::from(turns));
        let next = (at.0 + speed * angle.cos(), at.1 + speed * angle.sin());
        let next = self.spot_for(body, next);
        play.runs[body].to = to;
        play.runs[body].at = if self.put_a_runner(body, next, pose) { next } else { at };
    }

    /// How many blocks of ice there are so far ahead of it, on so wide a disc.
    pub(crate) fn ice_ahead_of(&self, body: usize, far: f32, radius: f32) -> usize {
        let ((x, y), angle) = self.points(body);
        let (bx, by) = (x + far * angle.cos(), y + far * angle.sin());
        let near = |b: Rect| (middle(b).0 - bx).hypot(middle(b).1 - by) < radius;
        self.ice().filter(|b| b.frozen && near(b.bounds)).count()
    }

    /// Breaks the ice under a body, and so far round its box.
    pub(crate) fn break_the_ice_round(&mut self, body: usize, far: f32) {
        let ((x, y), angle) = self.points(body);
        let (ahead, behind, aside) = self.measures(body);
        let (sin, cos) = angle.sin_cos();
        self.turn_the_waters(false, |(px, py)| {
            let (dx, dy) = (px - x, py - y);
            let (along, across) = (dx * cos + dy * sin, (dy * cos - dx * sin).abs());
            (-behind - far..ahead + far.min(0.5 * far + 8.0)).contains(&along) && across < aside + far
        });
    }

    /// Where it gets to that way before a wall, however it is turned.
    pub(crate) fn end_of_a_slide(&self, body: usize, from: Spot, (dx, dy): Spot) -> Spot {
        let far = dx.hypot(dy).max(0.01);
        let on = |k: usize| (from.0 + 2.0 * k as f32 * dx / far, from.1 + 2.0 * k as f32 * dy / far);
        let reach = self.reach_of(body);
        (0..300).map(on).take_while(|&p| self.spot_with(reach, p) == p).last().unwrap_or(from)
    }

    /// Slides several bodies together to where the first one goes, that fast, turned so many steps
    /// further: whether they are there, or something stops them.
    pub(crate) fn slide_together(&mut self, play: &mut Play, bodies: &[usize], speed: f32, turns: i64) -> bool {
        let Run { at, to } = play.runs[0];
        let far = (to.0 - at.0).hypot(to.1 - at.1);
        let by = speed.min(far) / far.max(0.01);
        let next = (at.0 + by * (to.0 - at.0), at.1 + by * (to.1 - at.1));
        let pose =
            |b: usize| crate::boss::drawing::turned_further(self.boss.as_ref().expect("a boss").bodies[b].pose, turns);
        let places: Vec<_> =
            bodies.iter().filter(|&&b| self.body_box(b).is_some()).map(|&b| (b, next, pose(b))).collect();
        let (px, py) = (self.player.x - next.0, self.player.y - next.1);
        let off = px.hypot(py).max(1.0);
        let out = |by: f32| (by * px / off, by * py / off);
        let goes = self.place_bodies(
            &places,
            [out(2.0), out(4.0), out(8.0), (out(6.0).1, -out(6.0).0), (-out(6.0).1, out(6.0).0)],
        );
        if goes {
            play.runs[0].at = next;
        }
        !goes || far <= speed
    }

    /// Whether there is land here, and water between it and the walls.
    pub(crate) fn is_on_an_isle(&self, at: Spot) -> bool {
        let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        // Outward from the middle, along both axes: water is met on the way.
        let out = |dx: f32, dy: f32| {
            (1..60).any(|k| self.ice_at((at.0 + dx * 6.0 * k as f32, at.1 + dy * 6.0 * k as f32)).is_some())
        };
        let away = (if at.0 < cx { -1.0 } else { 1.0 }, if at.1 < cy { -1.0 } else { 1.0 });
        self.ice_at(at).is_none() && out(away.0, 0.0) && out(0.0, away.1)
    }

    /// A body that was not there yet is, where another one is, at that step of its turn.
    pub(crate) fn show_a_body(&mut self, body: usize, by: usize, pose: u32) {
        let at = self.points(by).0;
        self.put_there(&[(body, at, pose)], true);
        self.find_room_for_the_player();
    }

    /// Along the banks of its room to the player, or to the point so far ahead of them: it goes the
    /// shorter way, and looks at them once there. Whether it is.
    pub(crate) fn follow_the_bank(&mut self, play: &mut Play, body: usize, speed: f32, ahead: f32) -> bool {
        // Something moved it, or it only begins.
        let ((x, y), at) = (self.points(body).0, play.runs[body].at);
        if (at.0 - x).hypot(at.1 - y) > 2.0 {
            self.takes_its_mark(play, body);
        }
        let bank = Bank::of(self.lair.as_ref().expect("a boss has a lair").room, self.reach_of(body));
        let at = play.runs[body].at;
        let (here, there) = (bank.along(at), bank.along((self.player.x, self.player.y)) + ahead);
        let left = (there - here + bank.long / 2.0).rem_euclid(bank.long) - bank.long / 2.0;
        if left.abs() < 12.0 {
            play.runs[body].to = (self.player.x, self.player.y);
            self.turn_to_its_way(play, body, 3);
            return true;
        }
        play.runs[body].to = bank.spot(here + left.clamp(-24.0, 24.0));
        if self.run_on(play, body, speed, 5) {
            self.back_off(play, body);
        }
        false
    }

    /// The step of its turn that has its front that way: so many further than now at most.
    fn pose_facing(&self, body: usize, (dx, dy): Spot, most: u32) -> u32 {
        let (_, angle) = self.points(body);
        let off = (dy.atan2(dx) - angle + PI).rem_euclid(TAU) - PI;
        let steps = (off * POSES as f32 / TAU).round().clamp(-(most as f32), most as f32) as i64;
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        crate::boss::drawing::turned_further(pose, steps)
    }

    /// Puts it there, whoever is in its way pushed along or aside.
    fn put_a_runner(&mut self, body: usize, at: Spot, pose: u32) -> bool {
        let from = self.points(body).0;
        let along = (at.0 - from.0, at.1 - from.1);
        let (px, py) = (self.player.x - at.0, self.player.y - at.1);
        let off = px.hypot(py).max(1.0);
        let out = |by: f32| (by * px / off, by * py / off);
        // Pinned against a wall: aside, whichever way there is.
        let long = along.0.hypot(along.1).max(0.01);
        let aside = |by: f32| (-by * along.1 / long, by * along.0 / long);
        let pushes = [along, (2.0 * along.0, 2.0 * along.1), out(3.0), out(6.0), out(12.0)];
        let pushes = pushes.into_iter().chain([20.0, -20.0, 34.0, -34.0, 50.0, -50.0].map(aside));
        self.place_bodies(&[(body, at, pose)], pushes)
    }

    /// Runs over whoever is right by one of its bodies.
    pub(crate) fn run_over(&mut self, body: usize, events: &mut Events) {
        let around = self.box_around_player(TOUCHES);
        let touches = self.numbers_of(body).into_iter().map(|i| &self.structures[i]);
        let touches = touches.filter(|s| !s.is_aloft()).any(|s| s.covers_any(around));
        if touches && self.held.is_none() {
            let (x, y) = self.body_box(body).map_or((0.0, 0.0), middle);
            let (dx, dy) = (self.player.x - x, self.player.y - y);
            let far = dx.hypot(dy).max(1.0);
            self.hit_player((dx / far, dy / far), events);
        }
    }

    /// How near the line it runs on is, for who has to get out of its way: where from, where to,
    /// how far on each side.
    pub(crate) fn way_of_a_run(&self, play: &Play, body: usize, half: f32) -> (Spot, Spot, f32) {
        (self.points(body).0, play.runs[body].to, half)
    }
}
