// SPDX-License-Identifier: GPL-3.0-or-later
//! Ahuizotls: beasts of the water that live in rooms (see `dens`), each with a hand at the end
//! of its tail. It stays back and throws the hand along a line one sees; who is caught flies at
//! half their speed and is drawn to the beast, that comes. It wounds nobody. Blue breaks the
//! hand, for good; without it the beast runs at the ship.

use super::Arena;
use crate::structure::Structure;
use crate::tuning::{
    BEAST_RUNS, BEAST_STANDS, HAND_BACK, HAND_CATCHES, HAND_FLIES, HAND_HOLDS, HAND_PULLS, HAND_REACH, HAND_RESTS,
    HAND_SLOWS, HAND_STRENGTH, HAND_WARNS, SHOT_LEVELS,
};
use crate::waves::{self, EnemyKind};

/// What a hand does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Hand {
    /// Behind its beast, until that tick at least.
    Rests(u64),
    /// Its tail goes up: it will fly there, at that tick.
    Warns {
        at: u64,
        to: (f32, f32),
    },
    /// On its way, with so many cells left.
    Flies {
        to: (f32, f32),
        left: f32,
    },
    /// Holds the ship, until that tick at most.
    Holds(u64),
    ComesBack,
    /// Broken, or fallen with its beast.
    Gone,
}

/// A beast that came out, and its hand.
#[derive(Clone, Debug)]
pub(super) struct Tail {
    beast: usize,
    /// Its number among the structures, once there was room for it.
    hand: Option<usize>,
    /// Where it is, finer than a cell.
    at: (f32, f32),
    does: Hand,
}

/// How far behind the middle of its beast it rests, in cells.
const BEHIND: f32 = 27.0;

