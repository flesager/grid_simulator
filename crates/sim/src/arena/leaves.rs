// SPDX-License-Identifier: GPL-3.0-or-later
//! The leaves of the Borrowed Garden. They stop nobody. What goes through them comes out in their color
//! and keeps its own step: a small voice in red still passes between bars, a big one in blue still goes
//! round corners. Clipped ones keep their color; loose ones take the one they hear, sung to for two or
//! three seconds, and so does the orange tree in its tub, that one takes along.

use super::{Arena, Events};
use crate::structure::{Rect, holds};
use crate::tuning::{
    LEAVES_COLORS, LEAVES_DRESS, LEAVES_EDGE, LEAVES_FORGET, LEAVES_FULL, LEAVES_HOLD_BACK, LEAVES_LISTEN,
    LEAVES_SOONEST, LEAVES_THIN, TUB_WIDE, WELL_RADIUS,
};

/// How they are kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Cut square: the same color for ever.
    Clipped,
    /// Ragged: takes the color it hears.
    Loose,
    /// Loose, and in a tub: the action key takes it along.
    Tub,
}

/// A tree or a hedge of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaves {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its cells; those of a tub, where it stands at first.
    pub at: Rect,
    pub color: f32,
    pub kind: Kind,
}

/// One, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeavesLook {
    pub at: Rect,
    pub color: f32,
    pub kind: Kind,
    /// The color it is about to take, and how near it is to it, from 0 to 1.
    pub learns: Option<(f32, f32)>,
    /// For how many ticks it has had its color.
    pub since: u64,
    pub in_hand: bool,
    /// Whether somebody pecked it bare.
    pub is_bare: bool,
}

/// Up to where each is told from the next. Both voices from near are more red than green where they are not
/// one yet, and never as much as yellow.
const UP_TO: [f32; 3] = [25.5, 47.5, 58.5];

/// The waves along one side of a tree, over the last tenths of a second: what they are, and what they do.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Heard {
    /// How high they are, squared; the same, times their color; how fast they move, squared. By cell, summed over solver steps.
    pub(super) height: f32,
    pub(super) color: f32,
    pub(super) speed: f32,
}

impl Heard {
    /// How far they go in one wave, by how fast they move for how high they are: short for a small voice, long
    /// for a big one, whatever their coat.
    pub(super) fn step(&self) -> f32 {
        std::f32::consts::TAU * crate::SPEED * (self.height / self.speed.max(STILL * 1e-3)).sqrt()
    }
}

/// One, in the arena.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tree {
    pub(super) leaves: Leaves,
    /// Its cells now: a boss may have it shrink; and whether one pecked it bare: it does nothing then.
    pub(super) cells: Rect,
    pub(super) is_bare: bool,
    pub(super) color: f32,
    turned: u64,
    /// Whether the ship taught it its color.
    pub(super) is_taught: bool,
    /// By side, then by color.
    ears: [Heard; 4],
    pub(super) full: [f32; 4],
    /// The middle of a tub, and whether the ship has it.
    tub: (f32, f32),
    in_hand: bool,
}

/// How much of what a side heard is left a tick later.
const KEPT: f32 = 0.98;
/// Lower than that, squared and summed, it is still.
const STILL: f32 = 1e-6;

impl Tree {
    pub(super) fn new(leaves: Leaves) -> Self {
        let tub = crate::structure::middle(leaves.at);
        let (color, ears) = (leaves.color, [Heard::default(); 4]);
        Self {
            leaves,
            cells: leaves.at,
            is_bare: false,
            color,
            turned: 0,
            is_taught: false,
            ears,
            full: [0.0; 4],
            tub,
            in_hand: false,
        }
    }

    /// It has that color, and nobody taught it.
    pub(super) fn paint(&mut self, color: f32, tick: u64) {
        if self.color != color {
            (self.color, self.turned) = (color, tick);
        }
        (self.full, self.is_taught) = ([0.0; 4], false);
    }

    /// What it hears best that is not its own color: which color, and how high.
    fn hears(&self) -> Option<(usize, f32)> {
        let read = self.ears.iter().filter(|e| e.height > STILL).map(|e| {
            let color = e.color / e.height;
            // A small one passes over nothing, half of a big one comes back from among the leaves, in their color.
            let mixed = LEAVES_HOLD_BACK * ((e.step() - 30.0) / 30.0).clamp(0.0, 1.0);
            ((color - mixed * self.color) / (1.0 - mixed), e.height)
        });
        let off = |(color, height): &(f32, f32)| (color - self.color).abs() * height;
        let (color, height) = read.max_by(|a, b| off(a).total_cmp(&off(b)))?;
        let sung = UP_TO.iter().filter(|&&most| color > most).count();
        (LEAVES_COLORS[sung] != self.color).then_some((sung, height * (1.0 - KEPT)))
    }

