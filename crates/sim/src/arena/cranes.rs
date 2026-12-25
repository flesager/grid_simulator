// SPDX-License-Identifier: GPL-3.0-or-later
//! Cranes: the shadow of a stone follows the player, stops, and the stone falls there. It
//! shoves whoever is under it, crushes enemies, stands for a while, a wall for all, then
//! crumbles. On a pad, it sets the pad for good.

use super::{Arena, Events, UNIT_RADIUS};
use crate::footprint::Footprint;
use crate::structure::{Rect, Structure, middle};
use crate::tuning::{CRANE_FALLS, CRANE_FOLLOWS, CRANE_SHOVE, CRANE_SPEED, CRANE_STANDS, CRANE_STONE, CRANE_TIRES};

/// How far from its shadow a stone may land, where there is room for it, in cells.
const ASIDE: i64 = 18;

/// How near the ship its shadow stops.
const NEAR: f32 = 4.0;

/// A crane of the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Crane {
    /// Its room, without the walls: its stone falls nowhere else.
    pub room: Rect,
    /// Its stone, by number: not there until it falls.
    pub stone: usize,
    /// What a stone is wanted on, in map cells, and the lock each is for.
    pub pads: Vec<(Rect, usize)>,
}

impl Crane {
    /// Its stone, round, its middle there: still up.
    pub(crate) fn stone((x, y): (f32, f32)) -> Structure {
        let half = CRANE_STONE as f32 / 2.0;
        let cells = (0..CRANE_STONE).flat_map(|y| (0..CRANE_STONE).map(move |x| (x, y)));
        let round = cells.filter(|&(x, y)| (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half) <= half);
        let (shape, _) = Footprint::from_cells(round).expect("a stone has cells");
        let mut stone = Structure::scenery_shaped(((x - half) as usize, (y - half) as usize), shape);
        stone.fall();
        stone
    }
}

/// What a crane does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Load {
    /// Nobody to follow, or nothing left to do.
    Away,
    /// Its shadow is there, since this tick.
    Follows { at: (f32, f32), since: u64 },
    /// It stopped: the stone lands there at this tick.
    Falls { at: (f32, f32), lands: u64 },
    /// It stands until this one.
    Stands { until: u64 },
}

/// A crane in the arena.
#[derive(Clone, Debug)]
pub(super) struct Lifting {
    pub(super) crane: Crane,
    load: Load,
    /// Which of its pads are set.
    pub(super) set: Vec<bool>,
}

impl Lifting {
    pub(super) fn new(crane: Crane) -> Self {
        Self { load: Load::Away, set: vec![false; crane.pads.len()], crane }
    }
}

