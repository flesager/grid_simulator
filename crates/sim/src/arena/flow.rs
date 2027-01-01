// SPDX-License-Identifier: GPL-3.0-or-later
//! The way to the player's ship from anywhere on the map, for the enemies
//! that head for it: a distance field on a coarse grid, grown from the
//! ship's block round the obstacles (breadth-first). An enemy steps toward
//! the neighboring block nearest the ship, so it goes round rocks, into
//! and out of hollows, and along mirrors, instead of pushing straight at
//! them.

use std::collections::VecDeque;

use crate::structure::{Rect, Structure};

/// Side of a block of the grid, in cells.
const BLOCK: usize = 6;
/// Ticks after which the field is grown again even if the ship stayed in
/// its block.
const REFRESH: u64 = 90;
/// Fewest ticks between two growths when the ship changes blocks, or an
/// obstacle moves: at full speed the ship does every 7 ticks, a train every
/// 4, and a growth costs about a millisecond.
const MIN_INTERVAL: u64 = 20;
/// How far the field grows from the ship, in blocks (beyond, enemies head
/// straight for the ship): past where enemies appear.
const REACH: u32 = 110;
/// A block that cannot be reached.
const FAR: u32 = u32::MAX;

/// The cells it was grown from: the ship's, and the one of the late one if there is one.
type FromTwo = ((usize, usize), Option<(usize, usize)>);

/// Distances to the ship, in blocks, on a grid of `BLOCK`-cell blocks.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct FlowField {
    cols: usize,
    rows: usize,
    dist: Vec<u32>,
    /// The blocks enemies cannot pass, known within `REACH` of the ship
    /// only (`known`: left, top, right, bottom, exclusive), so that the
    /// work does not grow with the map; and the arena's obstacle count they
    /// were worked out for (see `update`).
    blocked: Vec<bool>,
    known: Rect,
    obstacles_seen: Option<u64>,
    /// The blocks the last growth reached, to reset before the next.
    reached: Vec<usize>,
    /// The ship's block when the field was grown, and the tick.
    from: Option<FromTwo>,
    made_at: u64,
    /// Nothing is open beside the ship: ways lead to the nearest open block, maybe behind a wall.
    in_a_nook: bool,
}

impl FlowField {
    /// An empty field for a `map`-sized map (grown on first use).
    pub(super) fn new(map: (usize, usize)) -> Self {
        let (cols, rows) = (map.0.div_ceil(BLOCK), map.1.div_ceil(BLOCK));
        let (dist, blocked) = (vec![FAR; cols * rows], vec![false; cols * rows]);
        let (known, reached) = ((0, 0, 0, 0), Vec::new());
        Self {
            cols,
            rows,
            dist,
            blocked,
            known,
            obstacles_seen: None,
            reached,
            from: None,
            made_at: 0,
            in_a_nook: false,
        }
    }

