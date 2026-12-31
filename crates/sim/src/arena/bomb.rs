// SPDX-License-Identifier: GPL-3.0-or-later
//! The bomb the player drops: electricity crawls out of it in branching arcs,
//! round the rock, brighter and brighter; then all it reached discharges at
//! once. It strikes on every frequency: whatever a thing's color, it breaks.
//! Bosses only lose a good part of their strength.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use super::{Arena, Events};
use crate::Burst;
use crate::boss::Role;
use crate::rng::Rng;
use crate::structure::{Kind, Structure};
use crate::tuning::{BOMB_BOSS_SHARES, BOMB_BURNS, BOMB_GROWS, BOMB_REACH, BOMB_WAVES, BOMBS_MOST, SHOT_LEVELS};
use crate::weapon::shot_strength;

/// Side of a block of the grid its electricity runs on, in cells. It may pass a
/// wall thinner than this: the levels have none.
const BLOCK: usize = 5;
/// How many arcs run to a random end each, sharing their way at first.
const ENDS: usize = 90;
/// How much harder than along another a way can be: what makes arcs crooked.
const CROOKED: f32 = 1.6;
/// The ticks the discharge takes to go through the whole zone.
const SWEEP: f32 = 30.0;

/// A straight piece of an arc.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bolt {
    /// Its ends, in map cells: from the side of the bomb.
    pub from: (f32, f32),
    pub to: (f32, f32),
    /// How far its end is along the way, from 0 (the bomb) to 1 (the edge).
    pub far: f32,
    /// Which color it is of: blue, green, red or violet (0 to 3).
    pub color: usize,
    /// How many arcs go through it.
    pub weight: u32,
}

/// A bomb under way.
#[derive(Clone, Debug)]
pub struct Bomb {
    at: (f32, f32),
    dropped: u64,
    arcs: Vec<Bolt>,
    /// The blocks around it: where the first one starts, how many across, and
    /// how far each is, as `Bolt::far` (above 1: out of reach).
    corner: (usize, usize),
    across: usize,
    far: Vec<f32>,
    /// Whether a boss felt it yet.
    felt: bool,
    /// Whether its boss was gone in the mist while it struck.
    missed: bool,
}

impl Bomb {
    /// Where it was dropped, in map cells.
    pub fn at(&self) -> (f32, f32) {
        self.at
    }

    pub fn arcs(&self) -> &[Bolt] {
        &self.arcs
    }

    /// How far its arcs have crawled at `tick`, from 0 to 1.
    pub fn growth(&self, tick: u64) -> f32 {
        let t = (tick.saturating_sub(self.dropped) as f32 / BOMB_GROWS as f32).min(1.0);
        // Slowly at first, then all over the place.
        t * t * (3.0 - 2.0 * t)
    }

    /// How far along its discharge is at `tick`, from 0 to 1, once it began.
    pub fn discharge(&self, tick: u64) -> Option<f32> {
        let since = tick.checked_sub(self.dropped + BOMB_GROWS)?;
        Some((since as f32 / BOMB_BURNS as f32).min(1.0))
    }

    /// Whether its electricity is on this structure, once it has gone so far.
    fn touches(&self, s: &Structure, gone: f32) -> bool {
        let (x0, y0, x1, y1) = s.bounds();
        let block = |v: usize, corner: usize| (v.saturating_sub(corner) / BLOCK).min(self.across - 1);
        let (left, right) = (block(x0.saturating_sub(BLOCK), self.corner.0), block(x1 + BLOCK, self.corner.0));
        let (top, bottom) = (block(y0.saturating_sub(BLOCK), self.corner.1), block(y1 + BLOCK, self.corner.1));
        (top..=bottom).flat_map(|j| (left..=right).map(move |i| (i, j))).any(|(i, j)| {
            if self.far[j * self.across + i] > gone {
                return false;
            }
            // The block and those next to it: it jumps to what it is near.
            let (x, y) = (self.corner.0 + i * BLOCK, self.corner.1 + j * BLOCK);
            s.covers_any((x.saturating_sub(BLOCK), y.saturating_sub(BLOCK), x + 2 * BLOCK, y + 2 * BLOCK))
        })
    }

    /// Whether it has reached this point, once it has gone so far.
    fn reaches(&self, (x, y): (f32, f32), gone: f32) -> bool {
        let (i, j) = ((x - self.corner.0 as f32) / BLOCK as f32, (y - self.corner.1 as f32) / BLOCK as f32);
        let inside = i >= 0.0 && j >= 0.0 && (i as usize) < self.across && (j as usize) < self.across;
        inside && self.far[j as usize * self.across + i as usize] <= gone
    }
}