impl Arena {
    /// The cranes, what each does, and which of its pads are set.
    pub fn cranes(&self) -> impl Iterator<Item = (&Crane, Load, &[bool])> + '_ {
        self.cranes.iter().map(|c| (&c.crane, c.load, &c.set[..]))
    }

    pub(super) fn run_cranes(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.cranes.len() {
            let Lifting { crane, load, set } = &self.cranes[k];
            let (stone, load, room) = (crane.stone, *load, crane.room);
            let over = set.iter().all(|&s| s) || !self.is_in(room);
            self.cranes[k].load = match load {
                Load::Stands { until } if tick < until => load,
                Load::Stands { .. } => {
                    self.clear_cells(stone);
                    self.structures[stone].fall();
                    Load::Away
                }
                _ if over => Load::Away,
                Load::Away => Load::Follows { at: middle(room), since: tick },
                Load::Follows { at, since } => {
                    let ship = (self.player.x, self.player.y);
                    let at = toward(at, ship, CRANE_SPEED);
                    let is_there = (ship.0 - at.0).hypot(ship.1 - at.1) < NEAR && tick >= since + CRANE_FOLLOWS;
                    let place = (is_there || tick >= since + CRANE_TIRES).then(|| self.under_the_crane(k, at));
                    let falls = place.flatten().map(|at| Load::Falls { at, lands: tick + CRANE_FALLS });
                    falls.unwrap_or(Load::Follows { at, since })
                }
                Load::Falls { lands, .. } if tick < lands => load,
                Load::Falls { at, .. } => self.drop_the_stone(k, at, tick, events),
            };
        }
    }

    /// The nearest place to there where the stone of a crane has room, whoever is under it.
    fn under_the_crane(&self, k: usize, at: (f32, f32)) -> Option<(f32, f32)> {
        let offsets = (-ASIDE..=ASIDE).flat_map(|dy| (-ASIDE..=ASIDE).map(move |dx| (dx, dy)));
        let mut offsets: Vec<(i64, i64)> = offsets.filter(|(dx, dy)| dx * dx + dy * dy <= ASIDE * ASIDE).collect();
        offsets.sort_by_key(|&(dx, dy)| (dx * dx + dy * dy, dy, dx));
        let places = offsets.into_iter().map(|(dx, dy)| (at.0 + dx as f32, at.1 + dy as f32));
        places.into_iter().find(|&at| self.stone_fits(k, at))
    }

    /// Whether the stone of a crane could stand there, enemies and the ship aside.
    fn stone_fits(&self, k: usize, at: (f32, f32)) -> bool {
        let Crane { room, stone, .. } = self.cranes[k].crane;
        let Some(corner) = corner(at, room) else { return false };
        let stands_there = |s: &Structure| !s.is_broken() && !s.is_enemy();
        let stone = &self.structures[stone];
        !self.structures.iter().any(|s| stands_there(s) && stone.overlaps_at(corner, s))
    }

    /// The stone of a crane lands there.
    fn drop_the_stone(&mut self, k: usize, at: (f32, f32), tick: u64, events: &mut Events) -> Load {
        let Crane { room, stone, .. } = self.cranes[k].crane;
        // What moved there since (a train, a door): it goes up again.
        let Some(corner) = corner(at, room).filter(|_| self.stone_fits(k, at)) else { return Load::Away };
        let (dx, dy) = (self.player.x - at.0, self.player.y - at.1);
        if self.structures[stone].covers_any_at(corner, self.player_cells()) {
            // Right under it, toward the middle of the room.
            let inward = (middle(room).0 - at.0, middle(room).1 - at.1);
            let off = if dx.hypot(dy) > NEAR { (dx, dy) } else { inward };
            let Some(((x, y), (ux, uy))) = self.out_from_under(at, off) else { return Load::Away };
            (self.player.x, self.player.y) = (x, y);
            self.player.velocity = (CRANE_SHOVE * ux, CRANE_SHOVE * uy);
        }
        let crushed: Vec<usize> = (0..self.structures.len())
            .filter(|&i| self.structures[i].is_enemy() && !self.structures[i].is_broken())
            .filter(|&i| self.structures[stone].overlaps_at(corner, &self.structures[i]))
            .collect();
        for i in crushed {
            self.structures[i].fall();
            self.break_structure(i, events);
        }
        self.structures[stone].move_to(corner);
        self.structures[stone].shows_up();
        self.fill_cells(stone);
        events.landed.push(stone);
        for p in 0..self.cranes[k].set.len() {
            let (pad, lock) = self.cranes[k].crane.pads[p];
            let on = (pad.0 as f32..pad.2 as f32).contains(&at.0) && (pad.1 as f32..pad.3 as f32).contains(&at.1);
            if on && !self.cranes[k].set[p] {
                self.cranes[k].set[p] = true;
                self.open_doors(lock, events);
            }
        }
        Load::Stands { until: tick + CRANE_STANDS }
    }

    /// Where whoever is under a stone that lands there is put, and the way they are shoved:
    /// that way if they can, the nearest other one else.
    fn out_from_under(&self, at: (f32, f32), off: (f32, f32)) -> Option<((f32, f32), (f32, f32))> {
        let first = off.1.atan2(off.0);
        // Its box is square: farther out on its corners.
        let far = CRANE_STONE as f32 / 2.0 + UNIT_RADIUS + 1.0;
        let turns = (0..16).map(|n| if n % 2 == 0 { -n / 2 } else { (n + 1) / 2 });
        let ways = turns.map(|n| (first + n as f32 * std::f32::consts::TAU / 16.0).sin_cos());
        let places = ways.flat_map(|(sin, cos)| {
            [1.0, 1.4].map(|more| ((at.0 + more * far * cos, at.1 + more * far * sin), (cos, sin)))
        });
        places.into_iter().find(|&((x, y), _)| {
            let clear = (x - at.0).abs().max((y - at.1).abs()) >= far;
            clear && self.fits(x, y)
        })
    }

    /// Sets all the pads, as stones would.
    #[cfg(test)]
    pub(crate) fn set_the_pads(&mut self) {
        self.cranes.iter_mut().for_each(|c| c.set.fill(true));
    }

    /// The player is elsewhere: no stone, no shadow. What is set stays set.
    pub(super) fn still_the_cranes(&mut self) {
        for k in 0..self.cranes.len() {
            let stone = self.cranes[k].crane.stone;
            if !self.structures[stone].is_broken() {
                self.clear_cells(stone);
                self.structures[stone].fall();
            }
            self.cranes[k].load = Load::Away;
        }
    }
}

