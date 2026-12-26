// SPDX-License-Identifier: GPL-3.0-or-later
//! A net over the room of a boss that walks on it: knots, that blue breaks and that are mended
//! after a while, and the meshes between them, on each of which it stands in turn.

use super::middle;
use crate::arena::Arena;
use crate::boss::drawing::POSES;
use crate::boss::kit::Play;
use crate::structure::{Rect, Structure};
use crate::tuning::SHOT_LEVELS;
use crate::waves;

/// A knot of the net.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Knot {
    /// Its number among the structures, its middle, and its place in the net: which column,
    /// which row.
    pub body: usize,
    pub at: (f32, f32),
    pub place: (usize, usize),
    /// The tick it broke at, until it is mended.
    pub broke_at: Option<u64>,
}

/// A net: its knots, and how many columns and rows of them.
#[derive(Clone, Debug, Default)]
pub(in crate::arena) struct Net {
    knots: Vec<Knot>,
    size: (usize, usize),
}

/// From one knot to the next, across and down, in cells: as far as its feet are.
const MESH: (f32, f32) = (88.0, 67.0);
/// How strong a knot is, next to a breakable block of its size.
const STRENGTH: f32 = 7.0;

impl Arena {
    /// The knots of the net, if the boss has one, and how many columns and rows.
    pub fn net(&self) -> (&[Knot], (usize, usize)) {
        (&self.net.knots, self.net.size)
    }

