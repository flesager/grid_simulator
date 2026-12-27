// SPDX-License-Identifier: GPL-3.0-or-later
//! The bodies of a boss: where they are, on the ground or off it, how they move, turn,
//! take off, land and go home, all that is in their way kept in mind.

use super::{BOSS_REACHES, Drawn, Moved, NICHES, OUT_OF_IT, around_both, middle};
use crate::arena::projectiles::around;
use crate::arena::{Arena, Events};
use crate::boss::Part;
use crate::boss::drawing::{POSES, turned_by};
use crate::structure::{Rect, Structure, rects_overlap};
use crate::tuning::{BOSS_SNAP, HOLLOWS_KEEP, SHOTS_MAKE, TURNING_BITES};
use std::f32::consts::FRAC_PI_2;

impl Arena {
    /// How many bodies it has, broken ones included.
    pub(super) fn body_count(&self) -> usize {
        self.boss.as_ref().map_or(0, |b| b.bodies.len())
    }

    /// The parts of one of its bodies that stand, by number.
    pub(super) fn numbers_of(&self, body: usize) -> Vec<usize> {
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(|p| p.body == body);
        parts.map(|p| p.number).filter(|&i| !self.structures[i].is_broken()).collect()
    }

    /// The same, without what fell or grew beside the boss.
    fn parts_of(&self, body: usize) -> impl Iterator<Item = &Structure> + '_ {
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(move |p| p.body == body && !p.beside);
        parts.map(|p| &self.structures[p.number]).filter(|s| !s.is_broken())
    }

    /// The box around what stands of one of its bodies, if anything does.
    pub(super) fn body_box(&self, body: usize) -> Option<Rect> {
        self.parts_of(body).map(Structure::bounds).reduce(around_both)
    }

    /// The same, or that of the whole boss for one wholly broken.
    pub(super) fn box_or_all(&self, body: usize) -> Rect {
        self.body_box(body).unwrap_or_else(|| self.boss_box())
    }

    pub(super) fn body_middle(&self, body: usize) -> (f32, f32) {
        middle(self.box_or_all(body))
    }

    /// The first of its bodies that stands.
    pub(super) fn first_body(&self) -> usize {
        (0..self.body_count()).find(|&b| self.body_box(b).is_some()).unwrap_or(0)
    }

    /// Whether one of its bodies is off the ground.
    pub(super) fn is_body_aloft(&self, body: usize) -> bool {
        self.parts_of(body).any(Structure::is_aloft)
    }

    /// The standing parts of a body, its middle there, at this step of its turn; and where
    /// its drawing starts then.
    pub(super) fn body_at(&self, body: usize, (x, y): (f32, f32), pose: u32) -> (Vec<(usize, Structure)>, (i64, i64)) {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let (now, home) = (&boss.bodies[body], &lair.boss.bodies[body]);
        let of_it = |p: &&Part| p.body == body && !self.structures[p.number].is_broken();
        let to = |v: f32, pivot: f32| (v - pivot).round() as i64;
        let corner = (to(x, now.pivot.0), to(y, now.pivot.1));
        if pose == now.pose {
            // Only farther on.
            let moved = |p: &Part| (p.number, moved_with(&self.structures[p.number], now.corner, corner));
            return (boss.parts.iter().filter(of_it).map(moved).collect(), corner);
        }
        // Turned where it is drawn, then moved: at its place its drawing may start off the
        // map.
        let drawn = boss.parts.iter().zip(&lair.structures).filter(|(p, _)| of_it(p));
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = drawn.map(|(p, s)| (p.number, s.clone())).unzip();
        // Nothing of it stands: only its place goes on.
        if drawn.is_empty() {
            return (Vec::new(), corner);
        }
        let pivot = (home.corner.0 as f32 + now.pivot.0, home.corner.1 as f32 + now.pivot.1);
        let turned = turned_by(&drawn, pivot, pose).into_iter().map(|s| moved_with(&s, home.corner, corner));
        (numbers.into_iter().zip(turned).collect(), corner)
    }

    /// All the parts of a body, broken ones too, as they are drawn, the point it turns round
    /// there, at this step of its turn.
    pub(super) fn drawn_parts_at(&self, body: usize, (x, y): (f32, f32), pose: u32) -> Vec<(usize, Structure)> {
        let (boss, lair) = (self.boss.as_ref().expect("a boss"), self.lair.as_ref().expect("a boss has a lair"));
        let home = &lair.boss.bodies[body];
        let drawn = boss.parts.iter().zip(&lair.structures).filter(|(p, _)| p.body == body);
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = drawn.map(|(p, s)| (p.number, s.clone())).unzip();
        let pivot = (home.corner.0 as f32 + home.pivot.0, home.corner.1 as f32 + home.pivot.1);
        let to = ((x - home.pivot.0).round() as i64, (y - home.pivot.1).round() as i64);
        let turned = turned_by(&drawn, pivot, pose).into_iter().map(|s| moved_with(&s, home.corner, to));
        numbers.into_iter().zip(turned).collect()
    }

    /// Whether these parts, as they would be, are in the room of the boss and off all that
    /// is not it: the corners of a room are not all open.
    pub(super) fn is_off_the_rock(&self, parts: &[(usize, Structure)]) -> bool {
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let mut rock = self.structures.iter().filter(|o| !o.is_of_a_boss() && !o.is_broken());
        let inside = parts.iter().all(|(_, s)| {
            let (x0, y0, x1, y1) = s.bounds();
            x0 >= room.0 && y0 >= room.1 && x1 <= room.2 && y1 <= room.3
        });
        inside && !rock.any(|o| parts.iter().any(|(_, s)| o.overlaps(s)))
    }

    /// Puts bodies there, their middle and the step of their turn, all at once, over one
    /// another and over those that stay where they are; the player
    /// in their way is pushed by the first of these that does. False, and nothing done, if
    /// none does, or rock is in the way.
    pub(super) fn place_bodies(
        &mut self,
        places: &[(usize, (f32, f32), u32)],
        pushes: impl IntoIterator<Item = (f32, f32)>,
    ) -> bool {
        // Those that stay are in the list too, or they would be in the way.
        let stays = (0..self.body_count()).filter(|&b| !places.iter().any(|p| p.0 == b) && self.body_box(b).is_some());
        let stay = stays.map(|b| (b, self.points(b).0, self.boss.as_ref().expect("a boss").bodies[b].pose));
        let places: Vec<_> = stay.chain(places.iter().copied()).collect();
        let mut parts = Vec::new();
        let mut bodies = Vec::new();
        for (body, at, pose) in places {
            let (moved, corner) = self.body_at(body, at, pose);
            parts.extend(moved);
            bodies.push((body, corner, pose));
        }
        if !pushes.into_iter().any(|push| self.place_parts(parts.clone(), Some(push))) {
            return false;
        }
        let boss = self.boss.as_mut().expect("a boss");
        for (body, corner, pose) in bodies {
            (boss.bodies[body].corner, boss.bodies[body].pose) = (corner, pose);
        }
        true
    }

    /// Turns the parts of one of its bodies of these names round a point, to this step
    /// of a whole turn from how it is drawn. The player in the way is swept along;
    /// some of its parts bite. Nothing done if rock is in the way.
    pub(super) fn turn_round(
        &mut self,
        body: usize,
        (cx, cy): (f32, f32),
        pose: u32,
        turns: impl Fn(&str) -> bool,
        bites: Option<&[&'static str]>,
        events: &mut Events,
    ) {
        let (Some(boss), Some(lair)) = (self.boss.as_ref(), self.lair.as_ref()) else { return };
        let (numbers, drawn): (Vec<usize>, Vec<Structure>) = (boss.parts.iter().zip(&lair.structures))
            .filter(|(p, _)| p.body == body && turns(p.name) && !self.structures[p.number].is_broken())
            .map(|(p, s)| (p.number, moved_with(s, lair.boss.bodies[body].corner, boss.bodies[body].corner)))
            .unzip();
        let parts: Vec<(usize, Structure)> = numbers.into_iter().zip(turned_by(&drawn, (cx, cy), pose)).collect();
        // Rock in its way, never seen: it waits.
        if !self.is_clear(&parts) {
            return;
        }
        // The way it goes where the player is, and away from the middle: the shorter one
        // from the step it was at.
        let clockwise = (pose + POSES - boss.bodies[body].pose) % POSES < POSES / 2;
        let (dx, dy) = (self.player.x - cx, self.player.y - cy);
        let far = dx.hypot(dy).max(1.0);
        let way = if clockwise { 1.0 } else { -1.0 };
        let (out, along) = ((dx / far, dy / far), (-dy / far * way, dx / far * way));
        let near = self.box_around_player(TURNING_BITES);
        let bitten = |i: usize| bites.is_some_and(|names| names.iter().any(|name| boss.named(name).any(|n| n == i)));
        if parts.iter().any(|(i, s)| bitten(*i) && s.covers_any(near)) {
            self.hit_player((out.0 * 0.6 + along.0 * 0.8, out.1 * 0.6 + along.1 * 0.8), events);
        }
        // Along with it, or aside, a little more each time.
        let pushes = [2.0f32, 3.0, 4.0, 6.0].into_iter().flat_map(|by| {
            [(1.0f32, 0.0f32), (0.7, 0.7), (0.0, 1.0), (-0.7, 0.7)]
                .map(|(a, o)| (by * (a * along.0 + o * out.0), by * (a * along.1 + o * out.1)))
        });
        let moved = pushes.into_iter().any(|push| self.place_parts(parts.clone(), Some(push)));
        if moved {
            self.boss.as_mut().expect("a boss").bodies[body].pose = pose;
        } else {
            // Held against the rock by its body: thrown back over it.
            self.hit_player((-along.0, -along.1), events);
        }
    }

    /// Moves a body that is aloft so many cells at once: false, and nothing done, if
    /// that is off the map.
    pub(super) fn shift_body(&mut self, body: usize, (dx, dy): (i64, i64)) -> bool {
        if (dx, dy) == (0, 0) {
            return true;
        }
        // On the ground, its walls would stay behind.
        if !self.parts_of(body).all(Structure::is_aloft) {
            return false;
        }
        let moved = |i: usize| {
            let mut s = self.structures[i].clone();
            let (x, y) = s.position();
            s.move_to((x.checked_add_signed(dx as isize)?, y.checked_add_signed(dy as isize)?));
            Some((i, s))
        };
        let Some(moved) = self.numbers_of(body).into_iter().map(moved).collect::<Option<Vec<_>>>() else {
            return false;
        };
        // Over what stands there: only the ground it comes down on is asked for.
        for (i, part) in moved {
            self.structures[i].turn_into(part);
        }
        self.carry(body, (dx, dy));
        true
    }

    /// The drawing of a body goes with it, that moved so many cells.
    fn carry(&mut self, body: usize, (dx, dy): (i64, i64)) {
        let corner = &mut self.boss.as_mut().expect("a boss").bodies[body].corner;
        *corner = (corner.0 + dx, corner.1 + dy);
    }

    /// Bodies go there at once, over everything but on the ground: also those that were gone, if
    /// they come back.
    pub(super) fn put_there(&mut self, places: &[(usize, (f32, f32), u32)], comes_back: bool) {
        let mut moved = Vec::new();
        for &(body, at, pose) in places {
            let there = |i: usize| {
                let s = &self.structures[i];
                !s.is_broken() || (comes_back && s.is_away())
            };
            moved.extend(self.drawn_parts_at(body, at, pose).into_iter().filter(|(i, _)| there(*i)));
            let now = &mut self.boss.as_mut().expect("a boss").bodies[body];
            let to = |v: f32, pivot: f32| (v - pivot).round() as i64;
            (now.corner, now.pose) = ((to(at.0, now.pivot.0), to(at.1, now.pivot.1)), pose);
        }
        let before: Vec<(usize, Rect)> = moved.iter().map(|(i, _)| (*i, self.structures[*i].bounds())).collect();
        for &(i, _) in &before {
            if !self.structures[i].is_broken() {
                self.clear_cells(i);
            }
        }
        for (i, s) in moved {
            self.structures[i].turn_into(s);
            self.structures[i].shows_up();
        }
        for (i, was) in before {
            self.fill_cells(i);
            self.fill_those_under(i, was);
        }
        // Walls that move pump the waves between them.
        places.iter().for_each(|&(body, ..)| self.calm_hollows_of(body));
    }

    /// A body is gone, at once, without breaking: it may come back.
    pub(crate) fn send_away(&mut self, body: usize) {
        for i in self.numbers_of(body) {
            self.give_cells_back(i);
            self.structures[i].goes_away();
        }
    }

    /// The nearest place to a point where a body could come down, its middle there, that
    /// far at least from the walls: `None` if there is none in reach.
    pub(super) fn ground_near(&self, body: usize, (x, y): (f32, f32), apart: f32) -> Option<(f32, f32)> {
        let parts: Vec<(usize, Structure)> =
            self.numbers_of(body).into_iter().map(|i| (i, self.structures[i].clone())).collect();
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let b = self.body_box(body)?;
        let (cx, cy) = middle(b);
        let there = ((x - cx).round() as i64, (y - cy).round() as i64);
        // Room to fly between it and the others.
        const BETWEEN: usize = 16;
        let others = (0..self.body_count()).filter(|&o| o != body && !self.is_body_aloft(o));
        let others: Vec<Rect> = others.filter_map(|o| self.body_box(o)).collect();
        let between = |dx: i64, dy: i64| {
            let to = |v: usize, by: i64| v.saturating_add_signed(by as isize);
            let (x0, y0, x1, y1) = (to(b.0, dx), to(b.1, dy), to(b.2, dx), to(b.3, dy));
            let wide = (x0.saturating_sub(BETWEEN), y0.saturating_sub(BETWEEN), x1 + BETWEEN, y1 + BETWEEN);
            others.iter().all(|&o| !rects_overlap(wide, o))
        };
        let free = |&(dx, dy): &(i64, i64)| {
            let on = |v: usize, d: i64, low: usize, high: usize| {
                (v as i64 + d) >= low as i64 - NICHES as i64 && (v as i64 + d) <= high as i64 + NICHES as i64
            };
            let inside = on(b.0, dx, room.0, room.2) && on(b.2, dx, room.0, room.2);
            let inside = inside && on(b.1, dy, room.1, room.3) && on(b.3, dy, room.1, room.3);
            // As far as the room lets it.
            let clear = |v: f32, low: usize, high: usize| {
                let apart = apart.min((high - low) as f32 / 2.0) - 1.0;
                apart <= 0.0 || (v >= low as f32 + apart && v <= high as f32 - apart)
            };
            let inside = inside && clear(cx + dx as f32, room.0, room.2) && clear(cy + dy as f32, room.1, room.3);
            inside && between(dx, dy) && {
                let moved = parts.iter().filter_map(|(i, s)| {
                    let (mut s, (x, y)) = (s.clone(), s.position());
                    s.move_to((x.checked_add_signed(dx as isize)?, y.checked_add_signed(dy as isize)?));
                    Some((*i, s))
                });
                self.is_clear(&moved.collect::<Vec<_>>())
            }
        };
        let around = (0..32).flat_map(|far| {
            (0..16).map(move |k| {
                let (sin, cos) = (k as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                let far = far as f32 * 4.0;
                (there.0 + (far * cos).round() as i64, there.1 + (far * sin).round() as i64)
            })
        });
        around.into_iter().find(free).map(|(dx, dy)| (cx + dx as f32, cy + dy as f32))
    }

    /// A body leaves the ground: neither the waves nor the player meet it.
    pub(super) fn leave_the_ground(&mut self, body: usize) {
        for i in self.numbers_of(body) {
            if !self.structures[i].is_aloft() {
                self.give_cells_back(i);
                self.structures[i].lift(true);
            }
        }
    }

    /// A body comes down where it is. Someone still under it is moved to the
    /// nearest free place: the blow was the strike's to give.
    pub(super) fn land(&mut self, body: usize) {
        // Where it is, or beside if something stands there.
        let (cx, cy) = self.body_middle(body);
        let ground = self.ground_near(body, (cx, cy), 0.0);
        debug_assert!(ground.is_some() || self.numbers_of(body).is_empty(), "no ground to come down on");
        if let Some((x, y)) = ground {
            self.shift_body(body, ((x - cx).round() as i64, (y - cy).round() as i64));
        }
        // Those broken on the way too.
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(|p| p.body == body);
        let all: Vec<usize> = parts.map(|p| p.number).collect();
        all.into_iter().for_each(|i| self.structures[i].lift(false));
        self.numbers_of(body).into_iter().for_each(|i| self.fill_cells(i));
        self.find_room_for_the_player();
    }

    /// Puts a body that is aloft there, over everything, turned so.
    pub(super) fn fly_there(&mut self, body: usize, at: (f32, f32), pose: u32) {
        let (parts, corner) = self.body_at(body, at, pose);
        for (i, part) in parts {
            self.structures[i].turn_into(part);
        }
        let body = &mut self.boss.as_mut().expect("a boss").bodies[body];
        (body.corner, body.pose) = (corner, pose);
    }

    /// It comes down right there, as `land`, but not beside: that place was made for it.
    pub(super) fn come_down_there(&mut self, body: usize) {
        let parts = self.boss.as_ref().expect("a boss").parts.iter().filter(|p| p.body == body);
        let all: Vec<usize> = parts.map(|p| p.number).collect();
        all.into_iter().for_each(|i| self.structures[i].lift(false));
        self.numbers_of(body).into_iter().for_each(|i| self.fill_cells(i));
        self.find_room_for_the_player();
    }

    /// Moves the player to the nearest free place, if something is where they are.
    pub(super) fn find_room_for_the_player(&mut self) {
        let (x, y) = (self.player.x, self.player.y);
        // Nobody under it, or not in its room any more.
        if self.fits(x, y) {
            return;
        }
        let around =
            (0..100).flat_map(|far| (0..24).map(move |k| (far as f32, k as f32 * std::f32::consts::TAU / 24.0)));
        let mut places = around.map(|(far, angle)| (x + far * angle.cos(), y + far * angle.sin()));
        if let Some(at) = places.find(|&(x, y)| self.fits(x, y) && self.is_in_the_lair(x, y)) {
            (self.player.x, self.player.y) = at;
        }
    }

    /// Whether these parts of the boss, as they would be, are on the map and
    /// on nothing else than themselves.
    pub(super) fn is_clear(&self, parts: &[(usize, Structure)]) -> bool {
        let moves = |j: usize| parts.iter().any(|p| p.0 == j);
        let others = || self.structures.iter().enumerate().filter(|&(j, o)| !o.is_broken() && !moves(j));
        parts.iter().all(|(_, s)| {
            let (_, _, right, bottom) = s.bounds();
            right <= self.width && bottom <= self.height && !others().any(|(_, o)| o.overlaps(s))
        })
    }

    /// Gives standing parts of the boss, by number, a new place or shape, all
    /// at once. The player in their way is pushed along by `push`, in cells.
    /// False, and nothing done, if something is in the way, or the player and
    /// they cannot be pushed.
    pub(super) fn place_parts(&mut self, parts: Vec<(usize, Structure)>, push: Option<(f32, f32)>) -> bool {
        // What flies where it was is left alone, in the way of nothing: a kite over the rock, as its
        // knots move. Its cells are those of the rock.
        let stays = |i: usize, s: &Structure| s.is_aloft() && s.is_placed_as(&self.structures[i]);
        let parts: Vec<_> = parts.into_iter().filter(|(i, s)| !stays(*i, s)).collect();
        if !self.is_clear(&parts) {
            return false;
        }
        // Aloft, it goes over them.
        let is_held = self.held.is_some();
        let touches = |player: Rect| !is_held && parts.iter().any(|(_, s)| !s.is_aloft() && s.covers_any(player));
        if touches(self.player_cells()) {
            let Some((dx, dy)) = push else { return false };
            let was = (self.player.x, self.player.y);
            let (x, y) = (was.0 + dx, was.1 + dy);
            // Nor out of the room: that would end the fight.
            if !self.fits(x, y) || (self.in_the_lair() && !self.is_in_the_lair(x, y)) {
                return false;
            }
            (self.player.x, self.player.y) = (x, y);
            if touches(self.player_cells()) {
                (self.player.x, self.player.y) = was;
                return false;
            }
        }
        let of_the_boss = &self.boss.as_ref().expect("a boss").parts;
        let has_moved = |b: usize| of_the_boss.iter().any(|p| p.body == b && parts.iter().any(|m| m.0 == p.number));
        let moved: Vec<usize> = (0..self.body_count()).filter(|&b| has_moved(b)).collect();
        // Their old cells first: one may take the place of another.
        parts.iter().for_each(|&(i, _)| self.clear_cells(i));
        for (i, s) in parts {
            self.structures[i].turn_into(s);
            self.fill_cells(i);
        }
        moved.into_iter().for_each(|b| self.calm_hollows_of(b));
        true
    }

    /// Takes a little of the waves in the hollows of the boss, each time it moves.
    /// Between walls that go back and forth, a wave caught there is pushed as a
    /// swing is: it would grow for ever, by itself. Never of a shot: only once a wave
    /// is higher than they make, or long after the last one.
    pub(super) fn calm_hollows(&mut self) {
        (0..self.body_count()).for_each(|b| self.calm_hollows_of(b));
    }

    /// Those of one of its bodies: the room lies between two of them.
    pub(super) fn calm_hollows_of(&mut self, body: usize) {
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return };
        // From the first to the last cell of it in each row, and in each column.
        let (mut rows, mut columns) = (vec![(usize::MAX, 0); y1 - y0], vec![(usize::MAX, 0); x1 - x0]);
        for part in self.parts_of(body).filter(|s| !s.is_aloft()) {
            for (y, a, b) in part.spans_in((x0, y0, x1, y1)) {
                let row = &mut rows[y - y0];
                *row = (row.0.min(a), row.1.max(b));
                for column in &mut columns[a - x0..b - x0] {
                    *column = (column.0.min(y), column.1.max(y + 1));
                }
            }
        }
        let mut hollows = Vec::new();
        for (y, &(from, to)) in (y0..y1).zip(&rows) {
            // The row's own hollow, then those that columns shut above and below.
            let shut = |x: usize| (from..to).contains(&x) || (columns[x - x0].0..columns[x - x0].1).contains(&y);
            let mut x = x0;
            while x < x1 {
                let start = x;
                while x < x1 && shut(x) == shut(start) {
                    x += 1;
                }
                if shut(start) {
                    hollows.push((y, (start, x)));
                }
            }
        }
        let grows = || hollows.iter().any(|&(y, xs)| self.medium.highest(y, xs) > SHOTS_MAKE);
        if self.medium.is_long_after_shots() || grows() {
            hollows.into_iter().for_each(|(y, xs)| self.medium.calm(y, xs, HOLLOWS_KEEP));
        }
    }

    /// Whether a standing part of this body of the boss is there.
    fn is_in_the_body(&self, body: usize, (x, y): (f32, f32)) -> bool {
        if x < 0.0 || y < 0.0 {
            return false;
        }
        let (x, y) = (x as usize, y as usize);
        self.parts_of(body).any(|s| s.covers_any((x, y, x + 1, y + 1)))
    }

    /// Where a projectile of this radius, going that way from a point of the
    /// boss, is clear of it for good: `None` if a wall is there.
    pub(super) fn way_out(&self, from: (f32, f32), angle: f32, radius: f32) -> Option<(f32, f32)> {
        self.way_out_of(0, from, angle, radius)
    }

    /// The same, from one of its bodies: clear of that one.
    pub(super) fn way_out_of(&self, body: usize, (x, y): (f32, f32), angle: f32, radius: f32) -> Option<(f32, f32)> {
        let place = |far: u32| (x + far as f32 * angle.cos(), y + far as f32 * angle.sin());
        // The whole of it, not its middle alone: a root may stick out beside.
        let touches = |far: &u32| around(place(*far), radius).into_iter().any(|p| self.is_in_the_body(body, p));
        let out = (0..BOSS_REACHES).rev().find(touches).map_or(0, |far| far + 1);
        (out..out + OUT_OF_IT).map(place).find(|&at| self.has_room_for(at, radius))
    }

    /// The same, clear of the box around that body too: what is between its parts is not outside.
    pub(super) fn way_out_of_its_box(
        &self,
        body: usize,
        (x, y): (f32, f32),
        angle: f32,
        radius: f32,
    ) -> Option<(f32, f32)> {
        let (x0, y0, x1, y1) = self.box_or_all(body);
        let place = |far: u32| (x + far as f32 * angle.cos(), y + far as f32 * angle.sin());
        let outside = |(px, py): (f32, f32)| {
            let beyond = |v: f32, low: usize, high: usize| v < low as f32 - radius || v > high as f32 + radius;
            beyond(px, x0, x1) || beyond(py, y0, y1)
        };
        let out = (0..BOSS_REACHES).find(|&far| outside(place(far)))?;
        (out..out + OUT_OF_IT).map(place).find(|&at| self.has_room_for(at, radius))
    }

    /// Its first body changes into its other drawing, or back, where it is and as it is turned:
    /// what its parts lost is lost. Whoever is in the way is moved aside.
    pub(crate) fn change_shape(&mut self) {
        let pose = self.boss.as_ref().expect("a boss").bodies[0].pose;
        self.change_shape_turned(pose);
    }

    /// The same, its back to the player, by quarters: what is bare there is within their reach.
    pub(crate) fn change_shape_back_to_the_player(&mut self) {
        let (x, y) = self.points(0).0;
        let toward = (self.player.y - y).atan2(self.player.x - x);
        // Its back is up on the drawing.
        let quarters = ((toward + FRAC_PI_2) / FRAC_PI_2).round().rem_euclid(4.0) as u32 % 4;
        self.change_shape_turned(quarters * POSES / 4);
    }

    /// The same, the right of its drawing to the middle of its room: it falls that way.
    pub(crate) fn fall_over(&mut self) {
        let (at, angle) = self.points(0);
        let (cx, cy) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let pose = self.boss.as_ref().expect("a boss").bodies[0].pose;
        let faces_the_wall = angle.sin() * (cx - at.0) - angle.cos() * (cy - at.1) < 0.0;
        self.change_shape_turned(if faces_the_wall { (pose + POSES / 2) % POSES } else { pose });
    }

    pub(super) fn change_shape_turned(&mut self, pose: u32) {
        let is_other = self.has_its_other_shape();
        self.draw_as(0, usize::from(!is_other), pose);
    }

    /// A body takes one of its drawings, where it is and as it is turned: 0 is the first, then
    /// the others in the order of the recipe. What its parts lost is lost; whoever is in the way is
    /// moved aside. Nothing done if it is drawn so.
    pub(crate) fn take_the_pose(&mut self, body: usize, drawing: usize) {
        let pose = self.boss.as_ref().expect("a boss").bodies[body].pose;
        self.draw_as(body, drawing, pose);
    }

    fn draw_as(&mut self, body: usize, drawing: usize, pose: u32) {
        let at = self.points(body).0;
        let is_aloft = self.is_body_aloft(body);
        let lair = self.lair.as_mut().expect("a boss has a lair");
        let of_it: Vec<usize> = (0..lair.drawings.len()).filter(|&d| lair.drawings[d].body == body).collect();
        let Some(&d) = of_it.get(drawing).filter(|&&d| d != lair.drawn_as[body]) else { return };
        lair.drawn_as[body] = d;
        let Drawn { parts, pivot: now, .. } = lair.drawings[d].clone();
        lair.boss.bodies[body].pivot = now;
        let of_the_body = lair.boss.parts.iter().enumerate().filter(|(_, p)| p.body == body).map(|(k, _)| k);
        for (k, s) in of_the_body.collect::<Vec<_>>().into_iter().zip(parts) {
            // One that never comes down is up there in every drawing.
            let is_up = lair.structures[k].is_aloft();
            lair.structures[k] = s;
            lair.structures[k].lift(is_up);
        }
        let parts = self.drawn_parts_at(body, at, pose);
        // Off the ground first, one part after the other: none is left where another was.
        self.leave_the_ground(body);
        for (i, s) in parts {
            self.structures[i].turn_into(s);
        }
        let of_it = &mut self.boss.as_mut().expect("a boss").bodies[body];
        (of_it.pivot, of_it.corner) = (now, ((at.0 - now.0).round() as i64, (at.1 - now.1).round() as i64));
        of_it.pose = pose;
        if !is_aloft {
            self.come_down_there(body);
        }
    }

    /// Whether it is drawn as its other drawing now.
    pub(crate) fn has_its_other_shape(&self) -> bool {
        self.lair.as_ref().is_some_and(|lair| lair.drawn_as[0] != 0)
    }

    /// The drawing it had at first, if it has the other one.
    pub(super) fn take_its_first_shape(&mut self) {
        let Some(bodies) = self.lair.as_ref().map(|l| l.drawn_as.len()) else { return };
        (0..bodies).for_each(|b| self.take_the_pose(b, 0));
    }

    /// Its bodies are where they were at first, as they were drawn: at once, the player
    /// is not there to see it.
    pub(super) fn put_home(&mut self) {
        self.moving = None;
        self.dismiss_the_porters();
        self.take_its_first_shape();
        self.mend_the_net();
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let boss = self.boss.as_ref().expect("a boss");
        let is_away = |b: usize| {
            let (now, first) = (&boss.bodies[b], &lair.boss.bodies[b]);
            (now.corner, now.pose) != (first.corner, first.pose)
        };
        let (homes, parts) = (lair.boss.bodies.clone(), boss.parts.iter().zip(&lair.structures));
        let moved = parts.filter(|(p, _)| is_away(p.body)).map(|(p, s)| (p.number, s.clone()));
        let moved: Vec<(usize, Structure)> = moved.collect();
        if moved.is_empty() {
            return;
        }
        // Their old cells first: one may have been where another goes. What only came
        // later is gone again.
        let was: Vec<(usize, Rect)> = moved.iter().map(|(i, _)| (*i, self.structures[*i].bounds())).collect();
        for (i, first) in &moved {
            if !self.structures[*i].is_broken() {
                self.clear_cells(*i);
            }
            if self.structures[*i].is_destroyed() {
                // What one broke stays broken, even if it only came later.
            } else if first.is_away() {
                self.structures[*i].goes_away();
            } else if first.is_broken() {
                self.structures[*i].fall();
            }
        }
        for (i, s) in moved {
            self.structures[i].turn_into(s);
            if !self.structures[i].is_broken() {
                self.fill_cells(i);
            }
        }
        // What they were over has its cells back.
        was.into_iter().for_each(|(i, was)| self.fill_those_under(i, was));
        self.boss.as_mut().expect("a boss").bodies = homes;
    }

    /// `move_body`, for a boss that is a single one.
    pub(super) fn move_boss(&mut self, way: (i64, i64), speed: f32, strikes: bool, events: &mut Events) -> Moved {
        self.move_body(0, way, speed, strikes, events)
    }

    /// Moves a whole body toward `(dx, dy)` (one cell) at `speed` cells per
    /// tick. The player in its way is pushed along, or hit and thrown when
    /// it `strikes`; anything else blocks it.
    pub(super) fn move_body(
        &mut self,
        body: usize,
        (dx, dy): (i64, i64),
        speed: f32,
        strikes: bool,
        events: &mut Events,
    ) -> Moved {
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return Moved::Blocked };
        let moving = &mut self.boss.as_mut().expect("a boss").bodies[body];
        // Never more than a step ahead: held by a wall, it gathers no speed.
        // That step stays due, for another way.
        moving.travel = (moving.travel + speed).min(1.0 + speed);
        if moving.travel < 1.0 {
            return Moved::Not;
        }
        let parts = self.numbers_of(body);
        // It never leaves its room, even by a way in as wide as itself.
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        let deep = NICHES as i64;
        let out = (dx < 0 && x0 as i64 + dx < room.0 as i64 - deep)
            || (dx > 0 && x1 as i64 + dx > room.2 as i64 + deep)
            || (dy < 0 && y0 as i64 + dy < room.1 as i64 - deep)
            || (dy > 0 && y1 as i64 + dy > room.3 as i64 + deep);
        if out {
            return Moved::Blocked;
        }
        let step = |v: usize, by: i64| v.checked_add_signed(by as isize);
        let moved = |i: usize| {
            let mut s = self.structures[i].clone();
            let (x, y) = s.position();
            s.move_to((step(x, dx)?, step(y, dy)?));
            Some((i, s))
        };
        let Some(moved) = parts.into_iter().map(moved).collect::<Option<Vec<_>>>() else { return Moved::Blocked };
        // A strike snaps a little around it; not through a wall.
        let player = self.player_cells();
        let by = BOSS_SNAP;
        let around = (player.0.saturating_sub(by), player.1.saturating_sub(by), player.2 + by, player.3 + by);
        let hit = strikes && moved.iter().any(|(_, s)| s.covers_any(around)) && self.is_clear(&moved);
        if hit {
            self.hit_player((dx as f32, dy as f32), events);
        }
        if !self.place_parts(moved, Some((dx as f32, dy as f32))) {
            return Moved::Blocked;
        }
        self.boss.as_mut().expect("a boss").bodies[body].travel -= 1.0;
        self.carry(body, (dx, dy));
        Moved::Step
    }
}

/// A part of a boss as it is drawn, its box starting there instead.
pub(super) fn moved_with(part: &Structure, from: (i64, i64), to: (i64, i64)) -> Structure {
    let mut part = part.clone();
    let (x, y) = part.position();
    part.move_to((on_map(x as i64 + to.0 - from.0), on_map(y as i64 + to.1 - from.1)));
    part
}

/// A place on the map, from the left or the top: never before it.
pub(super) fn on_map(v: i64) -> usize {
    v.max(0) as usize
}