impl Arena {
    /// The bombs the player has left.
    pub fn bombs(&self) -> u32 {
        self.bombs
    }

    /// Gives the player that many bombs, those of the last level, say: no more
    /// than they can carry.
    pub fn set_bombs(&mut self, bombs: u32) {
        self.bombs = bombs.min(BOMBS_MOST);
    }

    /// Won: that many more, if there is room for them.
    pub(super) fn win_bombs(&mut self, bombs: u32, events: &mut Events) {
        let had = self.bombs;
        self.set_bombs(had + bombs);
        events.bomb_won |= self.bombs > had;
    }

    /// One more, found on the way: false if there is no room for it.
    pub(crate) fn win_a_bomb(&mut self) -> bool {
        let had = self.bombs;
        self.set_bombs(had + 1);
        self.bombs > had
    }

    /// The bomb under way, if there is one.
    pub fn bomb(&self) -> Option<&Bomb> {
        self.bomb.as_ref()
    }

    /// Drops a bomb where the player is, if they have one and none is under
    /// way.
    pub(super) fn drop_bomb(&mut self, tick: u64, events: &mut Events) {
        // Nor on a boss that wakes up: it would be lost.
        let wakes = self.boss.as_ref().is_some_and(|b| b.waking(tick).is_some());
        if self.bombs == 0 || self.bomb.is_some() || wakes {
            return;
        }
        self.bombs -= 1;
        self.bomb = Some(self.new_bomb((self.player.x, self.player.y), tick));
        events.bomb_dropped = true;
    }

