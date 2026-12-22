// SPDX-License-Identifier: GPL-3.0-or-later
//! The boss in play: its parts move as one, it follows the player, strikes
//! and loses its armor (see `boss`).

use super::{Arena, Events};
use crate::boss::{Boss, BossKind, Mood, Role};
use crate::footprint::Side;
use crate::structure::{Rect, Structure, outward};
use crate::tuning::{
    BOSS_HOME_SPEED, BOSS_HURRY, BOSS_MENDING, BOSS_REST, BOSS_RETREAT_SPEED, BOSS_SNAP, BOSS_SPEED, BOSS_STRIKE_MORE,
    BOSS_STRIKE_RANGE, BOSS_STRIKE_SPEED, BOSS_TURNING, BOSS_TURNS_AFTER, BOSS_TURNS_FROM, BOSS_WARNING,
    SAFE_AFTER_HIT, THROWN_SPEED,
};

/// A boss as it was put on the map, to put it back.
pub(super) struct Lair {
    boss: Boss,
    structures: Vec<Structure>,
    /// The room it keeps to, and fights in.
    room: Rect,
}

impl Arena {
    /// The boss of the map, if there is one.
    pub fn boss(&self) -> Option<&Boss> {
        self.boss.as_ref()
    }

    /// Puts a boss on the map, asleep, its box starting at `at` in `room`:
    /// false, and nothing done, if there is no space for it.
    pub(crate) fn add_boss(&mut self, kind: BossKind, at: (usize, usize), facing: Side, room: Rect) -> bool {
        let parts = kind.parts(at, facing);
        let (w, h) = kind.size(facing);
        let on_map = at.0 + w <= self.width && at.1 + h <= self.height;
        if !on_map || !parts.iter().all(|(_, s)| self.has_room(s)) {
            return false;
        }
        let first = self.structures.len();
        let (roles, structures): (Vec<Role>, Vec<Structure>) = parts.into_iter().unzip();
        let parts = roles.into_iter().enumerate().map(|(k, role)| (role, first + k)).collect();
        let boss = Boss { kind, facing, parts, mood: Mood::Asleep, travel: 0.0, flanked: 0 };
        structures.iter().for_each(|s| self.add_structure(s.clone()));
        self.lair = Some(Lair { boss: boss.clone(), structures, room });
        self.boss = Some(boss);
        true
    }

    /// Whether the player is in the boss's room.
    pub(crate) fn in_the_lair(&self) -> bool {
        let Some(Lair { room: (left, top, right, bottom), .. }) = self.lair else { return false };
        (left as f32..right as f32).contains(&self.player.x) && (top as f32..bottom as f32).contains(&self.player.y)
    }

    /// Puts the boss back as it was before the fight, unless it is beaten.
    /// The walls are the caller's to put back (see `put_player`).
    pub(super) fn restore_boss(&mut self) {
        let Some(lair) = self.lair.as_ref().filter(|_| self.boss.as_ref().is_some_and(|b| !b.is_beaten())) else {
            return;
        };
        for (&(_, i), s) in lair.boss.parts.iter().zip(&lair.structures) {
            self.structures[i] = s.clone();
        }
        self.boss = Some(lair.boss.clone());
    }