    /// The knots around the mesh a point is the middle of.
    pub fn knots_round(&self, (x, y): (f32, f32)) -> impl Iterator<Item = &Knot> + '_ {
        let near = move |k: &&Knot| (k.at.0 - x).abs() < 0.7 * MESH.0 && (k.at.1 - y).abs() < 0.7 * MESH.1;
        self.net.knots.iter().filter(near)
    }

    /// Whether structure `i` is a knot, and not one it stands on.
    pub fn is_a_knot_to_spare(&self, i: &Structure) -> bool {
        let at = self.boss_body(0).map_or((0.0, 0.0), |b| b.0);
        let is_it = |k: &Knot| std::ptr::eq(&self.structures[k.body], i);
        self.net.knots.iter().any(is_it) && !self.knots_round(at).any(is_it)
    }

    /// Lays a net round the boss, in its middle, as many columns and rows as its room holds.
    pub(crate) fn lay_a_net(&mut self, room: Rect) {
        const DRAWN: &str = include_str!("../../../../../art/monsters/boss-arachne/shape-knot.txt");
        let (shape, marks) = waves::drawn(DRAWN.lines().filter(|l| !l.starts_with(';') && !l.is_empty()));
        let (w, h) = shape.size();
        let ((x, y), _) = self.boss_body(0).expect("a boss");
        let size = net_for(room);
        // In the middle of the room, it stands on the first of the two middle meshes one way.
        let before = |count: usize| ((count - 2) / 2) as f32 + 0.5;
        let first = (x - MESH.0 * before(size.0), y - MESH.1 * before(size.1));
        for (column, row) in (0..size.1).flat_map(|r| (0..size.0).map(move |c| (c, r))) {
            let at = (first.0 + MESH.0 * column as f32, first.1 + MESH.1 * row as f32);
            let corner = ((at.0 - w as f32 / 2.0).round() as usize, (at.1 - h as f32 / 2.0).round() as usize);
            let knot = Structure::breakable_shaped(corner, shape.clone(), SHOT_LEVELS[0]);
            let strength = STRENGTH * knot.strength().expect("it breaks");
            self.add_structure(knot.with_strength(strength).with_marks(marks.clone()));
            let body = self.structures.len() - 1;
            self.net.knots.push(Knot { body, at, place: (column, row), broke_at: None });
        }
        self.net.size = size;
    }

    /// The middles of the meshes that still hold, but for the one it is on: three knots at
    /// least; if none does, all of them.
    fn meshes(&self, from: (f32, f32)) -> Vec<(f32, f32)> {
        let (first, (columns, rows)) = (self.net.knots[0].at, self.net.size);
        let middle = |c: usize, r: usize| (first.0 + MESH.0 * (c as f32 + 0.5), first.1 + MESH.1 * (r as f32 + 0.5));
        let all: Vec<_> = (0..rows - 1).flat_map(|r| (0..columns - 1).map(move |c| middle(c, r))).collect();
        let others: Vec<_> = all.into_iter().filter(|m| (m.0 - from.0).hypot(m.1 - from.1) > 20.0).collect();
        let holds = |m: &(f32, f32)| self.knots_round(*m).filter(|k| k.broke_at.is_none()).count() >= 3;
        let held: Vec<_> = others.iter().copied().filter(holds).collect();
        if held.is_empty() { others } else { held }
    }

    /// Settles the mesh it goes to, the nearest to where the player will be, and shows it.
    pub(super) fn settle_a_mesh(&mut self, play: &mut Play, radius: f32, after: u64) {
        let (from, to) = (self.points(play.body).0, self.player_soon_at(after / 2));
        let far = |m: &(f32, f32)| (m.0 - to.0).hypot(m.1 - to.1);
        let next = self.meshes(from).into_iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        play.aimed = next.unwrap_or(from);
        self.strike_there(play.aimed, radius, after);
    }

    /// Goes over to it, above everything, and turns its head to the side the player is on.
    pub(super) fn hop_to_the_mesh(&mut self, play: &mut Play, tick: u64) {
        let (since, by) = (tick - play.from, play.until - play.from - 2);
        if since == 0 {
            play.left = self.points(play.body).0;
            play.way = self.boss.as_ref().expect("a boss").bodies[play.body].pose as i64;
            self.leave_the_ground(play.body);
        }
        if since > by {
            return;
        }
        let ((x0, y0), (x1, y1)) = (play.left, play.aimed);
        let share = since as f32 / by as f32;
        let to = if self.player.y < y1 { POSES as i64 / 2 } else { 0 };
        let pose = play.way + ((to - play.way) as f32 * share).round() as i64;
        let at = (x0 + (x1 - x0) * share, y0 + (y1 - y0) * share);
        self.fly_there(play.body, at, pose.rem_euclid(POSES as i64) as u32);
        if since == by {
            self.come_down_there(play.body);
        }
    }

    /// On its feet again, its head to the side the player is on.
    pub(crate) fn stand_up(&mut self) {
        let below = self.player.y >= self.points(0).0.1;
        self.change_shape_turned(if below { 0 } else { POSES / 2 });
    }

    /// What broke is known, and mended after so many ticks.
    pub(crate) fn mind_the_net(&mut self, tick: u64, mends_after: u64) {
        for k in 0..self.net.knots.len() {
            let Knot { body, broke_at, .. } = self.net.knots[k];
            if !self.structures[body].is_broken() {
                continue;
            }
            let broke_at = broke_at.unwrap_or(tick);
            self.net.knots[k].broke_at = Some(broke_at);
            if tick >= broke_at + mends_after {
                self.mend_a_knot(k);
            }
        }
    }

    /// Not on the player: later. Never on her: the meshes she stands on have theirs beside her
    /// feet.
    fn mend_a_knot(&mut self, k: usize) {
        let body = self.net.knots[k].body;
        if self.structures[body].covers_any(self.box_around_player(2.0)) {
            return;
        }
        self.structures[body].grow_back(0.0);
        self.fill_cells(body);
        self.net.knots[k].broke_at = None;
    }

    /// Those round it, whole again at once: it holds on to them.
    pub(crate) fn mend_the_knots_under(&mut self) {
        let at = self.points(0).0;
        let under: Vec<usize> = self.knots_round(at).map(|k| k.body).collect();
        for k in 0..self.net.knots.len() {
            if under.contains(&self.net.knots[k].body) && self.net.knots[k].broke_at.is_some() {
                self.mend_a_knot(k);
            }
        }
    }

    /// The whole net, as it was at first.
    pub(super) fn mend_the_net(&mut self) {
        for k in 0..self.net.knots.len() {
            let body = self.net.knots[k].body;
            self.structures[body].grow_back(0.0);
            self.fill_cells(body);
            self.net.knots[k].broke_at = None;
        }
    }

    /// How many of the knots it stands on are broken.
    pub(crate) fn knots_gone_under(&self) -> usize {
        self.knots_round(self.points(0).0).filter(|k| self.structures[k.body].is_broken()).count()
    }
}

/// How many columns and rows of knots a room holds: the long way of the net along its own.
fn net_for(room: Rect) -> (usize, usize) {
    if room.2 - room.0 >= room.3 - room.1 { (4, 3) } else { (3, 4) }
}

/// Where the one that walks on the net first stands, from the middle of its room: in the middle
/// of a mesh, as the net has an even number of them one way.
pub(crate) fn first_mesh(room: Rect) -> (f32, f32) {
    let (x, y) = middle(room);
    let (columns, _) = net_for(room);
    if columns == 4 { (x, y - MESH.1 / 2.0) } else { (x - MESH.0 / 2.0, y) }
}