/// The top left cell of a stone whose middle is there, if all of it is in the room.
fn corner((x, y): (f32, f32), room: Rect) -> Option<(usize, usize)> {
    let half = CRANE_STONE as f32 / 2.0;
    let (left, top) = ((x - half).round(), (y - half).round());
    let inside = left >= room.0 as f32
        && top >= room.1 as f32
        && left as usize + CRANE_STONE <= room.2
        && top as usize + CRANE_STONE <= room.3;
    inside.then_some((left as usize, top as usize))
}

/// One step from a point toward another, that long at most.
fn toward(from: (f32, f32), to: (f32, f32), step: f32) -> (f32, f32) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let far = dx.hypot(dy);
    if far <= step { to } else { (from.0 + step * dx / far, from.1 + step * dy / far) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::tuning::{PLAYER_HULL, SHOT_LEVELS};
    use crate::waves::{self, EnemyKind};

    /// A bare room with one pad, whose door is far away.
    fn arena(at: (f32, f32), more: Vec<Structure>) -> Arena {
        let mut all = vec![Crane::stone((300.0, 150.0)), Structure::door((460, 20, 466, 44), 5)];
        all.extend(more);
        let mut map = Map::one_screen(at, all);
        map.cranes = vec![Crane { room: (6, 6, 440, 294), stone: 0, pads: vec![((288, 138, 312, 162), 5)] }];
        Arena::from_map(&map)
    }

    fn load(a: &Arena) -> Load {
        a.cranes().next().unwrap().1
    }

    /// The tick its stone lands at, with these moves.
    fn lands(a: &mut Arena, mut moves: impl FnMut(&Arena) -> (f32, f32)) -> Option<u64> {
        (0..2000).find(|_| {
            let move_dir = moves(a);
            !a.step(Input { move_dir, ..Input::default() }).landed.is_empty()
        })
    }

    #[test]
    fn it_falls_where_one_stood_and_who_left_in_time_is_not_touched() {
        let mut a = arena((200.0, 150.0), Vec::new());
        a.move_player_to((300.0, 150.0));
        let away = |a: &Arena| if matches!(load(a), Load::Falls { .. }) { (-1.0, 0.0) } else { (0.0, 0.0) };
        let after = lands(&mut a, away).expect("it falls");
        println!("falls after {:.1} s, one is {:.0} cells away", after as f32 / 180.0, 300.0 - a.player().x);
        assert!(a.player().x < 250.0 && a.player().velocity().0 > -1.0, "not shoved");
        assert!(a.is_wall(300, 150) && a.structures()[1].is_open(), "on the pad: its door opens");
        (0..CRANE_STANDS + 2).for_each(|_| drop(a.step(Input::default())));
        assert!(!a.is_wall(300, 150), "it crumbled");
        // Nothing left to do for it.
        (0..2000).for_each(|_| assert!(a.step(Input::default()).landed.is_empty()));
    }

    #[test]
    fn who_stays_under_it_is_shoved_out_and_not_wounded() {
        for at in [(100.0, 150.0), (10.0, 10.0), (430.0, 150.0)] {
            let mut a = arena(at, Vec::new());
            lands(&mut a, |_| (0.0, 0.0)).expect("it falls");
            let p = *a.player();
            assert!(a.fits(p.x, p.y) && p.hull() == PLAYER_HULL, "{at:?}: {p:?}");
            assert!(p.velocity().0.hypot(p.velocity().1) > 1.0 && !a.structures()[1].is_open(), "{at:?}");
            // Never on the walls around.
            let (x0, y0, x1, y1) = a.structures()[0].bounds();
            assert!(x0 >= 6 && y0 >= 6 && x1 <= 440 && y1 <= 294);
        }
    }

    #[test]
    fn it_crushes_an_enemy_and_leaves_walls_alone() {
        let weasel = waves::enemy(EnemyKind::Weasel, (184, 139), SHOT_LEVELS[0], 1, 0).with_speed(0.001);
        let mut a = arena((192.0, 134.0), vec![weasel, Structure::scenery((180, 110, 210, 128))]);
        let broken = (0..2000).find_map(|_| Some(a.step(Input::default()).broken).filter(|b| !b.is_empty()));
        assert_eq!(broken, Some(vec![2]));
        assert!(!a.structures()[3].is_broken() && !a.structures()[0].overlaps(&a.structures()[3]));
        a.put_player((100.0, 150.0));
        assert!(a.structures()[0].is_broken() && load(&a) == Load::Away, "gone for who comes back");
    }
}