    /// Grows the field again from the ship at `target` (map cells), and from the late one, when
    /// the obstacles changed or the ship changed blocks (at most every
    /// `MIN_INTERVAL` ticks), or the field is `REFRESH` ticks old.
    /// `obstacles` counts the changes to the obstacles' cells (see
    /// `is_obstacle`).
    pub(super) fn update(
        &mut self,
        (target, other): ((f32, f32), Option<(f32, f32)>),
        tick: u64,
        (structures, water): (&[Structure], &[Rect]),
        obstacles: u64,
    ) {
        let block = self.block_of(target);
        let other = other.map(|at| self.block_of(at));
        let changed = self.obstacles_seen != Some(obstacles) || self.from != Some((block, other));
        let due = tick >= self.made_at + if changed { MIN_INTERVAL } else { REFRESH };
        if !due && self.from.is_some() {
            return;
        }
        self.find_blocked(block, structures, water);
        self.obstacles_seen = Some(obstacles);
        self.from = Some((block, other));
        self.made_at = tick;
        for k in self.reached.drain(..) {
            self.dist[k] = FAR;
        }
        let (blocked, size) = (&self.blocked, (self.cols, self.rows));
        let start = block.1 * self.cols + block.0;
        self.dist[start] = 0;
        self.reached.push(start);
        let mut queue = VecDeque::from([block]);
        // The nearer of the two draws each enemy.
        if let Some((x, y)) = other.filter(|&(x, y)| !blocked[y * size.0 + x] && (x, y) != block) {
            self.dist[y * size.0 + x] = 0;
            self.reached.push(y * size.0 + x);
            queue.push_back((x, y));
        }
        // In a nook, with nothing open beside it: from the nearest open block.
        self.in_a_nook = neighbors(size, block, blocked).next().is_none();
        if self.in_a_nook
            && let Some((x, y)) = nearest(size, target, block, |k| !blocked[k])
        {
            let k = y * size.0 + x;
            self.dist[k] = 1;
            self.reached.push(k);
            queue.push_back((x, y));
        }
        while let Some((x, y)) = queue.pop_front() {
            let d = self.dist[y * self.cols + x] + 1;
            if d > REACH {
                continue;
            }
            for (nx, ny) in neighbors(size, (x, y), blocked) {
                let k = ny * self.cols + nx;
                if self.dist[k] == FAR {
                    self.dist[k] = d;
                    self.reached.push(k);
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    /// Where to head from `from` (map cells): the middle of the
    /// neighboring block nearest the ship, or `None` if no neighbor leads
    /// there (the ship is out of reach, or this is its own block). From a
    /// place pressed against a wall, back to the nearest open block first.
    pub(super) fn next_toward(&self, from: (f32, f32)) -> Option<(f32, f32)> {
        let here = self.block_of(from);
        let own = self.dist[here.1 * self.cols + here.0];
        let beside = neighbors((self.cols, self.rows), here, &self.blocked)
            .filter(|&(x, y)| self.dist[y * self.cols + x] != FAR)
            .min_by_key(|&(x, y)| self.dist[y * self.cols + x]);
        let best = beside.or_else(|| {
            let reached = |k: usize| self.dist[k] != FAR;
            nearest((self.cols, self.rows), from, here, reached).filter(|_| own == FAR)
        })?;
        let next = self.dist[best.1 * self.cols + best.0];
        // Only a step that brings it nearer (or, from a blocked block
        // hugging a wall, back onto the field).
        if own != FAR && next >= own {
            return None;
        }
        let half = BLOCK as f32 / 2.0;
        Some(((best.0 * BLOCK) as f32 + half, (best.1 * BLOCK) as f32 + half))
    }

    /// Whether the ship is where nothing is open beside it.
    pub(super) fn is_in_a_nook(&self) -> bool {
        self.in_a_nook
    }

    /// Whether there is a way to the ship from there, or from right beside it (whoever hugs a wall).
    pub(super) fn has_a_way(&self, from: (f32, f32)) -> bool {
        const BESIDE: usize = 2;
        let (x, y) = self.block_of(from);
        let rows = y.saturating_sub(BESIDE)..(y + BESIDE + 1).min(self.rows);
        let columns = x.saturating_sub(BESIDE)..(x + BESIDE + 1).min(self.cols);
        rows.into_iter().any(|y| columns.clone().any(|x| self.dist[y * self.cols + x] != FAR))
    }

    /// The block a map point falls in.
    fn block_of(&self, (x, y): (f32, f32)) -> (usize, usize) {
        let at = |v: f32, n: usize| ((v.max(0.0) as usize) / BLOCK).min(n - 1);
        (at(x, self.cols), at(y, self.rows))
    }

    /// Works out which blocks enemies cannot pass, within `REACH` of the
    /// ship's block `around`: those with a cell of an obstacle, and those
    /// next to them (an enemy is several cells wide). `water` is what else they cannot pass.
    fn find_blocked(&mut self, around: (usize, usize), structures: &[Structure], water: &[Rect]) {
        let (cols, rows) = (self.cols, self.rows);
        let (x0, y0, x1, y1) = self.known;
        for y in y0..y1 {
            self.blocked[y * cols + x0..y * cols + x1].fill(false);
        }
        let reach = REACH as usize + 1;
        let (x0, y0) = (around.0.saturating_sub(reach), around.1.saturating_sub(reach));
        let (x1, y1) = ((around.0 + reach + 1).min(cols), (around.1 + reach + 1).min(rows));
        self.known = (x0, y0, x1, y1);
        // In cells, a block more on each side: a wall just out of it blocks
        // the blocks next to it.
        let near = (x0.saturating_sub(1) * BLOCK, y0.saturating_sub(1) * BLOCK, (x1 + 1) * BLOCK, (y1 + 1) * BLOCK);
        let mut fill = |y: usize, from: usize, to: usize| {
            let y = y / BLOCK;
            let (a, b) = ((from / BLOCK).saturating_sub(1).max(x0), ((to - 1) / BLOCK + 2).min(x1));
            for y in y.saturating_sub(1).max(y0)..(y + 2).min(y1) {
                if a < b {
                    self.blocked[y * cols + a..y * cols + b].fill(true);
                }
            }
        };
        for s in structures.iter().filter(|s| is_obstacle(s)) {
            s.spans_in(near).for_each(|(y, from, to)| fill(y, from, to));
        }
        water.iter().for_each(|w| (w.1..w.3).step_by(BLOCK).for_each(|y| fill(y, w.0, w.2)));
    }
}

/// The block of those around `here` that is the nearest to a point (map cells) and suits, by
/// its place in the grid.
fn nearest(
    (cols, rows): (usize, usize),
    from: (f32, f32),
    here: (usize, usize),
    suits: impl Fn(usize) -> bool,
) -> Option<(usize, usize)> {
    const NEAR: usize = 8;
    let span = |v: usize, n: usize| v.saturating_sub(NEAR)..(v + NEAR + 1).min(n);
    let blocks = span(here.1, rows).flat_map(|y| span(here.0, cols).map(move |x| (x, y)));
    let middle = |v: usize| (v * BLOCK) as f32 + BLOCK as f32 / 2.0;
    let far = |&(x, y): &(usize, usize)| (middle(x) - from.0).hypot(middle(y) - from.1);
    blocks.filter(|&(x, y)| suits(y * cols + x)).min_by(|a, b| far(a).total_cmp(&far(b)))
}

/// The open blocks next to `(x, y)` on a grid of `size` blocks, sides
/// first, then corners; a corner only if both sides next to it are open (no
/// cutting through a wall's corner).
fn neighbors(
    size: (usize, usize),
    (x, y): (usize, usize),
    blocked: &[bool],
) -> impl Iterator<Item = (usize, usize)> + '_ {
    let (cols, rows) = (size.0 as i64, size.1 as i64);
    let open = move |x: i64, y: i64| x >= 0 && y >= 0 && x < cols && y < rows && !blocked[(y * cols + x) as usize];
    let (x, y) = (x as i64, y as i64);
    const STEPS: [(i64, i64); 8] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    STEPS
        .into_iter()
        .filter(move |&(dx, dy)| open(x + dx, y + dy) && (dx == 0 || dy == 0 || (open(x + dx, y) && open(x, y + dy))))
        .map(move |(dx, dy)| ((x + dx) as usize, (y + dy) as usize))
}

/// Whether enemies go round this structure while it stands: if it is not
/// an enemy heading somewhere, nor a sparrow (scenery, targets, generators).
pub(super) fn blocks_enemies(s: &Structure) -> bool {
    (!s.is_enemy() && !s.is_sparrow()) || s.spawner().is_some()
}

/// Whether enemies go round this structure now.
fn is_obstacle(s: &Structure) -> bool {
    !s.is_broken() && blocks_enemies(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_of_obstacles_waits_its_turn_and_is_not_forgotten() {
        let mut flow = FlowField::new((600, 300));
        let ship = ((100.0, 150.0), None);
        // A wall across, but for a gap at the bottom.
        let wall = [Structure::scenery((300, 0, 312, 240))];
        let beyond = (400.0, 60.0);
        flow.update(ship, 1000, (&[], &[]), 0);
        let straight = flow.next_toward(beyond);
        for tick in 1001..1000 + MIN_INTERVAL {
            flow.update(ship, tick, (&wall, &[]), tick);
            assert_eq!(flow.next_toward(beyond), straight, "tick {tick}");
        }
        flow.update(ship, 1000 + MIN_INTERVAL, (&wall, &[]), 1000 + MIN_INTERVAL);
        let round = flow.next_toward(beyond).expect("a way");
        assert!(round.1 > beyond.1 && Some(round) != straight, "down to the gap: {round:?}");
    }
}
