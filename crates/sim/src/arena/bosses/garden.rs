// SPDX-License-Identifier: GPL-3.0-or-later
//! The trees in the room of a boss of the Borrowed Garden, for its rule; and what one sees of those bosses
//! besides their bodies.

use crate::Burst;
use crate::arena::Arena;
use crate::arena::leaves::{Kind, Leaves, Tree};
use crate::boss::kit::Besides;
use crate::structure::{Rect, holds, middle};

/// A point of the map, in cells.
type Spot = (f32, f32);

/// A tree in the room of a boss, as its rule sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LairTree {
    pub(crate) at: Spot,
    pub(crate) color: f32,
    /// The one it had at first.
    pub(crate) first: f32,
    /// Whether the player taught it that color.
    pub(crate) is_taught: bool,
    /// How near it is to turn, from 0 to 1.
    pub(crate) learns: f32,
}

/// Which way the eyes of the Chameleon look, up in its tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eyes {
    TwoWays,
    AtYou,
    AtTheNextTree,
}

/// What one sees of a boss of the garden besides its bodies, on the map.
#[derive(Clone, Debug, PartialEq)]
pub enum GardenSight {
    /// Somebody up in a tree: where, the way its front is, its eyes, how much of it is left, from 0 to 2
    /// parts gone, and the color it wears; its tongue, from where to where, and how much of it is out.
    InATree { at: Spot, front: f32, eyes: Eyes, gone: usize, coat: f32, tongue: Option<(Spot, Spot, f32)> },
    /// She who dances before the hive: the mouth of its hole, the way that looks; the way they will fly, if
    /// she runs a map; whether she goes round, for what is near; the middle of the swarm, if it is out.
    Dance { mouth: Spot, front: f32, way: Option<f32>, rounds: bool, swarm: Option<Spot> },
    /// His bower: its middle, and the way its court is; how many leaves he tore off for it.
    Bower { at: Spot, front: f32, leaves: usize },
    /// The trees that rustle, and the one a tail sticks out of; the leaf on its head: where, and its color.
    Rustle { trees: Vec<Spot>, tail: Option<Spot>, leaf: Option<(Spot, f32)> },
    /// The voice she took, in her beak or rolling back: where, and its color; her nest, that is drawn only.
    Bead { bead: Option<(Spot, f32)>, nest: Spot },
    /// Its three knots, and how much each let go, from 0 to 1; whether the whole net is slack; where a root runs
    /// along the ground, from where to where, and how far it got.
    Knots { knots: [(Spot, f32); 3], is_slack: bool, root: Option<(Spot, Spot, f32)> },
    /// The cloth they stretch, from one end to the other as it is now; the puddle a bucket left; whether they
    /// quarrel, and where.
    Dye { cloth: Option<(Spot, Spot)>, puddle: Option<Spot>, quarrel: Option<Spot> },
    /// The season he wears, by number, none once he has no face left; where he hangs his masks; how near the
    /// year is to turn, from 0 to 1.
    Year { season: Option<usize>, at: Spot, turns: f32 },
    /// A coat that lies there.
    Coat { at: Spot },
    /// Rats, each where it is and the way it looks, and whether they sit up; their color.
    Rats { rats: Vec<(Spot, f32)>, sit: bool, color: f32 },
}

impl Arena {
    /// Plants a tree in the room of a boss: nobody bumps into it.
    pub(super) fn plant(&mut self, room: Rect, at: Rect, color: f32, kind: Kind) {
        self.trees.push(Tree::new(Leaves { room, at, color, kind }));
    }

    /// The trees of the room of the boss, in the order they were laid.
    pub(crate) fn lair_trees(&self) -> Vec<LairTree> {
        let lair = self.lair_room();
        let here = self.trees.iter().filter(|t| Some(t.leaves.room) == lair);
        here.map(|t| LairTree {
            at: middle(self.cells_of_tree(t)),
            color: t.color,
            first: t.leaves.color,
            is_taught: t.is_taught,
            learns: t.full.iter().copied().fold(0.0, f32::max),
        })
        .collect()
    }

