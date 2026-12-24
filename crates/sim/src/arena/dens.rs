// SPDX-License-Identifier: GPL-3.0-or-later
//! The enemies that live in a room: they come out of their burrows as the player comes
//! in, a pack after the other, never leave the room, and keep its door shut to the last
//! one. Those that are killed stay dead; the others go back if the player falls.

use super::{Arena, Events};
use crate::footprint::Side;
use crate::structure::{Rect, outward};
use crate::tuning::{DEN_APART, DEN_CROWD, DEN_PACK, DEN_PACK_EVERY, DEN_SPARES, DEN_WAKES, DEN_WARNS};
use crate::waves::{self, EnemyKind};

/// A hole in the wall of a room, where they come out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burrow {
    /// The middle of its mouth, in map cells, and the way out of it.
    pub at: (f32, f32),
    pub out: Side,
    /// Whether every second pack comes from there, and not the others.
    pub behind: bool,
}

/// Who lives in a room, and what they keep shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Den {
    /// The room, without its walls: they stay in it.
    pub room: Rect,
    pub burrows: Vec<Burrow>,
    /// The packs, in the order they come: the color of each.
    pub packs: Vec<f32>,
    /// The lock they keep shut.
    pub lock: usize,
}

/// One that came out: its number in the arena, its pack, and whether it threw itself on
/// the ship.
#[derive(Clone, Copy, Debug)]
struct Out {
    i: usize,
    pack: usize,
    rammed: bool,
}

/// A den in the arena.
#[derive(Clone, Debug)]
pub(super) struct Lived {
    pub(super) den: Den,
    /// For each pack, how many are still in the burrows.
    inside: Vec<usize>,
    /// Those that came out.
    out: Vec<Out>,
    /// The tick the next ones come out at: none while nobody is there.
    next_at: Option<u64>,
}

impl Lived {
    pub(super) fn new(den: Den) -> Self {
        Self { inside: vec![DEN_PACK; den.packs.len()], den, out: Vec::new(), next_at: None }
    }

    /// The pack that comes out next, if there is one.
    fn next_pack(&self) -> Option<usize> {
        self.inside.iter().position(|&n| n > 0)
    }
}