    /// The way its electricity goes from there: round the rock, through what
    /// it breaks, along ways drawn at random.
    fn new_bomb(&self, at: (f32, f32), tick: u64) -> Bomb {
        let half = BOMB_REACH as usize / BLOCK + 1;
        let across = 2 * half + 1;
        // Its block in the middle, but at the edges of the map.
        let corner = |v: f32| (v as usize / BLOCK).saturating_sub(half) * BLOCK;
        let corner = (corner(at.0), corner(at.1));
        let middle = |k: usize| {
            ((corner.0 + k % across * BLOCK + BLOCK / 2) as f32, (corner.1 + k / across * BLOCK + BLOCK / 2) as f32)
        };
        let blocks: Vec<&Structure> = self.structures.iter().filter(|s| !s.is_broken() && !conducts(s)).collect();
        let open = |k: usize| {
            let (x, y) = middle(k);
            let (x, y) = (x as usize, y as usize);
            x < self.width
                && y < self.height
                && (!self.is_wall(x, y) || !blocks.iter().any(|s| s.covers_any((x, y, x + 1, y + 1))))
        };
        let mut rng = Rng::new(tick ^ ((at.0 as u64) << 20) ^ ((at.1 as u64) << 40));
        let start = (at.1 as usize - corner.1) / BLOCK * across + (at.0 as usize - corner.0) / BLOCK;
        // The nearest first; lengths in thousandths of a cell, to be compared.
        let mut length = vec![u32::MAX; across * across];
        let mut before = vec![usize::MAX; across * across];
        let mut todo = BinaryHeap::from([Reverse((0u32, start))]);
        let mut reached = Vec::new();
        length[start] = 0;
        while let Some(Reverse((l, k))) = todo.pop() {
            if l > length[k] {
                continue;
            }
            reached.push(k);
            let (i, j) = ((k % across) as i64, (k / across) as i64);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (i, j) = (i + dx, j + dy);
                if i < 0 || j < 0 || i >= across as i64 || j >= across as i64 {
                    continue;
                }
                let n = j as usize * across + i as usize;
                let step = BLOCK as f32 * (dx as f32).hypot(dy as f32) * (1.0 + (CROOKED - 1.0) * rng.unit());
                let l = l + (step * 1000.0) as u32;
                if l < length[n] && l <= (BOMB_REACH * 1000.0) as u32 && open(n) {
                    (length[n], before[n]) = (l, k);
                    todo.push(Reverse((l, n)));
                }
            }
        }
        let far: Vec<f32> = length.iter().map(|&l| l as f32 / (BOMB_REACH * 1000.0)).collect();
        // Arcs: from blocks drawn at random back to the bomb.
        let (mut weight, mut color) = (vec![0u32; across * across], vec![0usize; across * across]);
        for end in 0..ENDS {
            let mut k = reached[rng.below(reached.len())];
            while k != start {
                if weight[k] == 0 {
                    color[k] = end % 4;
                }
                weight[k] += 1;
                k = before[k];
            }
        }
        let piece = |k: usize| {
            let from = if before[k] == start { at } else { middle(before[k]) };
            Bolt { from, to: middle(k), far: far[k], color: color[k], weight: weight[k] }
        };
        let arcs = reached.iter().copied().filter(|&k| weight[k] > 0).map(piece).collect();
        Bomb { at, dropped: tick, arcs, corner, across, far, felt: false, missed: false }
    }

    /// The bomb under way goes on by a tick.
    pub(super) fn run_bomb(&mut self, tick: u64, events: &mut Events) {
        let Some(mut bomb) = self.bomb.take() else { return };
        let grown = bomb.growth(tick);
        // What bosses fired burns in it at once.
        self.projectiles.retain(|p| {
            let burns = bomb.reaches(p.at, grown);
            if burns {
                events.shot_down.push(*p);
            }
            !burns
        });
        let Some(discharge) = bomb.discharge(tick) else {
            self.bomb = Some(bomb);
            return;
        };
        if discharge == 0.0 {
            events.bomb_burst = true;
            // Waves too, but no violet one: it would take a field of its own, for
            // ten seconds.
            let (x, y) = (bomb.at.0 as usize, bomb.at.1 as usize);
            if self.is_open(bomb.at.0, bomb.at.1) {
                for color in SHOT_LEVELS {
                    let amplitude = BOMB_WAVES * shot_strength(color);
                    self.medium.emit(Burst { amplitude, ..Burst::point(x, y, color) });
                }
            }
        }
        let gone = discharge * BOMB_BURNS as f32 / SWEEP;
        bomb.missed |= gone >= 1.0 && self.is_the_boss_away();
        for i in 0..self.structures.len() {
            let s = &self.structures[i];
            // Nor what is only seen.
            if s.is_broken() || !can_strike(s) || !bomb.touches(s, gone.min(1.0)) || self.is_a_mirage(s) {
                continue;
            }
            if self.structures[i].is_of_a_boss() {
                // On every frequency: what shelters it from waves does not from
                // this; only its plate does.
                let up = self.boss.as_ref().is_some_and(|b| b.is_awake());
                let safe = !up || !self.in_the_lair() || self.is_shut_in(i);
                // Over all of the discharge but its sweep.
                let ticks = BOMB_BURNS as f32 - SWEEP;
                if safe || gone < 1.0 {
                    continue;
                }
                // It gets used to them: counted once it is hurt, wherever the
                // player was as it went off.
                let boss = self.boss.as_mut().expect("a part of a boss");
                if !std::mem::replace(&mut bomb.felt, true) {
                    boss.bombed += 1;
                }
                let share = BOMB_BOSS_SHARES[(boss.bombed - 1).min(BOMB_BOSS_SHARES.len() - 1)];
                if self.structures[i].shock(share / ticks) {
                    self.break_structure(i, events);
                }
            } else if self.structures[i].shock(1.0) {
                self.break_structure(i, events);
                events.bombed.push(i);
            } else if self.structures[i].switch_on(tick) {
                events.triggered.push(i);
            }
        }
        if discharge < 1.0 {
            self.bomb = Some(bomb);
        } else if bomb.missed && !bomb.felt {
            // Lost on nobody: it is given back.
            self.win_bombs(1, events);
        }
    }

    /// Whether a bomb goes off this very tick that no one felt yet: a boss that has no body then feels it.
    pub(crate) fn feels_the_bomb(&mut self, tick: u64) -> bool {
        let Some(bomb) = self.bomb.as_mut().filter(|b| !b.felt && b.discharge(tick).is_some()) else { return false };
        bomb.felt = true;
        self.boss.iter_mut().for_each(|boss| boss.bombed += 1);
        true
    }

    /// Whether the player is in the room of a boss that fights, and nothing of it is there for
    /// now.
    fn is_the_boss_away(&self) -> bool {
        self.boss.as_ref().is_some_and(|b| {
            let gone = |i: usize| self.structures[i].is_broken();
            let away = |i: usize| self.structures[i].is_away();
            b.is_awake() && self.in_the_lair() && b.every_part().all(gone) && b.every_part().any(away)
        })
    }

    /// Whether this is the core of a boss, its plate still up.
    fn is_shut_in(&self, i: usize) -> bool {
        self.boss.as_ref().is_some_and(|b| {
            b.parts(Role::Core).any(|c| c == i) && b.parts(Role::Plate).any(|p| !self.structures[p].is_broken())
        })
    }
}

/// Whether the bomb does something to this.
fn can_strike(s: &Structure) -> bool {
    matches!(s.kind(), Kind::Breakable { .. } | Kind::Trigger(_) | Kind::Gong)
}

