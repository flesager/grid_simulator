// SPDX-License-Identifier: GPL-3.0-or-later
//! Small weathervanes: one turns its arrow to the player, stops, creaks, and a gust goes
//! where it points. It wounds nobody; the trigger is on its tail, behind its fin: one
//! has to go round it while it is still. Hit there it rests, but not while a lamp of its room
//! waits to be blown out: nobody else may reach it. Those on a perch never rest: see `perches`.

use super::perches::Fright;
use super::winds::to_the_wall;
use super::{Arena, Wind, Zone};
use crate::footprint::Footprint;
use crate::structure::{Rect, Structure};
use crate::tuning::{VANE_BLOWS, VANE_CREAKS, VANE_GUST, VANE_LANE, VANE_STILL, VANE_TURN, VANE_TURNS_FOR, VANE_WAKES};
use std::f32::consts::{PI, TAU};

/// How far behind its mast its fin stands, half as thick and half as wide as it is; how
/// far the middle of its tail is, and its radius; in cells.
const FIN: (f32, f32, f32) = (11.0, 3.0, 24.0);
const TAIL: (f32, f32) = (26.0, 11.0);
/// How far from its mast its tail reaches, in cells.
pub(crate) const SWEEPS: f32 = TAIL.0 + TAIL.1;
/// So many ticks between two of its steps as it turns.
pub(super) const EVERY: u64 = 3;
/// How long its arrow is, from its mast.
pub const ARROW: f32 = 46.0;

/// A vane of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vane {
    /// Its mast, in map cells.
    pub at: (f32, f32),
    /// The way its arrow points at first, in radians.
    pub angle: f32,
    /// Its room, without the walls: it only sees who is there.
    pub room: Rect,
    /// Its fin and its tail, a trigger, by number.
    pub fin: usize,
    pub tail: usize,
    pub kind: Kind,
}

/// What turns to the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// An arrow that rests, turns, creaks and blows.
    Arrow,
    /// On a perch, both, their trigger on their back.
    Bird,
    Lion,
    /// Its door is on its back; it only limps once the triggers of that lock, its legs,
    /// are on.
    Hut {
        legs: usize,
    },
}

impl Vane {
    /// The fin and the tail of one that stands there and points that way.
    pub fn parts(at: (f32, f32), angle: f32, color: f32, lock: usize) -> [Structure; 2] {
        let [(fin, fin_at), (tail, tail_at)] = shapes(at, angle);
        [Structure::scenery_shaped(fin_at, fin), Structure::trigger_shaped(tail_at, tail, color, lock)]
    }
}

/// Where its fin and its tail are.
fn shapes((x, y): (f32, f32), angle: f32) -> [(Footprint, (usize, usize)); 2] {
    const FAR: i64 = 40;
    let (sin, cos) = angle.sin_cos();
    let cells = |inside: &dyn Fn(f32, f32) -> bool| {
        let near = |v: f32| (v as i64 - FAR).max(0) as usize..(v as i64 + FAR) as usize;
        let all = near(y).flat_map(|j| near(x).map(move |i| (i, j))).filter(|&(i, j)| {
            let (dx, dy) = (i as f32 + 0.5 - x, j as f32 + 0.5 - y);
            // How far behind the mast, and aside.
            inside(-(dx * cos + dy * sin), dx * -sin + dy * cos)
        });
        Footprint::from_cells(all.collect::<Vec<_>>()).expect("it has cells")
    };
    let (far, half, wide) = FIN;
    [
        cells(&|back, aside| (back - far).abs() <= half && aside.abs() <= wide),
        cells(&|back, aside| (back - TAIL.0).hypot(aside) <= TAIL.1),
    ]
}

/// How far a vane is from pointing there, in radians.
pub(super) fn turn_to(vane: Vane, (x, y): (f32, f32)) -> f32 {
    let to = (y - vane.at.1).atan2(x - vane.at.0);
    (to - vane.angle + PI).rem_euclid(TAU) - PI
}

/// What it does, until some tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gusts {
    Still,
    Turns,
    Creaks,
    Blows,
    /// For a lion: its back to who frightened it, or it fears nothing for a while.
    Flees,
    Braves,
}

/// A vane in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Turning {
    pub(super) vane: Vane,
    pub(super) does: Gusts,
    /// None until the player comes in.
    pub(super) until: Option<u64>,
    pub(super) fright: Fright,
}

impl Turning {
    pub(super) fn new(vane: Vane) -> Self {
        Self { vane, does: Gusts::Still, until: None, fright: Fright::default() }
    }
}