impl Arena {
    /// The burrows of the map, and the color of those about to come out of each, if any.
    pub fn burrows(&self) -> impl Iterator<Item = (Burrow, Option<f32>)> + '_ {
        self.dens.iter().flat_map(move |d| {
            let soon = d.next_at.is_some_and(|at| at < self.tick + DEN_WARNS);
            let pack = d.next_pack().filter(|_| soon);
            d.den.burrows.iter().map(move |&b| {
                let opens = |&p: &usize| self.opens_for(d, p).any(|o| o == b);
                (b, pack.filter(opens).map(|p| d.den.packs[p]))
            })
        })
    }

    /// The burrows a pack comes out of: not one the player stands by, if there is
    /// another.
    fn opens_for<'a>(&'a self, d: &'a Lived, pack: usize) -> impl Iterator<Item = Burrow> + 'a {
        let behind = pack % 2 == 1 && d.den.burrows.iter().any(|b| b.behind);
        let far = move |b: &Burrow| (b.at.0 - self.player.x).hypot(b.at.1 - self.player.y) > DEN_APART;
        let of_the_pack = move |b: &&Burrow| b.behind == behind;
        let some_far = d.den.burrows.iter().filter(of_the_pack).any(far);
        d.den.burrows.iter().filter(of_the_pack).copied().filter(move |b| !some_far || far(b))
    }

    /// The color of each pack of a den, and whether all of it is dead.
    pub(super) fn packs_of<'a>(&'a self, d: &'a Lived) -> impl Iterator<Item = (f32, bool)> + 'a {
        d.den.packs.iter().enumerate().map(|(k, &color)| (color, d.inside[k] == 0 && self.out_of(d, k) == 0))
    }

    /// How many of a pack are out, and alive.
    fn out_of(&self, d: &Lived, pack: usize) -> usize {
        d.out.iter().filter(|o| o.pack == pack && !self.structures[o.i].is_broken()).count()
    }

    fn is_in(&self, room: Rect) -> bool {
        let (x, y) = (self.player.x, self.player.y);
        (room.0 as f32..room.2 as f32).contains(&x) && (room.1 as f32..room.3 as f32).contains(&y)
    }

    /// Whether structure `i` lives in a room where the player is not: it waits there.
    pub(super) fn waits_for_the_player(&self, i: usize) -> bool {
        self.dens.iter().any(|d| d.out.iter().any(|o| o.i == i) && !self.is_in(d.den.room))
    }

    /// Sends out those whose time has come, and opens the door once all of them are
    /// dead.
    pub(super) fn run_dens(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.dens.len() {
            let d = &self.dens[k];
            if self.packs_of(d).all(|(_, dead)| dead) {
                self.open_doors(d.den.lock, events);
                continue;
            }
            if !self.is_in(d.den.room) {
                self.dens[k].next_at = None;
                continue;
            }
            let Some(pack) = d.next_pack() else { continue };
            let out: usize = (0..d.inside.len()).map(|p| self.out_of(d, p)).sum();
            // The next ones as soon as nobody is left to fight.
            let latest = if out == 0 { tick + DEN_WAKES } else { u64::MAX };
            let next_at = self.dens[k].next_at.map_or(tick + DEN_WAKES, |at| at.min(latest));
            self.dens[k].next_at = Some(next_at);
            if tick >= next_at && out + self.dens[k].inside[pack] <= DEN_CROWD {
                self.send_out(k, pack);
                if self.dens[k].inside[pack] == 0 {
                    self.dens[k].next_at = Some(tick + DEN_PACK_EVERY);
                }
            }
        }
    }

    /// Sends out as many of a pack as find room before the burrows.
    fn send_out(&mut self, k: usize, pack: usize) {
        let burrows: Vec<Burrow> = self.opens_for(&self.dens[k], pack).collect();
        let color = self.dens[k].den.packs[pack];
        let (w, h) = waves::shape(EnemyKind::Weasel).size();
        for b in 0..burrows.len() * DEN_PACK {
            let ((x, y), (dx, dy)) = (burrows[b % burrows.len()].at, outward(burrows[b % burrows.len()].out));
            // Just out of the mouth; the next ones farther.
            let far = 2.0 + (b / burrows.len()) as f32 * (w.max(h) + 2) as f32;
            let corner = |v: f32, d: f32, size: usize| v + d * (far + size as f32 / 2.0) - size as f32 / 2.0;
            let at = (corner(x, dx, w).max(0.0) as usize, corner(y, dy, h).max(0.0) as usize);
            let weasel = waves::enemy(EnemyKind::Weasel, at, color, 1, 0);
            if self.dens[k].inside[pack] > 0 && self.has_room(&weasel) {
                self.add_structure(weasel);
                self.dens[k].out.push(Out { i: self.structures.len() - 1, pack, rammed: false });
                self.dens[k].inside[pack] -= 1;
            }
        }
    }

    /// Whether structure `i` lives in a room and just now cannot hurt the ship, that one
    /// of them has just rammed: it waits by it.
    pub(super) fn spares_the_ship(&self, i: usize) -> bool {
        self.tick < self.safe_until && self.dens.iter().any(|d| d.out.iter().any(|o| o.i == i))
    }

    /// Structure `i` rammed the ship. If it lives in a room, the others wait a little;
    /// and it did not die by the player: it counts as alive if the player falls.
    pub(super) fn rammed(&mut self, i: usize) {
        if let Some(one) = self.dens.iter_mut().flat_map(|d| &mut d.out).find(|o| o.i == i) {
            one.rammed = true;
            self.safe_until = self.safe_until.max(self.tick + DEN_SPARES);
        }
    }

    /// Those the player did not kill go back in: the player fell, or came back.
    pub(super) fn go_back_to_the_dens(&mut self) {
        for k in 0..self.dens.len() {
            self.dens[k].next_at = None;
            // Once all are dead, the door is open: nobody is left.
            let over = self.packs_of(&self.dens[k]).all(|(_, dead)| dead);
            for Out { i, pack, rammed } in std::mem::take(&mut self.dens[k].out) {
                let stands = !self.structures[i].is_broken();
                if stands {
                    self.clear_cells(i);
                    self.structures[i].fall();
                }
                self.dens[k].inside[pack] += (!over && (stands || rammed)) as usize;
            }
        }
    }
}