impl Arena {
    /// The beasts, by number, with where the hand of each is and what it does.
    pub fn tails(&self) -> impl Iterator<Item = (usize, (f32, f32), Hand)> + '_ {
        self.tails.iter().filter(|t| t.does != Hand::Gone && t.hand.is_some()).map(|t| (t.beast, t.at, t.does))
    }

    /// Whether a hand holds the ship; how much of its speed that leaves it, and how it is drawn.
    pub(super) fn held_by_a_hand(&self) -> Option<(f32, (f32, f32))> {
        let t = self.tails.iter().find(|t| matches!(t.does, Hand::Holds(_)))?;
        let (dx, dy) = toward((self.player.x, self.player.y), self.structures[t.beast].center());
        Some((HAND_SLOWS, (HAND_PULLS * dx, HAND_PULLS * dy)))
    }

    /// Whether structure `i` is a hand: beasts go past it.
    pub(super) fn is_a_hand(&self, i: usize) -> bool {
        self.tails.iter().any(|t| t.hand == Some(i))
    }

    /// One of a den that has a hand, just come out.
    pub(super) fn grow_a_tail(&mut self, beast: usize) {
        let at = self.structures[beast].center();
        self.tails.push(Tail { beast, hand: None, at, does: Hand::Rests(self.tick + HAND_RESTS / 2) });
    }

    /// Whether structure `i` is a beast that stands off: its hand does the work.
    pub(super) fn stands_off(&self, i: usize) -> bool {
        let Some(t) = self.tails.iter().find(|t| t.beast == i) else { return false };
        let far = distance(self.structures[i].center(), (self.player.x, self.player.y));
        match t.does {
            Hand::Gone | Hand::Holds(_) => false,
            Hand::Warns { .. } | Hand::Flies { .. } => true,
            Hand::Rests(_) | Hand::ComesBack => far < BEAST_STANDS && self.is_in_sight(i),
        }
    }

    /// Whether nothing solid stands between the middle of a beast and the ship.
    fn is_in_sight(&self, i: usize) -> bool {
        self.is_free_between(self.structures[i].center(), (self.player.x, self.player.y))
    }

    fn is_free_between(&self, from: (f32, f32), to: (f32, f32)) -> bool {
        let steps = (distance(from, to) / 3.0).ceil().max(1.0) as usize;
        (0..=steps).all(|k| {
            let share = k as f32 / steps as f32;
            let at = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
            let (x, y) = (at.0.max(0.0) as usize, at.1.max(0.0) as usize);
            let cell = (x, y, x + 1, y + 1);
            !self.structures.iter().any(|s| !s.is_enemy() && !s.is_broken() && s.covers_any(cell))
        })
    }

    pub(super) fn run_hands(&mut self, tick: u64) {
        for k in 0..self.tails.len() {
            let Tail { beast, hand, at, does } = self.tails[k].clone();
            if does == Hand::Gone {
                continue;
            }
            let over = self.structures[beast].is_broken();
            if over || hand.is_some_and(|i| self.structures[i].is_broken()) {
                self.lose_a_hand(k);
                continue;
            }
            if self.waits_for_the_player(beast) {
                // Out of its room, it holds nobody.
                if !matches!(does, Hand::Rests(_) | Hand::Gone) {
                    self.tails[k].does = Hand::ComesBack;
                }
                continue;
            }
            let Some(i) = hand else {
                self.show_a_hand(k);
                continue;
            };
            let (ship, from) = ((self.player.x, self.player.y), self.structures[beast].center());
            // One at a time.
            let holds_another =
                self.tails.iter().any(|t| matches!(t.does, Hand::Warns { .. } | Hand::Flies { .. } | Hand::Holds(_)));
            let does = match does {
                Hand::Rests(until) => {
                    self.carry_a_hand(k, i, self.behind(beast), HAND_BACK);
                    let near = distance(from, ship) < HAND_REACH && self.is_in_sight(beast);
                    if tick >= until && near && !holds_another {
                        Hand::Warns { at: tick + HAND_WARNS, to: ship }
                    } else {
                        does
                    }
                }
                Hand::Warns { at: then, to } if tick >= then => {
                    // As far as it goes, through where they were.
                    let (dx, dy) = toward(at, to);
                    let far = HAND_REACH + BEHIND;
                    Hand::Flies { to: (at.0 + far * dx, at.1 + far * dy), left: far }
                }
                Hand::Warns { .. } => does,
                Hand::Flies { to, left } => {
                    let next = self.carry_a_hand(k, i, to, HAND_FLIES);
                    if distance(next, ship) < HAND_CATCHES {
                        Hand::Holds(tick + HAND_HOLDS)
                    } else if left <= HAND_FLIES || next == at {
                        Hand::ComesBack
                    } else {
                        Hand::Flies { to, left: left - HAND_FLIES }
                    }
                }
                Hand::Holds(until) if tick >= until || !self.is_in_sight(beast) => Hand::ComesBack,
                Hand::Holds(_) => {
                    // Beside the ship, on the side of its beast.
                    let (dx, dy) = toward(ship, from);
                    self.carry_a_hand(k, i, (ship.0 + BESIDE * dx, ship.1 + BESIDE * dy), HAND_FLIES);
                    // Its beast comes past it, and takes its cells.
                    self.fill_cells(i);
                    does
                }
                Hand::ComesBack => {
                    let home = self.behind(beast);
                    let next = self.carry_a_hand(k, i, home, HAND_BACK);
                    // As near as it gets.
                    let stuck = next == at;
                    if stuck || distance(next, home) < 3.0 { Hand::Rests(tick + HAND_RESTS) } else { does }
                }
                Hand::Gone => does,
            };
            self.tails[k].does = does;
        }
    }

    /// The ship left, and is back: no hand holds it, nor flies to where it was.
    pub(super) fn call_the_hands_back(&mut self) {
        for tail in &mut self.tails {
            if matches!(tail.does, Hand::Warns { .. } | Hand::Flies { .. } | Hand::Holds(_)) {
                tail.does = Hand::ComesBack;
            }
        }
    }

    /// Where the hand of a beast rests: its body between it and the ship.
    fn behind(&self, beast: usize) -> (f32, f32) {
        let (x, y) = self.structures[beast].center();
        let (dx, dy) = toward((x, y), (self.player.x, self.player.y));
        (x - BEHIND * dx, y - BEHIND * dy)
    }

    /// A hand comes out from under its beast, once there is room round it.
    fn show_a_hand(&mut self, k: usize) {
        let (x, y) = self.structures[self.tails[k].beast].center();
        let (w, h) = waves::shape(EnemyKind::Hand).size();
        let first = self.behind(self.tails[k].beast);
        let round = (0..8).map(|k| (k as f32 * std::f32::consts::TAU / 8.0).sin_cos());
        let places = std::iter::once(first).chain(round.map(|(sin, cos)| (x + BEHIND * cos, y + BEHIND * sin)));
        for at in places {
            let corner = (at.0 - w as f32 / 2.0, at.1 - h as f32 / 2.0);
            if corner.0 < 1.0 || corner.1 < 1.0 {
                continue;
            }
            let hand = waves::enemy(EnemyKind::Hand, (corner.0 as usize, corner.1 as usize), SHOT_LEVELS[0], 1, 0);
            if self.has_room(&hand) {
                self.add_structure(hand.with_strength(HAND_STRENGTH));
                (self.tails[k].hand, self.tails[k].at) = (Some(self.structures.len() - 1), at);
                return;
            }
        }
    }

    /// Takes a hand that much nearer to a point: over other enemies, but into no wall, nor over
    /// the ship. Where it is then.
    fn carry_a_hand(&mut self, k: usize, i: usize, to: (f32, f32), by: f32) -> (f32, f32) {
        let at = self.tails[k].at;
        let far = distance(at, to);
        if far < 0.5 {
            return at;
        }
        let (dx, dy) = toward(at, to);
        let by = by.min(far);
        let (_, _, x1, y1) = self.structures[i].bounds();
        let (x0, y0) = self.structures[i].position();
        let (w, h) = (x1 - x0, y1 - y0);
        let ship = self.player_cells();
        for next in [(at.0 + by * dx, at.1 + by * dy), (at.0 + by * dx, at.1), (at.0, at.1 + by * dy)] {
            let corner = (next.0 - w as f32 / 2.0, next.1 - h as f32 / 2.0);
            if next == at || corner.0 < 0.0 || corner.1 < 0.0 {
                continue;
            }
            let corner = (corner.0 as usize, corner.1 as usize);
            let s = &self.structures[i];
            let off = corner.0 + w > self.width || corner.1 + h > self.height;
            let blocks =
                |(j, o): (usize, &Structure)| j != i && !o.is_enemy() && !o.is_broken() && s.overlaps_at(corner, o);
            if off || self.structures.iter().enumerate().any(blocks) || s.covers_any_at(corner, ship) {
                continue;
            }
            if corner != (x0, y0) {
                self.clear_cells(i);
                self.structures[i].move_to(corner);
                self.fill_cells(i);
                self.fill_those_under(i, (x0, y0, x1, y1));
            }
            self.tails[k].at = next;
            return next;
        }
        at
    }

    /// It broke, or its beast did: the beast runs from now on.
    fn lose_a_hand(&mut self, k: usize) {
        let Tail { beast, hand, .. } = self.tails[k];
        self.tails[k].does = Hand::Gone;
        if let Some(i) = hand.filter(|&i| !self.structures[i].is_broken()) {
            self.give_cells_back(i);
            self.structures[i].fall();
        }
        if !self.structures[beast].is_broken() {
            self.structures[beast] = self.structures[beast].clone().with_speed(BEAST_RUNS);
        }
    }

    /// All of them go back in with their beasts.
    pub(super) fn draw_the_hands_in(&mut self) {
        (0..self.tails.len()).for_each(|k| {
            if self.tails[k].does != Hand::Gone {
                self.lose_a_hand(k);
            }
        });
        self.tails.clear();
    }
}