impl Arena {
    /// The vanes as they point now, and what each does.
    pub fn vanes(&self) -> impl Iterator<Item = (Vane, Gusts)> + '_ {
        self.vanes.iter().map(|t| (t.vane, t.does))
    }

    /// They all act for one tick, but those that rest: their trigger is on, or ice holds them.
    pub(super) fn run_vanes(&mut self, tick: u64) {
        self.winds.retain(|w| tick < w.until);
        for k in 0..self.vanes.len() {
            let Turning { mut vane, mut does, until, .. } = self.vanes[k];
            let feet = super::ice::foot_of(vane.at);
            // Its tail is hit: it rests, unless a lamp still waits for its wind.
            let is_awaited = vane.kind == Kind::Arrow && self.has_a_lamp_to_blow_out(vane.room);
            let is_done = self.structures[vane.tail].is_on() && !is_awaited;
            if is_done || !self.is_in(vane.room) || self.is_held_by_ice(feet, super::ice::ROUND_A_MAST) {
                // Its gust falls, once: there may be another vane in the room.
                if does == Gusts::Blows {
                    self.calm_the_winds_of(vane.room);
                }
                (self.vanes[k].does, self.vanes[k].until) = (Gusts::Still, None);
                continue;
            }
            if vane.kind != Kind::Arrow {
                self.vanes[k] = self.run_a_perch(self.vanes[k], tick);
                continue;
            }
            let (px, py) = self.nearer_of_two(vane.at);
            let mut until = until.unwrap_or(tick + VANE_WAKES);
            if does == Gusts::Turns {
                let off = turn_to(vane, (px, py));
                if off.abs() < VANE_TURN {
                    until = tick;
                } else if tick.is_multiple_of(EVERY) {
                    let step = (VANE_TURN * EVERY as f32).min(off.abs());
                    self.turn_a_vane(&mut vane, off.signum() * step);
                }
            }
            if tick >= until {
                let lasts;
                (does, lasts) = match does {
                    Gusts::Still => (Gusts::Turns, VANE_TURNS_FOR),
                    Gusts::Turns => (Gusts::Creaks, VANE_CREAKS),
                    Gusts::Creaks => (Gusts::Blows, VANE_BLOWS),
                    _ => (Gusts::Still, VANE_STILL),
                };
                until = tick + lasts;
                if does == Gusts::Blows {
                    self.blow_from(vane, until);
                }
            }
            self.vanes[k] = Turning { vane, does, until: Some(until), ..self.vanes[k] };
        }
    }

    /// Turns a vane by so much, unless someone or something is in its way.
    pub(super) fn turn_a_vane(&mut self, vane: &mut Vane, by: f32) {
        let angle = vane.angle + by;
        let Some(trigger) = self.structures[vane.tail].as_trigger() else { return };
        let turned = Vane::parts(vane.at, angle, trigger.color, trigger.lock);
        let own = [vane.fin, vane.tail];
        let player = self.player_cells();
        let free = |s: &Structure| {
            let mut others = self.structures.iter().enumerate().filter(|(i, o)| !own.contains(i) && !o.is_broken());
            !s.covers_any(player) && !others.any(|(_, o)| o.overlaps(s))
        };
        // One may have no trigger.
        let stands = own.map(|i| !self.structures[i].is_broken());
        if !turned.iter().zip(stands).all(|(s, stands)| !stands || free(s)) {
            return;
        }
        let standing = || own.into_iter().zip(stands).filter(|&(_, stands)| stands).map(|(i, _)| i);
        standing().for_each(|i| self.clear_cells(i));
        for (i, part) in own.into_iter().zip(turned) {
            self.structures[i].turn_into(part);
        }
        standing().for_each(|i| self.fill_cells(i));
        vane.angle = angle;
    }

    /// Its gust goes from its mast to the wall, where it points.
    fn blow_from(&mut self, Vane { at, angle, room, .. }: Vane, until: u64) {
        let (uy, ux) = angle.sin_cos();
        let far = to_the_wall(room, at, (ux, uy));
        let zone = Zone::Lane { from: at, to: (at.0 + far * ux, at.1 + far * uy), half: VANE_LANE };
        self.winds.push(Wind { zone, push: (VANE_GUST * ux, VANE_GUST * uy), from: self.tick, until, room });
    }

    /// The player is elsewhere: they start again from where they are.
    pub(super) fn still_the_vanes(&mut self) {
        for t in &mut self.vanes {
            *t = Turning::new(t.vane);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::tuning::SHOT_LEVELS;

    const ROOM: Rect = (20, 20, 236, 176);
    const AT: (f32, f32) = (128.0, 98.0);

    /// A vane in the middle of a room, that points left, to the ship.
    fn arena() -> Arena {
        // Rock, that sends next to nothing back.
        let rock = |(x0, y0, x1, y1)| Structure::bedrock_shaped((x0, y0), Footprint::rect(x1 - x0, y1 - y0));
        let walls = [(0, 0, 256, 20), (0, 176, 256, 196), (0, 20, 20, 176), (236, 20, 256, 176)].map(rock);
        let parts = Vane::parts(AT, PI, SHOT_LEVELS[1], 0);
        let mut map = Map::one_screen((40.0, 98.0), walls.into_iter().chain(parts).collect());
        map.vanes = vec![Vane { at: AT, angle: PI, room: ROOM, fin: 4, tail: 5, kind: Kind::Arrow }];
        Arena::from_map(&map)
    }

    fn toward(a: &Arena, (x, y): (f32, f32)) -> (f32, f32) {
        (x - a.player().x, y - a.player().y)
    }

    #[test]
    fn it_turns_to_the_player_creaks_and_blows_them_away() {
        let mut a = arena();
        a.move_player_to((128.0, 40.0));
        let mut seen = Vec::new();
        for _ in 0..1000 {
            a.step(Input::default());
            let (vane, does) = a.vanes().next().unwrap();
            if seen.last() != Some(&does) {
                seen.push(does);
            }
            if does == Gusts::Creaks {
                assert!((vane.angle.sin() + 1.0).abs() < 0.01, "it points up: {}", vane.angle);
            }
        }
        assert_eq!(seen[..5], [Gusts::Still, Gusts::Turns, Gusts::Creaks, Gusts::Blows, Gusts::Still]);
        assert!(a.player().y < 30.0, "blown to the wall: {}", a.player().y);
        assert_eq!(a.player().hull(), crate::tuning::PLAYER_HULL);
    }

    /// It turns as the others do, and nothing is there where its tail would be.
    #[test]
    fn an_arrow_without_a_trigger_turns_too() {
        let mut a = arena();
        a.clear_cells(5);
        a.structures[5].fall();
        a.move_player_to((128.0, 40.0));
        (0..VANE_WAKES + 400).for_each(|_| drop(a.step(Input::default())));
        assert!((a.vanes().next().unwrap().0.angle.sin() + 1.0).abs() < 0.01, "it points up");
        assert!(!a.is_wall(128, 124) && a.is_wall(128, 109), "a fin, no tail");
    }

    /// The bird faces whoever flies round it, and nothing reaches its back but by a mirror.
    #[test]
    fn nobody_gets_behind_a_bird_but_by_a_mirror() {
        for mirror in [false, true] {
            let mut a = arena();
            a.vanes[0].vane.kind = Kind::Bird;
            if mirror {
                a.add_structure(Structure::mirror_shaped((40, 24), Footprint::rect(176, 6)));
            }
            a.move_player_to((60.0, 98.0));
            // Its back is at (154, 98): seen in the mirror, over there.
            let aim = if mirror { (94.0, -136.0) } else { (1.0, 0.0) };
            let input = Input { fire: [true; 2], aim, ..Input::default() };
            let on = (0..180 * 12).any(|_| !a.step(input).triggered.is_empty());
            assert_eq!(on, mirror, "with a mirror: {mirror}");
        }
        let mut a = arena();
        a.vanes[0].vane.kind = Kind::Bird;
        for t in 0..180 * 6 {
            let (dx, dy) = toward(&a, AT);
            let near = (dx.hypot(dy) - 66.0) / 20.0;
            let move_dir = (dy + near * dx, -dx + near * dy);
            a.step(Input { move_dir, ..Input::default() });
            let off = turn_to(a.vanes().next().unwrap().0, (a.player().x, a.player().y));
            assert!(t < 120 || off.abs() < 0.4, "{off} at {t}");
        }
    }

    #[test]
    fn it_sleeps_while_nobody_is_there() {
        let mut a = arena();
        a.vanes[0].vane.room = (20, 20, 30, 30);
        (0..1000).for_each(|_| drop(a.step(Input::default())));
        assert_eq!(a.vanes().next().unwrap().0.angle, PI);
    }

    #[test]
    fn from_before_its_arrow_nothing_reaches_its_tail() {
        let mut a = arena();
        let fire = Input { fire: [true; 2], aim: (1.0, 0.0), ..Input::default() };
        assert!((0..180 * 12).all(|_| a.step(fire).triggered.is_empty()));
    }

    /// Whoever flies round it while it is still gets to its tail.
    #[test]
    fn one_goes_round_it() {
        let mut a = arena();
        let mut on = None;
        for t in 0..180 * 30 {
            let (vane, _) = a.vanes().next().unwrap();
            let (dx, dy) = toward(&a, vane.at);
            let far = dx.hypot(dy);
            // Where the ship is, from where the tail is.
            let off = ((-dy).atan2(-dx) - vane.angle).rem_euclid(TAU) - PI;
            let round = if off.abs() < 0.3 { 0.0 } else { -off.signum() };
            let near = ((far - 66.0) / 20.0).clamp(-1.0, 1.0);
            let move_dir = ((round * dy + near * dx) / far, (-round * dx + near * dy) / far);
            let tail = (vane.at.0 - TAIL.0 * vane.angle.cos(), vane.at.1 - TAIL.0 * vane.angle.sin());
            let input = Input { move_dir, fire: [true; 2], aim: toward(&a, tail), ..Input::default() };
            if !a.step(input).triggered.is_empty() {
                on = Some(t);
                break;
            }
        }
        println!("its trigger is on after {:?} s", on.map(|t| t as f32 / 180.0));
        assert!(on.is_some());
        // Then it is still for good.
        let angle = a.vanes().next().unwrap().0.angle;
        a.move_player_to((40.0, 98.0));
        (0..1500).for_each(|_| drop(a.step(Input::default())));
        assert!(a.vanes().next().unwrap().0.angle == angle && a.winds().is_empty());
    }
}