    /// Parts of the boss just broke, or none: its plate falls once its limbs
    /// are gone, and all of it once its core is.
    pub(super) fn wear_boss(&mut self, events: &mut Events) {
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_awake()) else { return };
        let gone = |role| boss.parts(role).all(|i| self.structures[i].is_broken());
        let falling: Vec<usize> = if gone(Role::Core) {
            boss.parts.iter().map(|p| p.1).collect()
        } else if gone(Role::Limb) {
            boss.parts(Role::Plate).collect()
        } else {
            return;
        };
        let beaten = gone(Role::Core);
        for i in falling {
            if !self.structures[i].is_broken() {
                self.structures[i].fall();
                self.break_structure(i, events);
            }
        }
        if beaten {
            self.boss.as_mut().expect("a boss").mood = Mood::Beaten;
            events.boss_beaten = true;
        }
    }

    /// The boss acts for one tick.
    pub(super) fn run_boss(&mut self, tick: u64, events: &mut Events) {
        let inside = self.in_the_lair();
        if let Some(b) = self.boss.as_mut().filter(|b| b.mood == Mood::Asleep && inside) {
            b.mood = Mood::Following { next: tick + BOSS_REST };
            events.boss_woke = true;
        }
        let Some(boss) = self.boss.as_ref().filter(|b| b.is_awake()) else { return };
        if !inside {
            for &(_, i) in &boss.parts {
                self.structures[i].mend(BOSS_MENDING);
            }
            // Nobody to fight: home, once its strike is over.
            if !matches!(boss.mood, Mood::Striking { .. }) {
                self.boss.as_mut().expect("a boss").mood = Mood::Following { next: tick + BOSS_REST };
                self.go_home(events);
                return;
            }
        }
        let (out_x, out_y) = outward(boss.facing);
        let forward = (out_x as i64, out_y as i64);
        let limbs = boss.parts(Role::Limb).filter(|&i| !self.structures[i].is_broken()).count();
        let (side, away) = self.player_side();
        let in_front = side == boss.facing;
        let mood = match boss.mood {
            // Beside or behind it: it makes room, never shutting the player
            // in against a wall, then turns to face them.
            Mood::Following { next } if !in_front => {
                self.face_player(side, away, events);
                Mood::Following { next: next.max(tick + BOSS_WARNING / 2) }
            }
            Mood::Following { next } => {
                self.boss.as_mut().expect("a boss").flanked = 0;
                // Sideways only, to bring the part it strikes with in front
                // of the player; faster once hurt.
                let part = self.striking_part();
                let (off, ahead) = self.player_from(part);
                let hurry = if limbs < 2 { BOSS_HURRY } else { 1.0 };
                let mut held = false;
                if off.abs() > 2.0 {
                    let step = off.signum() as i64;
                    let side = if forward.0 == 0 { (step, 0) } else { (0, step) };
                    held = self.move_boss(side, BOSS_SPEED * hurry, false, events) == Moved::Blocked;
                }
                let ready = self.lined_up(part) && (0.0..BOSS_STRIKE_RANGE).contains(&ahead);
                if held && !ready {
                    let side = self.player_flank();
                    Mood::Turning { side, until: tick + BOSS_TURNING }
                } else if tick >= next && ready {
                    Mood::Warning { at: tick + BOSS_WARNING, part }
                } else {
                    Mood::Following { next }
                }
            }
            Mood::Turning { until, .. } if tick >= until => Mood::Following { next: tick },
            Mood::Turning { side, until } => {
                let away = self.sides().into_iter().find(|s| s.0 == side).expect("four sides").1;
                if away >= BOSS_TURNS_FROM && self.turn_boss(side) {
                    Mood::Following { next: tick + BOSS_WARNING / 2 }
                } else {
                    self.make_room(side, true, events);
                    Mood::Turning { side, until }
                }
            }
            Mood::Warning { at, part } if tick >= at => {
                // As far as the player is now, and a little more.
                let far = self.player_from(part).1.max(0.0) as u32 + BOSS_STRIKE_MORE;
                let left = far.min(BOSS_STRIKE_RANGE as u32);
                Mood::Striking { left, gone: 0 }
            }
            Mood::Striking { left, gone } => match self.move_boss(forward, BOSS_STRIKE_SPEED, true, events) {
                Moved::Not => Mood::Striking { left, gone },
                Moved::Step if left > 1 => Mood::Striking { left: left - 1, gone: gone + 1 },
                Moved::Step => Mood::Retreating { left: gone + 1 },
                // Stopped by the rock short of the player: from another side.
                Moved::Blocked if inside && self.player_from(self.striking_part()).1 > 0.0 => {
                    Mood::Turning { side: self.player_flank(), until: tick + BOSS_TURNING }
                }
                Moved::Blocked => Mood::Retreating { left: gone },
            },
            Mood::Retreating { left } if left == 0 || !in_front => Mood::Following { next: tick + BOSS_REST },
            Mood::Retreating { left } => {
                match self.move_boss((-forward.0, -forward.1), BOSS_RETREAT_SPEED, false, events) {
                    Moved::Step => Mood::Retreating { left: left - 1 },
                    Moved::Not => Mood::Retreating { left },
                    Moved::Blocked => Mood::Following { next: tick + BOSS_REST },
                }
            }
            mood => mood,
        };
        self.boss.as_mut().expect("a boss").mood = mood;
    }

    /// The box around the boss's standing parts.
    fn boss_box(&self) -> Rect {
        let boss = self.boss.as_ref().expect("a boss");
        let standing = boss.parts.iter().map(|p| &self.structures[p.1]).filter(|s| !s.is_broken());
        let all =
            standing.map(Structure::bounds).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
        all.expect("a boss that fights has parts")
    }

    /// How far the player is beyond each side of the boss's box (below 0:
    /// not beyond it).
    fn sides(&self) -> [(Side, f32); 4] {
        let (x0, y0, x1, y1) = self.boss_box();
        let (x, y) = (self.player.x, self.player.y);
        [
            (Side::Left, x0 as f32 - x),
            (Side::Right, x - x1 as f32),
            (Side::Top, y0 as f32 - y),
            (Side::Bottom, y - y1 as f32),
        ]
    }

    /// Which side of the boss the player is on, and how far from its box
    /// (below 0: between its legs).
    fn player_side(&self) -> (Side, f32) {
        // In front of it when in doubt: at a corner.
        let facing = self.boss.as_ref().expect("a boss").facing;
        let front = self.sides().into_iter().find(|a| a.0 == facing).expect("four sides");
        let most = self.sides().into_iter().max_by(|a, b| a.1.total_cmp(&b.1)).expect("four sides");
        if front.1 >= BOSS_TURNS_FROM { front } else { most }
    }

    /// The flank of the boss the player is the nearest to.
    fn player_flank(&self) -> Side {
        let (cx, cy) = middle(self.boss_box());
        if matches!(self.boss.as_ref().expect("a boss").facing, Side::Top | Side::Bottom) {
            if self.player.x < cx { Side::Left } else { Side::Right }
        } else if self.player.y < cy {
            Side::Top
        } else {
            Side::Bottom
        }
    }

    /// The player is on this other side of the boss, `away` cells from it: it
    /// moves off to leave room, then, a moment later, turns to that side.
    fn face_player(&mut self, side: Side, away: f32, events: &mut Events) {
        let boss = self.boss.as_mut().expect("a boss");
        boss.flanked += 1;
        let due = boss.flanked >= BOSS_TURNS_AFTER;
        let near = away < BOSS_TURNS_FROM;
        if near || (due && !self.turn_boss(side)) {
            self.make_room(side, near, events);
        }
    }

    /// Moves the boss off the player, who is on this side of it: straight
    /// away from them when `near`, else toward the middle of its room, where
    /// it can turn. Never onto them.
    fn make_room(&mut self, side: Side, near: bool, events: &mut Events) {
        let facing = self.boss.as_ref().expect("a boss").facing;
        let (cx, cy) = middle(self.boss_box());
        let (rx, ry) = middle(self.lair.as_ref().expect("a boss has a lair").room);
        let sign = |v: f32| if v.abs() < 1.0 { 0 } else { v.signum() as i64 };
        let step = |side| {
            let (x, y) = outward(side);
            (x as i64, y as i64)
        };
        let (px, py) = step(side);
        let off = (-px, -py);
        let ways = [(sign(rx - cx), 0), (0, sign(ry - cy))];
        let ways = if near { [off, ways[0], ways[1], step(facing)] } else { [ways[0], ways[1], off, step(facing)] };
        for way in ways.into_iter().filter(|&w| w != (0, 0) && w != (px, py)) {
            if self.move_boss(way, BOSS_SPEED * BOSS_HURRY, false, events) != Moved::Blocked {
                return;
            }
            // It did not go: that step is still to take.
            self.boss.as_mut().expect("a boss").travel += 1.0;
        }
    }

    /// Turns the boss to face `side`, around its middle (as far as its room
    /// lets it): false, and nothing done, if something is in the way.
    fn turn_boss(&mut self, side: Side) -> bool {
        let boss = self.boss.as_ref().expect("a boss");
        let (kind, parts) = (boss.kind, boss.parts.clone());
        // The box of the whole drawing, broken parts included.
        let (w, h) = kind.size(boss.facing);
        let all = parts.iter().map(|p| self.structures[p.1].bounds());
        let (left, top, ..) =
            all.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).expect("parts");
        let (nw, nh) = kind.size(side);
        let room = self.lair.as_ref().expect("a boss has a lair").room;
        if room.2 - room.0 < nw || room.3 - room.1 < nh {
            return false;
        }
        let x = (left + w / 2).saturating_sub(nw / 2).clamp(room.0, room.2 - nw);
        let y = (top + h / 2).saturating_sub(nh / 2).clamp(room.1, room.3 - nh);
        let turned: Vec<Structure> = kind.parts((x, y), side).into_iter().map(|p| p.1).collect();
        let numbers: Vec<usize> = parts.iter().map(|p| p.1).collect();
        let player = self.player_cells();
        let clear = numbers.iter().zip(&turned).filter(|&(&i, _)| !self.structures[i].is_broken()).all(|(_, s)| {
            let others = self.structures.iter().enumerate().filter(|(j, o)| !numbers.contains(j) && !o.is_broken());
            !s.covers_any(player) && !others.into_iter().any(|(_, o)| o.overlaps(s))
        });
        if !clear {
            return false;
        }
        let standing: Vec<usize> = numbers.iter().copied().filter(|&i| !self.structures[i].is_broken()).collect();
        for &i in &standing {
            self.clear_cells(i);
        }
        for (&i, s) in numbers.iter().zip(turned) {
            self.structures[i].turn_into(s);
        }
        for &i in &standing {
            self.fill_cells(i);
        }
        let boss = self.boss.as_mut().expect("a boss");
        (boss.facing, boss.flanked) = (side, 0);
        true
    }

    /// The part the boss strikes the player with: the nearest limb to the
    /// side, or its core once it has none.
    fn striking_part(&self) -> usize {
        let boss = self.boss.as_ref().expect("a boss");
        let off = |&i: &usize| self.player_from(i).0.abs();
        let limbs = boss.parts(Role::Limb).filter(|&i| !self.structures[i].is_broken());
        limbs.min_by(|a, b| off(a).total_cmp(&off(b))).or(boss.parts(Role::Core).next()).expect("a boss has a core")
    }

    /// Whether the player is within the width of a part of the boss.
    fn lined_up(&self, part: usize) -> bool {
        let (w, h) = self.structures[part].shape().size();
        let facing = self.boss.as_ref().expect("a boss").facing;
        let wide = if matches!(facing, Side::Top | Side::Bottom) { w } else { h };
        self.player_from(part).0.abs() < wide as f32 / 2.0
    }

    /// Goes back where it was at first, facing the way in.
    fn go_home(&mut self, events: &mut Events) {
        let lair = self.lair.as_ref().expect("a boss has a lair");
        let (home, facing) = (lair.structures[0].position(), lair.boss.facing);
        if self.boss.as_ref().expect("a boss").facing != facing && self.turn_boss(facing) {
            return;
        }
        let first = self.boss.as_ref().expect("a boss").parts[0].1;
        let turned = self.boss.as_ref().expect("a boss").facing == facing;
        // Turned another way still, for want of room: toward the middle.
        let (to, from) = if turned {
            let here = self.structures[first].position();
            ((home.0 as f32, home.1 as f32), (here.0 as f32, here.1 as f32))
        } else {
            (middle(self.lair.as_ref().expect("a lair").room), middle(self.boss_box()))
        };
        let sign = |v: f32| if v.abs() < 1.0 { 0 } else { v.signum() as i64 };
        for way in [(sign(to.0 - from.0), 0), (0, sign(to.1 - from.1))] {
            if way == (0, 0) {
                continue;
            }
            if self.move_boss(way, BOSS_HOME_SPEED, false, events) != Moved::Blocked {
                return;
            }
            self.boss.as_mut().expect("a boss").travel += 1.0;
        }
    }

    /// Where the player is from a part of the boss: how far to the side of
    /// its middle, and how far ahead of its front.
    fn player_from(&self, part: usize) -> (f32, f32) {
        let facing = self.boss.as_ref().expect("a boss").facing;
        let (x0, y0, x1, y1) = self.structures[part].bounds();
        let (px, py) = (self.player.x, self.player.y);
        let (cx, cy) = self.structures[part].center();
        match facing {
            Side::Top => (px - cx, y0 as f32 - py),
            Side::Bottom => (px - cx, py - y1 as f32),
            Side::Left => (py - cy, x0 as f32 - px),
            Side::Right => (py - cy, px - x1 as f32),
        }
    }

    /// Moves the whole boss toward `(dx, dy)` (one cell) at `speed` cells per
    /// tick. The player in its way is pushed along, or hit and thrown when
    /// it `strikes`; anything else blocks it.
    fn move_boss(&mut self, (dx, dy): (i64, i64), speed: f32, strikes: bool, events: &mut Events) -> Moved {
        let boss = self.boss.as_mut().expect("a boss");
        boss.travel += speed;
        if boss.travel < 1.0 {
            return Moved::Not;
        }
        boss.travel -= 1.0;
        let parts: Vec<usize> = boss.parts.iter().map(|p| p.1).filter(|&i| !self.structures[i].is_broken()).collect();
        let mut places = Vec::new();
        for &i in &parts {
            let s = &self.structures[i];
            let (x0, y0, x1, y1) = s.bounds();
            let (x, y) = (x0 as i64 + dx, y0 as i64 + dy);
            if x < 0 || y < 0 || x as usize + x1 - x0 > self.width || y as usize + y1 - y0 > self.height {
                return Moved::Blocked;
            }
            let at = (x as usize, y as usize);
            let others = self.structures.iter().enumerate().filter(|(j, o)| !parts.contains(j) && !o.is_broken());
            if others.into_iter().any(|(_, o)| s.overlaps_at(at, o)) {
                return Moved::Blocked;
            }
            places.push(at);
        }
        let player = self.player_cells();
        let touches =
            |rect: Rect| parts.iter().zip(&places).any(|(&i, &at)| self.structures[i].covers_any_at(at, rect));
        // A strike snaps a little around it.
        let grown = |r: Rect, by: usize| (r.0.saturating_sub(by), r.1.saturating_sub(by), r.2 + by, r.3 + by);
        let (hit, pushed) = (strikes && touches(grown(player, BOSS_SNAP)), touches(player));
        if hit {
            self.hit_player((dx as f32, dy as f32), events);
        }
        if pushed {
            let (x, y) = (self.player.x + dx as f32, self.player.y + dy as f32);
            if !self.fits(x, y) {
                return Moved::Blocked;
            }
            (self.player.x, self.player.y) = (x, y);
        }
        for &i in &parts {
            self.clear_cells(i);
        }
        for (&i, &at) in parts.iter().zip(&places) {
            self.structures[i].move_to(at);
            self.fill_cells(i);
        }
        // What is broken goes along: its place counts when the boss turns.
        let boss = self.boss.as_ref().expect("a boss");
        for i in boss.parts.iter().map(|p| p.1).filter(|i| !parts.contains(i)) {
            let (x, y) = self.structures[i].position();
            self.structures[i].move_to((x.saturating_add_signed(dx as isize), y.saturating_add_signed(dy as isize)));
        }
        Moved::Step
    }

    /// The player takes a hit and is thrown that way, unless it was hit just
    /// before.
    fn hit_player(&mut self, (dx, dy): (f32, f32), events: &mut Events) {
        if self.tick < self.safe_until {
            return;
        }
        self.safe_until = self.tick + SAFE_AFTER_HIT;
        self.player.velocity = (dx * THROWN_SPEED, dy * THROWN_SPEED);
        self.player.hull = self.player.hull.saturating_sub(1);
        events.hit = true;
        events.game_over = self.player.hull == 0;
    }
}

/// The middle of a rectangle.
fn middle((x0, y0, x1, y1): Rect) -> (f32, f32) {
    ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
}

/// What came of a move of the boss.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Moved {
    /// Less than a cell for now.
    Not,
    Step,
    Blocked,
}