/// Whether its electricity runs over this: what it strikes, and the armor of
/// bosses too.
fn conducts(s: &Structure) -> bool {
    can_strike(s) || s.is_of_a_boss()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::tuning::{BOMBS_AT_START, VIOLET};

    /// Drops a bomb at (240, 150) among these, and lets it go off: the numbers
    /// of what broke.
    fn bombed(structures: &[Structure]) -> Vec<usize> {
        let mut a = Arena::with_layout((240.0, 150.0), structures);
        let mut broken = a.step(Input { bomb: true, ..Input::default() }).broken;
        for _ in 0..BOMB_GROWS + BOMB_BURNS + 1 {
            broken.extend(a.step(Input::default()).broken);
        }
        assert!(a.bomb().is_none());
        broken.sort_unstable();
        broken
    }

    fn block(x: usize, y: usize, color: f32) -> Structure {
        Structure::breakable((x, y, x + 24, y + 24), color).with_strength(1e6)
    }

    #[test]
    fn it_breaks_things_of_every_color_however_strong_within_its_reach() {
        let [blue, green, red] = SHOT_LEVELS;
        let near = [block(300, 140, blue), block(150, 140, green), block(230, 60, red), block(230, 220, VIOLET)];
        assert_eq!(bombed(&near), [0, 1, 2, 3]);
        assert_eq!(bombed(&[block(450, 10, blue)]), [], "far away");
    }

    #[test]
    fn it_goes_round_the_rock_not_through_it() {
        let blue = SHOT_LEVELS[0];
        // Behind a wall as high as the map: safe; behind one with a gap: not.
        let shut = Structure::scenery((280, 0, 290, 300));
        assert_eq!(bombed(&[shut, block(310, 140, blue)]), []);
        let open = Structure::scenery((280, 120, 290, 300));
        assert_eq!(bombed(&[open, block(310, 100, blue)]), [1]);
    }

    #[test]
    fn three_at_the_start_one_at_a_time() {
        let mut a = Arena::with_layout((240.0, 150.0), &[]);
        let mut dropped = 0;
        for _ in 0..4 * (BOMB_GROWS + BOMB_BURNS) {
            // The key held down, as it were.
            let events = a.step(Input { bomb: true, ..Input::default() });
            dropped += events.bomb_dropped as u32;
            assert_eq!(a.bombs(), BOMBS_AT_START - dropped);
        }
        assert_eq!((dropped, a.bombs()), (BOMBS_AT_START, 0));
    }

    #[test]
    fn nobody_carries_more_than_ten() {
        let mut a = Arena::with_layout((240.0, 150.0), &[]);
        let mut events = Events::default();
        a.set_bombs(8);
        a.win_bombs(5, &mut events);
        assert_eq!((a.bombs(), events.bomb_won), (BOMBS_MOST, true));
        let mut events = Events::default();
        a.win_bombs(1, &mut events);
        assert_eq!((a.bombs(), events.bomb_won), (BOMBS_MOST, false));
    }

    #[test]
    fn five_waves_cleared_give_one() {
        let mut a = Arena::with_layout((240.0, 150.0), &[]);
        a.start_waves_now(3);
        let mut won = Vec::new();
        for _ in 0..180 * 120 {
            let events = a.step(Input::default());
            if events.bomb_won {
                won.push(a.waves().unwrap().number());
            }
            // Every enemy broken as it comes.
            let enemies = a.structures().iter().enumerate().filter(|(_, s)| s.is_enemy() && !s.is_broken());
            let enemies: Vec<usize> = enemies.map(|(i, _)| i).collect();
            enemies.into_iter().for_each(|i| a.break_part(i));
            if a.waves().unwrap().number() == 11 {
                break;
            }
        }
        assert_eq!(won, [5, 10]);
        assert_eq!(a.bombs(), BOMBS_AT_START + 2);
    }

    #[test]
    fn its_arcs_run_from_the_bomb_outward_in_four_colors() {
        let mut a = Arena::with_layout((240.0, 150.0), &[Structure::scenery((260, 100, 270, 200))]);
        a.step(Input { bomb: true, ..Input::default() });
        let bomb = a.bomb().unwrap();
        let arcs = bomb.arcs();
        assert!(arcs.len() > 200, "{} pieces", arcs.len());
        assert!((0..4).all(|c| arcs.iter().filter(|a| a.color == c).count() > 20));
        for arc in arcs {
            // Each goes on from another, or from the bomb; none in the rock.
            assert!(arc.from == bomb.at() || arcs.iter().any(|b| b.to == arc.from), "{arc:?} hangs in the air");
            assert!(!a.is_wall(arc.to.0 as usize, arc.to.1 as usize), "{arc:?} is in the rock");
            assert!(arc.far > 0.0 && arc.far <= 1.0);
        }
    }
}