    /// Learns for one tick; the color it turns to, if it is full.
    fn learns(&mut self, hears: bool) -> Option<f32> {
        let heard = if hears { self.hears() } else { None };
        for (k, (full, most)) in self.full.iter_mut().zip(LEAVES_FULL).enumerate() {
            let more = heard.filter(|h| h.0 == k).map_or(0.0, |h| h.1);
            *full = (*full + ((more - LEAVES_FORGET) / most).min(1.0 / LEAVES_SOONEST)).max(0.0);
        }
        let k = (0..4).find(|&k| self.full[k] >= 1.0)?;
        self.full = [0.0; 4];
        Some(LEAVES_COLORS[k])
    }
}

impl Arena {
    /// The trees and hedges of the garden.
    pub fn trees(&self) -> impl Iterator<Item = LeavesLook> + '_ {
        self.trees.iter().map(|t| {
            let best = (0..4).max_by(|&a, &b| t.full[a].total_cmp(&t.full[b])).expect("four colors");
            LeavesLook {
                at: self.cells_of_tree(t),
                color: t.color,
                kind: t.leaves.kind,
                learns: (t.full[best] > 0.0).then_some((LEAVES_COLORS[best], t.full[best])),
                since: self.tick.saturating_sub(t.turned),
                in_hand: t.in_hand,
                is_bare: t.is_bare,
            }
        })
    }

    /// Whether waves are counted here by how high they are, whatever their step: where they borrow coats.
    pub(super) fn counts_by_height(&self) -> bool {
        self.is_a_garden
    }

    /// How fast a cell moves, for what a wave of this color does there.
    pub(super) fn motion_at(&self, (x, y): (usize, usize), color: f32) -> f32 {
        if self.counts_by_height() {
            self.medium.value(x, y) * std::f32::consts::TAU * crate::SPEED / color
        } else {
            self.medium.velocity(x, y)
        }
    }

    pub(super) fn cells_of_tree(&self, tree: &Tree) -> Rect {
        if tree.leaves.kind != Kind::Tub {
            return tree.cells;
        }
        let (x, y) = if tree.in_hand { (self.player.x, self.player.y) } else { tree.tub };
        let left = |v: f32, most: usize| ((v.round() as usize).saturating_sub(TUB_WIDE / 2)).min(most - TUB_WIDE);
        let (x0, y0) = (left(x, self.width), left(y, self.height));
        (x0, y0, x0 + TUB_WIDE, y0 + TUB_WIDE)
    }

    /// After a solver step: what is among the leaves takes their color, gently at their edge.
    pub(super) fn dress_the_waves(&mut self) {
        for k in (0..self.trees.len()).filter(|&k| !self.trees[k].is_bare).collect::<Vec<_>>() {
            let (at, color) = (self.cells_of_tree(&self.trees[k]), self.trees[k].color);
            let (x0, y0, x1, y1) = at;
            // Who sings from among them starts a few cells from their edge: all of it is theirs.
            let is_inside = holds(at, (self.player.x, self.player.y));
            if (x1 - x0).min(y1 - y0) < LEAVES_THIN || is_inside {
                self.medium.dress(at, color, LEAVES_DRESS);
                continue;
            }
            for y in y0..y1 {
                // Rings two cells wide, from the edge in.
                let deep = ((y - y0).min(y1 - 1 - y) / 2).min(LEAVES_EDGE.len() - 1);
                for (d, &share) in LEAVES_EDGE.iter().enumerate().take(deep) {
                    self.medium.dress((x0 + 2 * d, y, x0 + 2 * d + 2, y + 1), color, share);
                    self.medium.dress((x1 - 2 * d - 2, y, x1 - 2 * d, y + 1), color, share);
                }
                self.medium.dress((x0 + 2 * deep, y, x1 - 2 * deep, y + 1), color, LEAVES_EDGE[deep]);
            }
        }
    }

    /// Those of the room listen for one tick; those of a room one left are as at first.
    pub(super) fn run_leaves(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.trees.len() {
            let mut tree = self.trees[k];
            if !self.is_in(tree.leaves.room) {
                self.trees[k] = Tree::new(tree.leaves);
                continue;
            }
            if tree.leaves.kind == Kind::Clipped || tree.is_bare {
                continue;
            }
            let (x0, y0, x1, y1) = self.cells_of_tree(&tree);
            let sides = [(x0 - 1, y0, x0, y1), (x1, y0, x1 + 1, y1), (x0, y0 - 1, x1, y0), (x0, y1, x1, y1 + 1)];
            for (ear, side) in tree.ears.iter_mut().zip(sides) {
                let heard = self.medium.heard(side);
                ear.height = KEPT * ear.height + heard.height;
                ear.color = KEPT * ear.color + heard.color;
                ear.speed = KEPT * ear.speed + heard.speed;
            }
            // Whoever sings from among them teaches them nothing, nor does anybody but the ship.
            let is_inside = holds((x0, y0, x1, y1), (self.player.x, self.player.y));
            let is_sung_to = tick.saturating_sub(self.sang_at) < LEAVES_LISTEN;
            if let Some(color) = tree.learns(is_sung_to && !is_inside) {
                (tree.color, tree.turned, tree.is_taught) = (color, tick, true);
                events.leaves_turned += 1;
            }
            self.trees[k] = tree;
        }
    }

    /// All as at first.
    pub(super) fn restore_the_leaves(&mut self) {
        self.trees.iter_mut().for_each(|t| *t = Tree::new(t.leaves));
    }

    /// The nearest tub one could take.
    fn tub_to_take(&self) -> Option<usize> {
        let far = |t: &Tree| (t.tub.0 - self.player.x).hypot(t.tub.1 - self.player.y);
        let is_free = |t: &Tree| t.leaves.kind == Kind::Tub && !t.in_hand && !t.is_bare && self.is_in(t.leaves.room);
        let there = self.trees.iter().enumerate().filter(|(_, t)| is_free(t) && far(t) < WELL_RADIUS);
        there.min_by(|a, b| far(a.1).total_cmp(&far(b.1))).map(|(k, _)| k)
    }

    /// Whether the player holds something that the action key puts down: a charge, a lantern, a tub.
    pub fn carries_something(&self) -> bool {
        self.charge().is_some() || self.hand_lamps().any(|l| l.in_hand) || self.trees.iter().any(|t| t.in_hand)
    }

    /// Whether the player could take a tub now.
    pub fn tub_in_reach(&self) -> bool {
        self.tub_to_take().is_some()
    }

    /// The action key: puts down the tub in hand, or takes the one that is there. Whether it was for one.
    pub(super) fn act_on_a_tub(&mut self, events: &mut Events) -> bool {
        if let Some(k) = self.trees.iter().position(|t| t.in_hand) {
            (self.trees[k].tub, self.trees[k].in_hand) = ((self.player.x, self.player.y), false);
            events.let_go = true;
            return true;
        }
        let Some(k) = self.tub_to_take() else { return false };
        self.trees[k].in_hand = true;
        events.taken = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::footprint::Footprint;
    use crate::map::Map;
    use crate::structure::Structure;

    const ROOM: Rect = (30, 30, 450, 270);
    const B: f32 = LEAVES_COLORS[0];
    const G: f32 = LEAVES_COLORS[1];
    const Y: f32 = LEAVES_COLORS[2];
    const R: f32 = LEAVES_COLORS[3];
    const BLUE: [bool; 2] = [true, false];
    const BOTH: [bool; 2] = [true, true];
    const RED: [bool; 2] = [false, true];

    /// A room of the garden with these leaves and that in it, the ship on its left.
    fn garden(leaves: &[(Kind, Rect, f32)], more: Vec<Structure>) -> Arena {
        let (x0, y0, x1, y1) = ROOM;
        let around = (0..300).flat_map(|y| (0..480).map(move |x| (x, y)));
        let around = around.filter(|&(x, y)| !(x0..x1).contains(&x) || !(y0..y1).contains(&y));
        let (shape, at) = Footprint::from_cells(around).unwrap();
        let all = std::iter::once(Structure::bedrock_shaped(at, shape)).chain(more).collect();
        let mut map = Map::one_screen((96.0, 150.0), all);
        map.is_a_garden = true;
        map.leaves = leaves.iter().map(|&(kind, at, color)| Leaves { room: ROOM, at, color, kind }).collect();
        Arena::from_map(&map)
    }

    fn fire(fire: [bool; 2], aim: (f32, f32)) -> Input {
        Input { fire, aim, ..Input::default() }
    }

    /// After how many ticks this button goes on, if it does in so many seconds.
    fn goes_on(a: &mut Arena, keys: [bool; 2], seconds: u64) -> Option<u64> {
        (0..180 * seconds).find(|_| !a.step(fire(keys, (1.0, 0.0))).triggered.is_empty())
    }

    /// Posts of one block, gaps of two, across the room.
    fn bars(x: usize) -> impl Iterator<Item = Structure> {
        (0..13).map(move |k| Structure::scenery((x, 36 + 18 * k, x + 6, 42 + 18 * k)))
    }

    #[test]
    fn a_wave_takes_the_color_of_the_leaves_and_each_button_hears_only_its_own() {
        for (keys, name) in [(BLUE, "blue"), (BOTH, "both"), (RED, "red")] {
            for leaf in LEAVES_COLORS {
                for button in LEAVES_COLORS {
                    // A small voice in yellow is something to red and to green: no room asks for it.
                    if leaf == Y && button != Y && button != B {
                        continue;
                    }
                    let hedge = (Kind::Clipped, (132, 36, 138, 264), leaf);
                    let mut a = garden(&[hedge], vec![Structure::trigger((174, 138, 198, 162), button, 2)]);
                    let on = goes_on(&mut a, keys, 4);
                    assert_eq!(on.is_some(), leaf == button, "{name} through {leaf} at {button}: {on:?}");
                    assert!(on.is_none_or(|t| t < 270), "{name} through {leaf}: {on:?}");
                }
            }
        }
    }

    /// The step is the ship's: in red leaves a small voice goes between bars, a big one never does.
    #[test]
    fn it_keeps_its_step() {
        for (keys, leaf, passes) in [(BLUE, R, true), (RED, R, false), (RED, B, false), (BOTH, G, true)] {
            let mut more: Vec<Structure> = bars(180).collect();
            more.push(Structure::trigger((216, 138, 240, 162), leaf, 2));
            let mut a = garden(&[(Kind::Clipped, (150, 36, 156, 264), leaf)], more);
            assert_eq!(goes_on(&mut a, keys, 5).is_some(), passes, "{keys:?} through {leaf}");
        }
    }

    /// What this tree turns to, and when, for a key held at it.
    fn turns(a: &mut Arena, keys: [bool; 2], aim: (f32, f32), k: usize, seconds: u64) -> Option<(f32, u64)> {
        let own = a.trees().nth(k).unwrap().color;
        (0..180 * seconds).find_map(|t| {
            a.step(fire(keys, aim));
            let now = a.trees().nth(k).unwrap().color;
            (now != own).then_some((now, t))
        })
    }

    #[test]
    fn a_loose_tree_takes_the_color_it_hears() {
        let mut wrong = Vec::new();
        for (keys, sung) in [(BLUE, B), (BOTH, G), (RED, R)] {
            for own in LEAVES_COLORS.into_iter().filter(|&c| c != sung) {
                for ahead in [6, 10, 16] {
                    let x = 96 + 6 * ahead;
                    let mut a = garden(&[(Kind::Loose, (x, 126, x + 48, 174), own)], Vec::new());
                    let turned = turns(&mut a, keys, (1.0, 0.0), 0, 9);
                    println!("{sung} at {own}, {ahead} blocks: {:?}", turned.map(|t| (t.0, t.1 as f32 / 180.0)));
                    // Red only teaches from near.
                    let far = sung == R && ahead == 16;
                    if turned.map(|t| t.0) != Some(sung) && !far || turned.is_some_and(|t| t.1 < 200) {
                        wrong.push((sung, own, ahead, turned));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// Who circles round a boss and fires at him turns no tree by accident: one has to mean it.
    #[test]
    fn firing_at_something_else_turns_none() {
        for keys in [BLUE, BOTH, RED] {
            for own in [B, G, R] {
                let at = |x: usize, y: usize| (Kind::Loose, (x - 24, y - 24, x + 24, y + 24), own);
                let trees = [at(152, 88), at(328, 88), at(152, 212), at(328, 212)];
                let mut a = garden(&trees, vec![Structure::scenery((218, 128, 262, 172))]);
                for t in 0..180 * 40u32 {
                    let angle = t as f32 * 0.9 / 80.0;
                    let (dx, dy) = (80.0 * angle.cos(), 80.0 * angle.sin());
                    a.move_player_to((240.0 + dx, 150.0 + dy));
                    a.step(fire(keys, (-dx, -dy)));
                }
                assert!(a.trees().all(|t| t.color == own), "{keys:?} at {own}");
            }
        }
    }

    /// Through clipped leaves of each color, by a small voice and by a big one, at trees of each other one.
    #[test]
    fn a_borrowed_coat_teaches_it_too() {
        let mut wrong = Vec::new();
        for (keys, name) in [(BLUE, "small"), (RED, "big")] {
            for sung in LEAVES_COLORS {
                for own in LEAVES_COLORS.into_iter().filter(|&c| c != sung) {
                    let hedge = (Kind::Clipped, (120, 102, 144, 198), sung);
                    let mut a = garden(&[hedge, (Kind::Loose, (192, 126, 240, 174), own)], Vec::new());
                    let turned = turns(&mut a, keys, (1.0, 0.0), 1, 12);
                    println!("{name} in {sung} at {own}: {:?}", turned.map(|t| (t.0, t.1 as f32 / 180.0)));
                    // A big one may need more than that, but it is never taken for another.
                    if turned.map_or(name == "small", |t| t.0 != sung) {
                        wrong.push((name, sung, own, turned));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    #[test]
    fn its_own_color_and_who_sings_from_inside_teach_it_nothing() {
        for (keys, own) in [(BLUE, B), (BOTH, G), (RED, R)] {
            let mut a = garden(&[(Kind::Loose, (132, 126, 180, 174), own)], Vec::new());
            assert_eq!(turns(&mut a, keys, (1.0, 0.0), 0, 20), None, "{own}, sung to in its own color");
        }
        for keys in [BLUE, BOTH, RED] {
            for own in LEAVES_COLORS {
                for x in [100.0, 120.0, 140.0] {
                    let mut a = garden(&[(Kind::Loose, (96, 126, 144, 174), own)], Vec::new());
                    a.move_player_to((x, 150.0));
                    assert_eq!(turns(&mut a, keys, (1.0, 0.0), 0, 10), None, "{keys:?} in {own}, at {x}");
                }
            }
        }
        // Nor does a clipped one ever learn anything.
        let mut a = garden(&[(Kind::Clipped, (132, 126, 180, 174), R)], Vec::new());
        assert_eq!(turns(&mut a, BLUE, (1.0, 0.0), 0, 10), None);
    }

    #[test]
    fn a_tub_goes_along_and_dresses_what_one_fires() {
        let button = |c: f32| vec![Structure::trigger((300, 138, 324, 162), c, 2)];
        let mut a = garden(&[(Kind::Tub, (90, 162, 114, 186), R)], button(R));
        assert!(goes_on(&mut a, BLUE, 3).is_none());
        assert!(a.tub_in_reach());
        assert!(a.step(Input { action: true, ..Input::default() }).taken);
        let right = Input { move_dir: (1.0, 0.0), ..Input::default() };
        (0..60).for_each(|_| drop(a.step(right)));
        let at = a.trees().next().unwrap().at;
        assert!(a.player().x > 110.0 && holds(at, (a.player().x, a.player().y)));
        assert!(goes_on(&mut a, BLUE, 4).is_some(), "a blue shot from among red leaves");
        assert!(a.step(Input { action: true, ..Input::default() }).let_go);
        let there = a.trees().next().unwrap().at;
        (0..60).for_each(|_| drop(a.step(right)));
        assert_eq!(a.trees().next().unwrap().at, there, "it stays where it was put");
    }

    /// On the ground it learns as a tree does, red too, and back.
    #[test]
    fn a_tub_on_the_ground_can_be_taught() {
        for (first, keys, wanted) in [(B, RED, R), (R, BLUE, B), (R, [true; 2], G)] {
            let mut a = garden(&[(Kind::Tub, (150, 138, 174, 162), first)], Vec::new());
            let turned = (0..180 * 5).find(|_| {
                a.step(Input { fire: keys, aim: (1.0, 0.0), ..Input::default() });
                a.trees().next().unwrap().color != first
            });
            println!("{first} to {wanted}: {turned:?}");
            assert_eq!((turned.is_some(), a.trees().next().unwrap().color), (true, wanted), "from {first}");
        }
    }
}