    /// One ring all round, of so high waves, from before the mouth of a body, the way it looks: with this step,
    /// and in the coat of this color. It wounds nobody.
    pub(crate) fn sing_a_ring(
        &mut self,
        (body, way): (usize, f32),
        step: f32,
        color: f32,
        (height, cycles): (f32, f32),
    ) {
        // Out of the box of its body: inside, a wall or a hollow that is calmed would swallow it.
        const OUT: f32 = 5.0;
        const ASIDE: [f32; 7] = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6];
        let Some((x0, y0, x1, y1)) = self.body_box(body) else { return };
        let (at, inside) = (self.point_of(body), |v: f32, a: usize, b: usize| v > a as f32 - OUT && v < b as f32 + OUT);
        let mouth = |aside: f32| {
            let on = |far: u32| (at.0 + far as f32 * (way + aside).cos(), at.1 + far as f32 * (way + aside).sin());
            let out = (0..200).find(|&far| !(inside(on(far).0, x0, x1) && inside(on(far).1, y0, y1)))?;
            // How far it is heard before something stands in the way.
            let is_open = |p: Spot| self.is_in_the_room(p) && !self.is_wall(p.0 as usize, p.1 as usize);
            let clear = (0..5).take_while(|k| is_open(on(out + 8 * k))).count();
            (clear > 0).then_some((on(out), clear))
        };
        let all: Vec<(Spot, usize)> = ASIDE.into_iter().filter_map(mouth).collect();
        let longest = all.iter().map(|m| m.1).max();
        let Some(&((x, y), _)) = all.iter().find(|m| Some(m.1) == longest) else { return };
        let ring = Burst::point(x as usize, y as usize, step);
        self.medium.emit_in(Burst { amplitude: height, cycles, ..ring }, color);
    }

    /// The color a voice has once it got from one point to another: that of the last leaves on the way, if
    /// there are some, thick enough.
    pub(crate) fn coat_on_the_way(&self, from: Spot, to: Spot) -> Option<f32> {
        const THICK: usize = 18;
        let far = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
        let on = |d: usize| {
            let share = d as f32 / far;
            (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1))
        };
        let crossed = self.trees.iter().filter_map(|t| {
            let at = self.cells_of_tree(t);
            let inside: Vec<usize> = (0..far as usize).filter(|&d| holds(at, on(d))).collect();
            (inside.len() >= THICK && !t.is_bare).then(|| (inside[inside.len() - 1], t.color))
        });
        crossed.max_by_key(|c| c.0).map(|c| c.1)
    }

    /// The nearest place to that one that is so far from every tree, and from the walls: who lies there bare is
    /// hit by what one fires as it is.
    pub(crate) fn clear_of_the_trees(&self, at: Spot, by: f32, walls: f32) -> Spot {
        let m = self.middle_of_the_lair();
        let mut at = self.within_the_walls(at, walls);
        for tree in self.lair_trees() {
            let (dx, dy) = (at.0 - tree.at.0, at.1 - tree.at.1);
            let far = dx.hypot(dy);
            if far >= by {
                continue;
            }
            let away = (tree.at.0 + by * dx / far.max(1.0), tree.at.1 + by * dy / far.max(1.0));
            let kept = self.within_the_walls(away, walls);
            // Not between a tree and a wall.
            let fits = far > 1.0 && (kept.0 - tree.at.0).hypot(kept.1 - tree.at.1) >= by - 2.0;
            at =
                if fits { kept } else { self.out_of_a_tree(tree.at, by.min((m.0 - tree.at.0).hypot(m.1 - tree.at.1))) };
        }
        at
    }

    /// A place that far from a tree, toward the middle of the room: out of its leaves, that would give their
    /// color to all one fires there.
    pub(crate) fn out_of_a_tree(&self, tree: Spot, by: f32) -> Spot {
        let m = self.middle_of_the_lair();
        let far = (m.0 - tree.0).hypot(m.1 - tree.1).max(1.0);
        (tree.0 + by * (m.0 - tree.0) / far, tree.1 + by * (m.1 - tree.1) / far)
    }

    /// The boss gives that tree of its room this color: nobody taught it, then.
    pub(crate) fn paint_a_tree(&mut self, n: usize, color: f32) {
        let (lair, tick) = (self.lair_room(), self.tick);
        if let Some(t) = self.trees.iter_mut().filter(|t| Some(t.leaves.room) == lair).nth(n) {
            t.paint(color, tick);
        }
    }

    /// Pecks a tree of its room bare, or lets it have its leaves again.
    pub(crate) fn peck_bare(&mut self, n: usize, is_bare: bool) {
        let lair = self.lair_room();
        if let Some(t) = self.trees.iter_mut().filter(|t| Some(t.leaves.room) == lair).nth(n) {
            t.is_bare = is_bare;
        }
    }

    /// So many cells of a hedge of its room are overgrown, from its left end: they give no color. None: it is
    /// whole again.
    pub(crate) fn overgrow(&mut self, n: usize, wide: usize) {
        let lair = self.lair_room();
        if let Some(t) = self.trees.iter_mut().filter(|t| Some(t.leaves.room) == lair).nth(n) {
            t.cells = (t.leaves.at.0 + wide, t.leaves.at.1, t.leaves.at.2, t.leaves.at.3);
        }
    }

    /// How high the waves of that color are there, squared, on average over a box that wide and high.
    pub(crate) fn sung_there(&self, (x, y): Spot, half: (f32, f32), color: f32) -> f32 {
        const EVERY: usize = 3;
        let side = |v: f32| v.max(0.0) as usize;
        let (xs, ys) = (side(x - half.0)..side(x + half.0), side(y - half.1)..side(y + half.1));
        let cells = ys.step_by(EVERY).flat_map(|y| xs.clone().step_by(EVERY).map(move |x| (x, y)));
        let is_it =
            |&(x, y): &(usize, usize)| self.medium.own_wavelength(x, y).is_some_and(|w| (w - color).abs() < 8.0);
        let (count, sum) = cells.fold((0, 0.0), |(count, sum), at| {
            let high = if is_it(&at) { self.medium.value(at.0, at.1) } else { 0.0 };
            (count + 1, sum + high * high)
        });
        sum / count.max(1) as f32
    }

    /// Whether what moves there has a broad step, that of the big voice, whatever its coat.
    pub(crate) fn is_broad_there(&self, (x, y): Spot, half: (f32, f32)) -> bool {
        const BROAD: f32 = 36.0;
        let side = |v: f32| v.max(0.0) as usize;
        let heard = self.medium.heard((side(x - half.0), side(y - half.1), side(x + half.0), side(y + half.1)));
        heard.speed > 0.0 && heard.step() > BROAD
    }

    /// Whether the ship is among the leaves of that tree of the room.
    pub(crate) fn is_ship_in_a_tree(&self, n: usize) -> bool {
        let lair = self.lair_room();
        let tree = self.trees.iter().filter(|t| Some(t.leaves.room) == lair).nth(n);
        tree.is_some_and(|t| holds(self.cells_of_tree(t), (self.player.x, self.player.y)))
    }

    /// What one sees of the boss besides its bodies, if it is one of the garden.
    pub fn garden_sight(&self) -> Option<GardenSight> {
        match self.boss.as_ref()?.besides(self.tick)? {
            Besides::Garden(Some(GardenSight::Rats { rats, sit, color })) => {
                let rats = rats.into_iter().map(|(at, way)| (self.within_the_walls(at, 5.0), way)).collect();
                Some(GardenSight::Rats { rats, sit, color })
            }
            Besides::Garden(sight) => sight,
            _ => None,
        }
    }
}