/// How far from the middle of the ship it stays as it holds it: beside it, not over it.
const BESIDE: f32 = 14.0;

fn distance(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// The way from one point to another, a cell long.
fn toward(from: (f32, f32), to: (f32, f32)) -> (f32, f32) {
    let far = distance(from, to).max(0.01);
    ((to.0 - from.0) / far, (to.1 - from.1) / far)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::arena::dens::{Burrow, Den};
    use crate::footprint::Side;
    use crate::map::Map;

    const ROOM: crate::structure::Rect = (6, 6, 474, 294);

    /// A pack that comes out of the right wall of a bare room.
    fn arena() -> Arena {
        let mut map = Map::one_screen((150.0, 150.0), vec![Structure::door((20, 20, 26, 44), 3)]);
        let burrow = Burrow { at: (474.0, 150.0), out: Side::Left, behind: false };
        map.dens = vec![Den { room: ROOM, burrows: vec![burrow], packs: vec![Pack::Hands(2)], lock: 3, pace: 1.0 }];
        let mut a = Arena::from_map(&map);
        a.add_hull(20);
        a
    }

    use crate::arena::dens::Pack;

    fn holds(a: &Arena) -> bool {
        a.tails().any(|t| matches!(t.2, Hand::Holds(_)))
    }

    /// Goes on, doing this, until one hand holds the ship: the ticks it took.
    fn until_caught(a: &mut Arena) -> Option<usize> {
        (0..180 * 30).find(|_| {
            a.step(Input::default());
            holds(a)
        })
    }

    #[test]
    fn who_stands_still_is_caught_and_drawn_to_the_beast_that_costs_a_point() {
        let mut a = arena();
        a.still_the_waves();
        let hull = a.player().hull();
        let mut warned = false;
        let caught = (0..180 * 30).find(|_| {
            a.step(Input::default());
            warned |= a.tails().any(|t| matches!(t.2, Hand::Warns { .. }));
            // One at a time.
            assert!(a.tails().filter(|t| matches!(t.2, Hand::Holds(_) | Hand::Flies { .. })).count() <= 1);
            holds(&a)
        });
        println!("caught after {:?} s", caught.map(|t| t / 180));
        assert!(caught.is_some() && warned && a.player().hull() == hull, "it wounds nobody by itself");
        let hit = (0..720).find(|_| a.step(Input::default()).hit);
        println!("hit after {hit:?} ticks");
        assert!(hit.is_some_and(|t| t > 80), "{hit:?}");
        assert!(!holds(&a), "it lets go");
    }

    #[test]
    fn blue_at_the_hand_frees_sooner_than_flight() {
        let free = |fires: bool| {
            let mut a = arena();
            until_caught(&mut a).expect("caught");
            let taken = (0..1000).find(|_| {
                let (beast, hand, _) = a.tails().find(|t| matches!(t.2, Hand::Holds(_))).unwrap();
                let (p, b) = ((a.player().x, a.player().y), a.structures()[beast].center());
                let away = (p.0 - b.0, p.1 - b.1);
                let aim = (hand.0 - p.0, hand.1 - p.1);
                let input = if fires {
                    Input { fire: [true, false], aim, ..Input::default() }
                } else {
                    Input { move_dir: away, ..Input::default() }
                };
                a.step(input);
                !holds(&a)
            });
            (taken.expect("free in the end"), a)
        };
        let ((fires, a), (flees, _)) = (free(true), free(false));
        println!("free after {fires} ticks of blue, {flees} of flight");
        assert!(fires < 200 && flees > 2 * fires, "{fires}, {flees}");
        assert_eq!(a.structures().iter().filter(|s| s.color() == Some(SHOT_LEVELS[0]) && !s.is_broken()).count(), 1);
    }

    #[test]
    fn a_beast_without_its_hand_runs_and_the_door_only_asks_for_the_beasts() {
        let mut a = arena();
        a.still_the_waves();
        until_caught(&mut a).expect("caught");
        let hands: Vec<usize> = a.tails.iter().filter_map(|t| t.hand).collect();
        hands.iter().for_each(|&i| a.break_part(i));
        assert!((0..180 * 12).any(|_| a.step(Input::default()).hit), "it runs at the ship");
        let mut a = arena();
        until_caught(&mut a).expect("caught");
        let beasts: Vec<usize> = a.tails.iter().map(|t| t.beast).collect();
        assert_eq!(beasts.len(), 2);
        beasts.iter().for_each(|&i| a.break_part(i));
        assert!((0..10).any(|_| !a.step(Input::default()).opened.is_empty()));
        assert!(a.structures().iter().all(|s| !s.is_enemy() || s.is_broken()), "the hands fall with them");
    }

    /// Whoever falls finds them all back in, and whole.
    #[test]
    fn they_go_back_in() {
        let mut a = arena();
        a.still_the_waves();
        until_caught(&mut a).expect("caught");
        a.go_back_to_the_dens();
        assert!(a.tails().next().is_none() && a.structures().iter().all(|s| !s.is_enemy() || s.is_broken()));
        assert!(until_caught(&mut a).is_some());
        assert_eq!(a.tails().count(), 2);
    }

    #[test]
    fn who_gets_out_of_the_room_is_free() {
        let mut a = arena();
        a.still_the_waves();
        a.dens[0].den.room = (130, 6, 474, 294);
        until_caught(&mut a).expect("caught");
        a.move_player_to((100.0, 150.0));
        a.step(Input::default());
        assert!(!holds(&a) && a.held_by_a_hand().is_none());
    }
}
