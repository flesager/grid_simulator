// SPDX-License-Identifier: GPL-3.0-or-later
//! 2D scalar wave propagation, explicit finite differences (leapfrog).
//!
//! Solves `u_tt = c² ∇²u` on a regular grid, in grid units: distances in
//! cells, time in solver steps (the game runs several a tick: see
//! `tuning::WAVE_STEPS_PER_TICK`). Walls are fixed at `u = 0` (perfect reflectors).
//! The outer border is either reflective too, or absorbing: a "sponge"
//! layer damps outgoing waves, and the border cells themselves let what is
//! left pass out (Mur boundary), so the domain behaves as if it were open.

use std::sync::{Mutex, OnceLock};

use rayon::{ThreadPool, ThreadPoolBuilder};

mod open;

pub(crate) use open::Open;

use crate::sources::{Burst, Shape};
use crate::tuning::SOLVER_THREADS;

/// How often the rows that calmed down are looked for, in solver steps.
pub(crate) const CALMS_EVERY: u64 = 90;

/// What is left of a wave when it neither shows nor hurts anything any more: a
/// shot is ten thousand times higher.
const FAINT: f32 = 5e-5;
/// How long after the last shot such faint waves are forgotten, in solver steps
/// (2 s): the front of a wave that has just left is faint too.
const LAST_SHOT_GONE: u64 = 1080;

/// Rows of a field that may not be still: from one to another, exclusive.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stirred {
    from: usize,
    to: usize,
}

impl Stirred {
    pub(crate) const NONE: Self = Self { from: 0, to: 0 };

    pub(crate) fn rows(from: usize, to: usize) -> Self {
        if from < to { Self { from, to } } else { Self::NONE }
    }

    pub(crate) fn is_none(self) -> bool {
        self.from >= self.to
    }

    /// These and those, and what is between them.
    pub(crate) fn with(self, other: Self) -> Self {
        match (self.is_none(), other.is_none()) {
            (true, _) => other,
            (_, true) => self,
            _ => Self { from: self.from.min(other.from), to: self.to.max(other.to) },
        }
    }

    /// So many rows more on each side, in a field that high.
    pub(crate) fn wider(self, by: usize, height: usize) -> Self {
        if self.is_none() { self } else { Self { from: self.from.saturating_sub(by), to: (self.to + by).min(height) } }
    }

    /// Those between two rows: from, to; the same twice if there are none.
    pub(crate) fn within(self, top: usize, bottom: usize) -> (usize, usize) {
        let (from, to) = (self.from.max(top), self.to.min(bottom));
        if from < to { (from, to) } else { (top, top) }
    }

    pub(crate) fn has(self, y: usize) -> bool {
        (self.from..self.to).contains(&y)
    }

    /// In a field that shows what is so many rows further.
    pub(crate) fn moved(self, by: i64, height: usize) -> Self {
        if self.is_none() {
            return self;
        }
        let at = |v: usize| (v as i64 - by).clamp(0, height as i64) as usize;
        Self::rows(at(self.from), at(self.to))
    }

    /// Without the first and the last ones that are `still`.
    pub(crate) fn without(self, still: impl Fn(usize) -> bool) -> Self {
        let Some(from) = (self.from..self.to).find(|&y| !still(y)) else { return Self::NONE };
        let to = (from..self.to).rev().find(|&y| !still(y)).map_or(from, |y| y + 1);
        Self::rows(from, to)
    }
}

/// The rows that one step may stir, on each side of those that are.
const ROWS_A_STEP: usize = 2;

/// Fewest rows worth sharing between threads: fewer cost more to hand out.
const WORTH_SHARING: usize = 16;

/// Threads the solver runs on: GAME_THREADS if set to a number of at least
/// 1, else `SOLVER_THREADS` or the machine's cores, whichever is fewer.
pub fn solver_threads() -> usize {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let asked = std::env::var("GAME_THREADS").ok().and_then(|v| v.parse().ok()).filter(|&n| n >= 1);
    // Tests run side by side: one thread each, unless asked.
    let default = if cfg!(test) { 1 } else { SOLVER_THREADS.min(cores) };
    asked.unwrap_or(default)
}

/// The solver's worker threads, started once; none for a single thread,
/// which then works alone, without the pool's overhead (or if threads
/// cannot start).
pub(crate) fn solver_pool() -> Option<&'static ThreadPool> {
    static POOL: OnceLock<Option<ThreadPool>> = OnceLock::new();
    POOL.get_or_init(|| {
        let threads = solver_threads();
        // Where threads cannot start, the solver works alone.
        (threads > 1)
            .then(|| {
                ThreadPoolBuilder::new().num_threads(threads).thread_name(|i| format!("wave-solver-{i}")).build().ok()
            })
            .flatten()
    })
    .as_ref()
}

/// Has the pool's threads go through the rows of these grids, `width` cells wide, all at once: `each` gets
/// the number of a row, from 0, and that row of each grid. A thread takes one band of rows, and much the
/// same one from step to step: most of them stay in its cache, where handing out rows as they come sends them from
/// one to another.
pub(crate) fn share_rows<const N: usize, T: Send>(
    pool: Option<&ThreadPool>,
    grids: [&mut [T]; N],
    width: usize,
    each: impl Fn(usize, [&mut [T]; N]) + Sync,
) {
    let rows = grids[0].len() / width;
    let run = |from: usize, band: [&mut [T]; N]| {
        let mut band = band.map(|grid| grid.chunks_exact_mut(width));
        for k in from..from + band[0].len() {
            each(k, band.each_mut().map(|rows| rows.next().expect("as many rows in each")));
        }
    };
    let Some(pool) = pool.filter(|_| rows >= WORTH_SHARING) else { return run(0, grids) };
    let long = rows.div_ceil(pool.current_num_threads());
    let mut grids = grids.map(|grid| grid.chunks_mut(long * width));
    let bands: Vec<_> = (0..rows.div_ceil(long))
        .map(|_| Mutex::new(Some(grids.each_mut().map(|bands| bands.next().expect("as many rows in each")))))
        .collect();
    pool.broadcast(|thread| {
        let band = bands.get(thread.index()).and_then(|band| band.lock().ok()?.take());
        if let Some(band) = band {
            run(thread.index() * long, band);
        }
    });
}

/// Fills an image, or any grid `width` wide, on the solver's threads: `each` gets the number of a row, from 0,
/// and that row.
pub fn fill_rows<T: Send>(grid: &mut [T], width: usize, each: impl Fn(usize, &mut [T]) + Sync) {
    assert!(width > 0 && grid.len().is_multiple_of(width), "{} cells are no rows of {width}", grid.len());
    share_rows(solver_pool(), [grid], width, |y, [row]| each(y, row));
}

/// Wave speed in cells per solver step. The scheme is stable (CFL condition) for
/// speeds up to 1/√2 in 2D; staying well below keeps dispersion low.
pub const SPEED: f32 = 0.5;
const C2: f32 = SPEED * SPEED;

/// Shortest wavelength the grid resolves cleanly. Below ~8 cells per
/// wavelength the wave visibly breaks up.
pub const MIN_WAVELENGTH: f32 = 8.0;
/// Period of `MIN_WAVELENGTH`, in solver steps: the fastest oscillation allowed.
pub const MIN_PERIOD: f32 = MIN_WAVELENGTH / SPEED;

/// Default absorbing layer: thickness along each edge in cells, and
/// velocity damping per solver step at its outermost cell. See `set_sponge`.
const DEFAULT_SPONGE_WIDTH: usize = 24;
const DEFAULT_SPONGE_DAMPING: f32 = 0.12;
/// Mur's first-order absorbing boundary: a border cell takes the value its
/// inner neighbor had, moved outward by one cell at the wave speed. Exact
/// for waves leaving straight out, whatever their wavelength.
const MUR: f32 = (SPEED - 1.0) / (SPEED + 1.0);

/// Share of its value an absorbing wall cell keeps at each step: a room
/// whose walls all absorb would otherwise stay at whatever level the waves
/// left it, since such walls follow the level around them.
const SURFACE_LEAK: f32 = 0.999;

/// A wall cell that lets part of the waves out instead of reflecting them
/// all: as if open ground went on behind it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SurfaceCell {
    /// The wall cell.
    pub(crate) at: (usize, usize),
    /// The open cell next to it that it takes its value from.
    pub(crate) open: (usize, usize),
    /// Its share, when the wall cell has several open neighbors: they add
    /// up to 1.
    pub(crate) share: f32,
    /// What it sends back: see `surface_factor`.
    pub(crate) factor: f32,
}

/// The `factor` of a surface that sends back `echo` of a wave's height, 0
/// to 1. Mur's condition (see `MUR`), for a surface that moves less easily
/// than open ground: it lets out `ease` times what open ground would, and
/// sends back (1 − ease) / (1 + ease) of a wave's height.
pub(crate) fn surface_factor(echo: f32) -> f32 {
    assert!((0.0..=1.0).contains(&echo), "echo {echo} must be 0 to 1");
    let ease = (1.0 - echo) / (1.0 + echo);
    (ease * SPEED - 1.0) / (ease * SPEED + 1.0)
}

/// A region of attention: only there do waves live. Inside `inner`,
/// nothing changes. Around it, a ramp damps the waves more and more, up to
/// `edge_damping` at its outer edge, so they fade out before reaching it.
/// Beyond the ramp, cells are not computed at all: the cost of a step
/// depends on the window, not on the field. A side with no ramp (0)
/// extends `inner` to the field's border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Window {
    /// Field cells left undamped: (left, top, right, bottom), exclusive.
    pub(crate) inner: (usize, usize, usize, usize),
    /// Thickness of the ramp on each side, in cells: left, top, right,
    /// bottom.
    pub(crate) ramp: [usize; 4],
    /// Velocity damping per solver step at the ramp's outer edge, 0 to 1.
    pub(crate) edge_damping: f32,
}

impl Window {
    /// Cells computed: `inner` and its ramp, within the field's interior
    /// (left, top, right, bottom), exclusive.
    fn active(&self, width: usize, height: usize) -> (usize, usize, usize, usize) {
        let (x0, y0, x1, y1) = self.inner;
        let [rl, rt, rr, rb] = self.ramp;
        let left = if rl == 0 { 1 } else { x0.saturating_sub(rl).max(1) };
        let top = if rt == 0 { 1 } else { y0.saturating_sub(rt).max(1) };
        let right = if rr == 0 { width - 1 } else { (x1 + rr).min(width - 1) };
        let bottom = if rb == 0 { height - 1 } else { (y1 + rb).min(height - 1) };
        (left, top, right, bottom)
    }

    /// Damping the ramp adds along one axis, for each position `0..len`:
    /// 0 inside `lo..hi`, rising as the square of the depth into the ramp
    /// (`before` cells thick below `lo`, `after` above `hi`). A cell's
    /// damping is the larger of its column's and its row's.
    fn ramp_along(&self, len: usize, (lo, hi): (usize, usize), (before, after): (usize, usize)) -> Vec<f32> {
        (0..len)
            .map(|v| {
                let depth = if v < lo && before > 0 {
                    (lo - v) as f32 / before as f32
                } else if v >= hi && after > 0 {
                    (v + 1 - hi) as f32 / after as f32
                } else {
                    0.0
                };
                let t = depth.min(1.0);
                self.edge_damping * t * t
            })
            .collect()
    }
}

/// Calls `f` for each cell of rectangle `old` that is not in `new` (both
/// (left, top, right, bottom), exclusive).
pub(crate) fn left_behind(
    old: (usize, usize, usize, usize),
    new: (usize, usize, usize, usize),
    mut f: impl FnMut(usize, usize),
) {
    let (x0, y0, x1, y1) = old;
    let (nx0, ny0, nx1, ny1) = new;
    for y in y0..y1 {
        if y >= ny0 && y < ny1 {
            // A row both cover: only the strips on either side of `new`.
            (x0..x1.min(nx0)).chain(x0.max(nx1)..x1).for_each(|x| f(x, y));
        } else {
            (x0..x1).for_each(|x| f(x, y));
        }
    }
}

/// Moves the content of `cells` (`size` cells, all 0 outside rectangle
/// `old`) as when what it shows moves `by` cells further (right, down):
/// what falls in rectangle `new` is kept, the rest is 0. In place: no
/// allocation, so that a move stays short. Rectangles are (left, top,
/// right, bottom), exclusive.
pub(crate) fn carry_over(
    cells: &mut [f32],
    size: (usize, usize),
    by: (i64, i64),
    old: (usize, usize, usize, usize),
    new: (usize, usize, usize, usize),
) {
    let shared = |old: (usize, usize), new: (usize, usize), by: i64| {
        let (lo, hi) = ((old.0 as i64 - by).max(new.0 as i64), (old.1 as i64 - by).min(new.1 as i64));
        (lo as usize, hi.max(lo) as usize)
    };
    let (x0, x1) = shared((old.0, old.2), (new.0, new.2), by.0);
    let (y0, y1) = shared((old.1, old.3), (new.1, new.3), by.1);
    let mut move_row = |y: usize| {
        let from = (y as i64 + by.1) as usize * size.0 + (x0 as i64 + by.0) as usize;
        cells.copy_within(from..from + (x1 - x0), y * size.0 + x0);
    };
    if x1 > x0 {
        // Each row before the one that overwrites it.
        if by.1 >= 0 { (y0..y1).for_each(&mut move_row) } else { (y0..y1).rev().for_each(&mut move_row) }
    }
    left_behind(old, (x0, y0, x1, y1), |x, y| cells[y * size.0 + x] = 0.0);
}

/// Ground where waves go slower than elsewhere, as ice: it bends them.
///
/// The field then solves `u_tt = ∇·(c² ∇u)`: what leaves a cell gets into the next one, whatever
/// the ground and however it changes. With `c² ∇²u`, ice that came under a wave would leave it a
/// push that nothing takes back, and the whole field would swell.
#[derive(Clone, Default)]
struct Slow {
    /// For each cell, its wave speed squared, as a share of `C2`, less 1: 0 on
    /// open ground. Empty as long as there is none.
    lag: Vec<f32>,
    /// For each row, the cells out of which there is none (from, to, exclusive).
    reach: Vec<(usize, usize)>,
}

impl Slow {
    fn is_none(&self) -> bool {
        self.lag.is_empty()
    }

    /// The cells of row `y`, among these (from, to, exclusive), that are slow ground or touch
    /// some.
    fn near(&self, y: usize, (left, right): (usize, usize)) -> Option<(usize, usize)> {
        if self.is_none() {
            return None;
        }
        let rows = [y - 1, y, y + 1].map(|y| self.reach[y]).into_iter().filter(|r| r.0 < r.1);
        let (from, to) = rows.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))?;
        let (from, to) = (from.saturating_sub(1).max(left), (to + 1).min(right));
        (from < to).then_some((from, to))
    }
}

pub struct WaveField {
    width: usize,
    height: usize,
    /// Displacement at the current tick.
    u: Vec<f32>,
    /// Displacement at the previous tick; overwritten in place with the
    /// next tick during `step()`, then swapped with `u`.
    prev: Vec<f32>,
    wall: Vec<bool>,
    open: Open,
    damping: Vec<f32>,
    sponge_width: usize,
    sponge_damping: f32,
    /// Bursts in flight, with the tick they were fired at.
    bursts: Vec<(u64, Burst)>,
    /// Where waves live, if not everywhere, and the ramp's damping per
    /// column and per row (see `Window::ramp_along`).
    window: Option<Window>,
    ramp_columns: Vec<f32>,
    ramp_rows: Vec<f32>,
    absorbing_edges: bool,
    /// The walls' cells that absorb (see `add_surface`).
    surface: Vec<SurfaceCell>,
    /// The ground where waves are slow (see `slow_row`).
    slow: Slow,
    /// Which edges have an absorbing layer: left, top, right, bottom. All
    /// do, unless the field is a part of a larger one (see `relocate`).
    layers: [bool; 4],
    tick: u64,
    /// The rows that may hold a wave, now or a step before (from, to, exclusive):
    /// still water is not computed. See `Stirred`.
    stirred: Stirred,
    /// A row where nothing is higher than this is still water again.
    faint: f32,
    /// The step of the last shot.
    fired: u64,
}

impl WaveField {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width >= 3 && height >= 3, "field must be at least 3x3");
        let n = width * height;
        let mut field = Self {
            width,
            height,
            u: vec![0.0; n],
            prev: vec![0.0; n],
            wall: vec![false; n],
            open: Open::new(width, height),
            damping: vec![0.0; n],
            sponge_width: DEFAULT_SPONGE_WIDTH,
            sponge_damping: DEFAULT_SPONGE_DAMPING,
            bursts: Vec::new(),
            window: None,
            ramp_columns: Vec::new(),
            ramp_rows: Vec::new(),
            absorbing_edges: true,
            surface: Vec::new(),
            slow: Slow::default(),
            layers: [true; 4],
            tick: 0,
            stirred: Stirred::NONE,
            faint: FAINT,
            fired: 0,
        };
        field.rebuild_damping();
        field
    }

    /// The same field at rest: its walls, damping and window, no waves. Its
    /// bursts are there, silent: a point source holds its cell still.
    pub(crate) fn at_rest(&self) -> Self {
        let still = || vec![0.0; self.u.len()];
        Self {
            u: still(),
            prev: still(),
            wall: self.wall.clone(),
            open: self.open.clone(),
            damping: self.damping.clone(),
            bursts: self.bursts.iter().map(|&(t, b)| (t, Burst { amplitude: 0.0, ..b })).collect(),
            ramp_columns: self.ramp_columns.clone(),
            ramp_rows: self.ramp_rows.clone(),
            surface: self.surface.clone(),
            slow: self.slow.clone(),
            stirred: Stirred::NONE,
            ..*self
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Solver steps taken so far (the game runs several a tick: see
    /// `WAVE_STEPS_PER_TICK`).
    pub fn steps(&self) -> u64 {
        self.tick
    }

    pub fn values(&self) -> &[f32] {
        &self.u
    }

    /// Forgets nothing of a wave, however faint.
    #[cfg(test)]
    pub(crate) fn keep_faint(&mut self) {
        self.faint = 0.0;
    }

    /// Has the inside of the rock computed at the next step, as the rest.
    #[cfg(test)]
    pub(crate) fn compute_all(&mut self) {
        self.open = Open::all(self.width, self.height);
    }

    /// Has every row computed at the next step.
    #[cfg(test)]
    pub(crate) fn stir_all(&mut self) {
        self.stirred = Stirred::rows(0, self.height);
    }

    /// The rows out of which it is still water for so many steps more, the sources there are at work.
    pub(crate) fn stirred_in(&self, steps: usize) -> Stirred {
        let sources = self.bursts().filter(|b| b.amplitude != 0.0).map(|b| b.rows());
        let all = sources.fold(self.stirred, |all, (from, to)| all.with(Stirred::rows(from, to)));
        all.wider(steps * ROWS_A_STEP, self.height)
    }

    /// The rows out of which it is still water.
    pub(crate) fn stirred(&self) -> Stirred {
        self.stirred
    }

    pub fn walls(&self) -> &[bool] {
        &self.wall
    }

    /// Fires a burst from now on. It drives its cell until it ends, then
    /// is dropped.
    pub fn fire(&mut self, burst: Burst) {
        self.index(burst.x, burst.y); // bounds check
        self.bursts.push((self.tick, burst));
        self.fired = self.tick;
    }

    /// Bursts still being emitted.
    pub fn bursts(&self) -> impl Iterator<Item = &Burst> {
        self.bursts.iter().map(|(_, b)| b)
    }

    pub fn absorbing_edges(&self) -> bool {
        self.absorbing_edges
    }

    pub fn set_absorbing_edges(&mut self, on: bool) {
        self.absorbing_edges = on;
        self.rebuild_damping();
        if !on {
            self.clear_border();
        }
    }

    /// Shapes the absorbing layer: `width` cells along each edge, with
    /// velocity damping rising to `damping` per solver step at the border. A thick,
    /// gentle layer reflects less, long wavelengths especially, but waves
    /// inside it are damped and distorted: keep gameplay out of it.
    pub fn set_sponge(&mut self, width: usize, damping: f32) {
        self.sponge_width = width;
        self.sponge_damping = damping;
        self.rebuild_damping();
    }

    /// Thickness of the absorbing layer, in cells.
    pub fn sponge_width(&self) -> usize {
        self.sponge_width
    }

    /// Velocity damping per solver step at the absorbing layer's outer edge.
    pub fn sponge_damping(&self) -> f32 {
        self.sponge_damping
    }

    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        self.wall[self.index(x, y)]
    }

    /// Limits waves to a window (see `Window`), or lifts the limit. Cells
    /// the window leaves are set to rest, so nothing lingers there, and the
    /// bursts under way there are dropped.
    pub(crate) fn set_window(&mut self, window: Option<Window>) {
        let w = self.width;
        let old = self.live_cells();
        self.window = window;
        let new = self.live_cells();
        let (u, prev) = (&mut self.u, &mut self.prev);
        left_behind(old, new, |x, y| {
            u[y * w + x] = 0.0;
            prev[y * w + x] = 0.0;
        });
        self.build_ramps();
        self.drop_bursts_left_behind((0, 0));
    }

    /// Checks the window and works out its ramps' damping.
    fn build_ramps(&mut self) {
        let Some(win) = self.window else { return };
        let (w, h) = (self.width, self.height);
        let (x0, y0, x1, y1) = win.inner;
        assert!(x0 < x1 && y0 < y1 && x1 <= w && y1 <= h, "window {:?} does not fit the field", win.inner);
        assert!((0.0..=1.0).contains(&win.edge_damping), "edge damping {} must be 0 to 1", win.edge_damping);
        let [rl, rt, rr, rb] = win.ramp;
        self.ramp_columns = win.ramp_along(w, (x0, x1), (rl, rr));
        self.ramp_rows = win.ramp_along(h, (y0, y1), (rt, rb));
    }

    /// Makes this field show another part of a larger one, `by` cells
    /// further (right, down): waves and bursts still in it are carried
    /// over, the rest starts at rest. All walls go, and the damping too but
    /// for the absorbing layer, on the edges in `layers` only (left, top,
    /// right, bottom). Waves then live in `window`.
    pub(crate) fn relocate(&mut self, by: (i64, i64), layers: [bool; 4], window: Option<Window>) {
        let (old, size) = (self.live_cells(), (self.width, self.height));
        self.window = window;
        self.build_ramps();
        let new = self.live_cells();
        carry_over(&mut self.u, size, by, old, new);
        carry_over(&mut self.prev, size, by, old, new);
        self.stirred = self.stirred.moved(by.1, self.height);
        self.wall.fill(false);
        self.open.forget(self.width);
        self.surface.clear();
        self.slow = Slow::default();
        self.layers = layers;
        self.rebuild_damping();
        self.drop_bursts_left_behind(by);
    }

    /// Drops the bursts out of the live cells, once they are moved by `by`
    /// (see `relocate`): otherwise one left behind would start again if the
    /// window came back in time, and depend on what is kept in memory.
    fn drop_bursts_left_behind(&mut self, by: (i64, i64)) {
        let (x0, y0, x1, y1) = self.live_cells();
        self.bursts.retain_mut(|(_, b)| {
            let (x, y) = (b.x as i64 - by.0, b.y as i64 - by.1);
            let live = (x0 as i64..x1 as i64).contains(&x) && (y0 as i64..y1 as i64).contains(&y);
            if live {
                (b.x, b.y) = (x as usize, y as usize);
            }
            live
        });
    }

    /// Cells a step computes: the window's, or the whole interior (left,
    /// top, right, bottom), exclusive.
    pub(crate) fn active_cells(&self) -> (usize, usize, usize, usize) {
        let (w, h) = (self.width, self.height);
        self.window.map_or((1, 1, w - 1, h - 1), |win| win.active(w, h))
    }

    /// Cells that can carry waves: the active cells, plus the field's
    /// border where they reach it (the boundary condition sets those).
    pub(crate) fn live_cells(&self) -> (usize, usize, usize, usize) {
        let (w, h) = (self.width, self.height);
        let (x0, y0, x1, y1) = self.active_cells();
        (
            if x0 <= 1 { 0 } else { x0 },
            if y0 <= 1 { 0 } else { y0 },
            if x1 + 1 >= w { w } else { x1 },
            if y1 + 1 >= h { h } else { y1 },
        )
    }

    /// Velocity damping per solver step at a cell: the share of its motion it
    /// loses each tick, turning wave energy into nothing (absorption). For
    /// surfaces that absorb, such as a structure's skin. It replaces the
    /// absorbing layer's damping at that cell, and `set_sponge` or
    /// `set_absorbing_edges` reset it all.
    pub fn set_damping(&mut self, x: usize, y: usize, damping: f32) {
        assert!(damping.is_finite(), "damping {damping} at ({x}, {y}) is not a number");
        let i = self.index(x, y);
        self.damping[i] = damping.clamp(0.0, 1.0);
    }

    /// Damping of a cell (see `set_damping`), for tests.
    #[cfg(test)]
    pub(crate) fn damping(&self, x: usize, y: usize) -> f32 {
        self.damping[self.index(x, y)]
    }

    /// How much the wave rises from a cell to the next along (`dx`, `dy`), a
    /// unit step along an axis, at the instant `velocity` is measured at
    /// (halfway between the last two steps).
    pub(crate) fn slope(&self, x: usize, y: usize, (dx, dy): (usize, usize)) -> f32 {
        let i = y * self.width + x;
        let step = dy * self.width + dx;
        if i < step || i + step >= self.u.len() {
            return 0.0;
        }
        let (after, before) = (i + step, i - step);
        (self.u[after] - self.u[before] + self.prev[after] - self.prev[before]) / 4.0
    }

    /// How fast a cell moves: its change over the last solver step.
    pub fn velocity(&self, x: usize, y: usize) -> f32 {
        let i = self.index(x, y);
        self.u[i] - self.prev[i]
    }

    pub fn set_wall(&mut self, x: usize, y: usize, wall: bool) {
        let i = self.index(x, y);
        self.wall[i] = wall;
        if !wall {
            self.open.opened(y, (x, x + 1));
        }
        self.u[i] = 0.0;
        self.prev[i] = 0.0;
    }

    /// Makes these wall cells absorb (see `SurfaceCell`), as long as they
    /// are walls. `relocate` forgets them, like the walls.
    pub(crate) fn add_surface(&mut self, cells: impl IntoIterator<Item = SurfaceCell>) {
        self.surface.extend(cells);
    }

    /// Makes the cells `x0..x1` of row `y` walls or not, leaving their
    /// values: 0 for most walls, but not for those that absorb.
    pub(crate) fn mark_wall_row(&mut self, y: usize, (x0, x1): (usize, usize), wall: bool) {
        assert!(x0 <= x1 && x1 <= self.width && y < self.height, "row {y}, {x0} to {x1}: out of bounds");
        self.wall[y * self.width + x0..y * self.width + x1].fill(wall);
        if !wall {
            self.open.opened(y, (x0, x1));
        }
    }

    /// Has waves go at this share of their speed in the cells `x0..x1` of row `y`: 1 as on
    /// open ground, less in ice. `relocate` forgets it, like the walls.
    pub(crate) fn slow_row(&mut self, y: usize, (x0, x1): (usize, usize), speed: f32) {
        assert!(x0 <= x1 && x1 <= self.width && y < self.height, "row {y}, {x0} to {x1}: out of bounds");
        // Faster than open ground, the scheme would not be stable.
        assert!((0.0..=1.0).contains(&speed), "speed {speed} must be 0 to 1");
        if self.slow.is_none() {
            if speed == 1.0 {
                return;
            }
            self.slow = Slow { lag: vec![0.0; self.width * self.height], reach: vec![(0, 0); self.height] };
        }
        let row = y * self.width;
        self.slow.lag[row + x0..row + x1].fill(speed * speed - 1.0);
        let (from, to) = self.slow.reach[y];
        let (from, to) = if from == to { (x0, x1) } else { (from.min(x0), to.max(x1)) };
        let lag = &self.slow.lag[row..row + self.width];
        let first = (from..to).find(|&x| lag[x] != 0.0);
        self.slow.reach[y] = first.map_or((0, 0), |a| (a, (a..to).rev().find(|&x| lag[x] != 0.0).unwrap_or(a) + 1));
    }

    /// For how many solver steps nothing was fired.
    pub(crate) fn quiet_for(&self) -> u64 {
        self.tick - self.fired
    }

    /// Whether the last shot left a while ago (see `LAST_SHOT_GONE`).
    pub(crate) fn is_long_after_shots(&self) -> bool {
        self.bursts.is_empty() && self.tick > self.fired + LAST_SHOT_GONE
    }

    /// The highest wave in the cells `x0..x1` of row `y`.
    pub(crate) fn highest_in_row(&self, y: usize, (x0, x1): (usize, usize)) -> f32 {
        if !self.stirred.has(y) {
            return 0.0;
        }
        self.u[y * self.width + x0..y * self.width + x1].iter().fold(0.0, |most, v| v.abs().max(most))
    }

    /// Takes the waves down to this share of their height in the cells `x0..x1` of
    /// row `y`.
    pub(crate) fn calm_row(&mut self, y: usize, (x0, x1): (usize, usize), share: f32) {
        if self.stirred.has(y) {
            let cells = y * self.width + x0..y * self.width + x1;
            self.u[cells.clone()].iter_mut().chain(&mut self.prev[cells]).for_each(|v| *v *= share);
        }
    }

    /// The cells `x0..x1` of row `y`, now and a step before: to change how fast they move.
    pub(crate) fn states_of_row(&mut self, y: usize, (x0, x1): (usize, usize)) -> [&mut [f32]; 2] {
        let cells = y * self.width + x0..y * self.width + x1;
        [&mut self.u[cells.clone()], &mut self.prev[cells]]
    }

    /// The same, to look at.
    pub(crate) fn row(&self, y: usize, (x0, x1): (usize, usize)) -> [&[f32]; 2] {
        let cells = y * self.width + x0..y * self.width + x1;
        [&self.u[cells.clone()], &self.prev[cells]]
    }

    /// `set_wall` for the cells `x0..x1` of row `y`.
    pub(crate) fn set_wall_row(&mut self, y: usize, (x0, x1): (usize, usize), wall: bool) {
        self.mark_wall_row(y, (x0, x1), wall);
        let cells = y * self.width + x0..y * self.width + x1;
        self.u[cells.clone()].fill(0.0);
        self.prev[cells].fill(0.0);
    }

    /// Adds a Gaussian bump at rest (zero initial velocity), which splits
    /// into an expanding ring. For tests of the solver itself.
    #[cfg(test)]
    pub(crate) fn add_pulse(&mut self, cx: f32, cy: f32, amplitude: f32, radius: f32) {
        let reach = (radius * 3.0).ceil() as i64;
        let (ix, iy) = (cx.round() as i64, cy.round() as i64);
        for y in (iy - reach).max(1)..=(iy + reach).min(self.height as i64 - 2) {
            for x in (ix - reach).max(1)..=(ix + reach).min(self.width as i64 - 2) {
                let i = y as usize * self.width + x as usize;
                if self.wall[i] {
                    continue;
                }
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let g = amplitude * (-(dx * dx + dy * dy) / (radius * radius)).exp();
                self.u[i] += g;
                self.prev[i] += g;
            }
        }
        let rows = ((iy - reach).max(0) as usize, (iy + reach + 1).min(self.height as i64) as usize);
        self.stirred = self.stirred.with(Stirred::rows(rows.0, rows.1));
    }

    /// Advances the simulation by one tick.
    pub fn step(&mut self) {
        self.step_with(solver_pool());
    }

    /// One tick, its rows computed on `pool`'s threads, or all on this
    /// thread without one. Each cell's next value depends only on the
    /// current and previous ticks, so the rows are independent and the
    /// result is the same, bit for bit, either way.
    fn step_with(&mut self, pool: Option<&ThreadPool>) {
        let w = self.width;
        if self.open.is_stale() {
            let wall = &self.wall;
            self.open.refresh(w, |x, y| wall[y * w + x]);
        }
        let open = &self.open;
        let (u, wall, damping, slow) = (&self.u, &self.wall, &self.damping, &self.slow);
        let (ramp_columns, ramp_rows, windowed) = (&self.ramp_columns, &self.ramp_rows, self.window.is_some());
        // Border rows and columns are not updated here: they stay 0
        // (reflective edge) unless the absorbing boundary below sets them.
        // Outside the window, if any, nothing is computed.
        let (left, top, right, bottom) = self.active_cells();
        // Nor still water: a cell at rest among cells at rest stays so.
        let near = self.stirred.wider(1, self.height);
        let (top, bottom) = near.within(top, bottom);
        // Next tick of cells `left..right` of row `y`, written over their
        // previous tick in `row`. The hot loop: it walks the row and its
        // neighbors side by side, so the compiler drops bounds checks and
        // can vectorize; a wall cell keeps its value (always 0). In a
        // window, a cell's damping is the larger of its own and the ramp's.
        let next_run = |y: usize, row: &mut [f32], (left, right): (usize, usize)| {
            let at = |dy: usize, dx: usize| &u[(y + dy - 1) * w + left + dx - 1..(y + dy - 1) * w + right + dx - 1];
            let (up, down, west, east, here) = (at(0, 1), at(2, 1), at(1, 0), at(1, 2), at(1, 1));
            let (walls, damp) = (&wall[y * w + left..y * w + right], &damping[y * w + left..y * w + right]);
            let cells = row[left..right].iter_mut().zip(here).zip(up.iter().zip(down)).zip(west.iter().zip(east));
            let cells = cells.zip(walls.iter().zip(damp));
            if windowed {
                let row_ramp = ramp_rows[y];
                for (((((cell, &h), (&n, &s)), (&wst, &e)), (&is_wall, &d)), &column_ramp) in
                    cells.zip(&ramp_columns[left..right])
                {
                    let d = d.max(column_ramp.max(row_ramp));
                    let laplacian = wst + e + n + s - 4.0 * h;
                    let next = h + (h - *cell) * (1.0 - d) + C2 * laplacian;
                    *cell = if is_wall { *cell } else { next };
                }
            } else {
                for ((((cell, &h), (&n, &s)), (&wst, &e)), (&is_wall, &d)) in cells {
                    let laplacian = wst + e + n + s - 4.0 * h;
                    let next = h + (h - *cell) * (1.0 - d) + C2 * laplacian;
                    *cell = if is_wall { *cell } else { next };
                }
            }
        };
        let next_row = |y: usize, row: &mut [f32]| {
            open.runs(y, (left, right)).for_each(|run| next_run(y, row, run));
            // Then what waves lag in ice, over its cells and those that touch it only: open ground
            // costs nothing more.
            let Some((from, to)) = slow.near(y, (left, right)) else { return };
            let long = to - from;
            // The cells above, below, before, after, and these.
            let starts = [(y - 1) * w + from, (y + 1) * w + from, y * w + from - 1, y * w + from + 1, y * w + from];
            let [un, us, uw, ue, uh] = starts.map(|i| &u[i..i + long]);
            let [ln, ls, lw, le, lh] = starts.map(|i| &slow.lag[i..i + long]);
            let walls = &wall[y * w + from..y * w + to];
            for (k, cell) in row[from..to].iter_mut().enumerate() {
                let (h, l) = (uh[k], lh[k]);
                let through = (ln[k] + l) * (un[k] - h)
                    + (ls[k] + l) * (us[k] - h)
                    + (lw[k] + l) * (uw[k] - h)
                    + (le[k] + l) * (ue[k] - h);
                *cell += if walls[k] { 0.0 } else { 0.5 * C2 * through };
            }
        };
        let rows = &mut self.prev[top * w..bottom * w];
        share_rows(pool, [rows], w, |k, [row]| next_row(k + top, row));
        if !self.stirred.is_none() {
            if self.absorbing_edges {
                self.absorb_at_border();
            }
            self.absorb_at_surface();
        }
        // A wave went a row further, and into the wall behind it.
        self.stirred = self.stirred.wider(ROWS_A_STEP, self.height);
        std::mem::swap(&mut self.u, &mut self.prev);
        self.tick += 1;

        let tick = self.tick;
        // Sources drive only computed cells: outside the window, a value
        // would neither move nor be cleared.
        let area = self.active_cells();
        let (left, top, right, bottom) = area;
        let (u, wall) = (&mut self.u, &self.wall);
        let (stirred, height) = (&mut self.stirred, self.height);
        self.bursts.retain(|&(start, b)| {
            let age = tick - start;
            if b.amplitude != 0.0 {
                let (from, to) = b.rows();
                *stirred = stirred.with(Stirred::rows(from, to.min(height)));
            }
            let inside = (left..right).contains(&b.x) && (top..bottom).contains(&b.y);
            match b.shape {
                Shape::Beam { .. } => b.drive_beam(u, wall, w, area, age),
                Shape::Point if inside && !wall[b.y * w + b.x] => u[b.y * w + b.x] = b.signal(age), // hard source
                Shape::Point => {}
            }
            age < b.lifetime()
        });
        if tick.is_multiple_of(CALMS_EVERY) {
            self.settle();
        }
    }

    /// Forgets the rows, from the first and from the last, where nothing worth
    /// computing is left: they are at rest from now on.
    fn settle(&mut self) {
        let (w, faint) = (self.width, if self.is_long_after_shots() { self.faint } else { 0.0 });
        let still = |y: usize| {
            let row = y * w..(y + 1) * w;
            self.u[row.clone()].iter().chain(&self.prev[row]).all(|&v| v.abs() <= faint)
        };
        let left = self.stirred.without(still);
        for y in (self.stirred.from..self.stirred.to).filter(|&y| !left.has(y)) {
            self.u[y * w..(y + 1) * w].fill(0.0);
            self.prev[y * w..(y + 1) * w].fill(0.0);
        }
        self.stirred = left;
    }

    /// Discrete wave energy (kinetic + potential). The potential term pairs
    /// the gradients of two consecutive ticks: that is the quantity leapfrog
    /// conserves exactly when there is no damping and no source.
    pub fn energy(&self) -> f32 {
        let w = self.width;
        let mut e = 0.0;
        for y in 0..self.height - 1 {
            for x in 0..w - 1 {
                let i = y * w + x;
                let (u, p) = (&self.u, &self.prev);
                let v = u[i] - p[i];
                let grad_u = (u[i + 1] - u[i], u[i + w] - u[i]);
                let grad_p = (p[i + 1] - p[i], p[i + w] - p[i]);
                e += v * v + C2 * (grad_u.0 * grad_p.0 + grad_u.1 * grad_p.1);
            }
        }
        e
    }

    /// Sets the border cells of the next tick (being built in `prev`) with
    /// Mur's condition. Corners stay 0.
    fn absorb_at_border(&mut self) {
        let (w, h) = (self.width, self.height);
        // Only where waves live: the border next to the window's cells.
        let (lx0, ly0, lx1, ly1) = self.live_cells();
        let (u, next, wall) = (&self.u, &mut self.prev, &self.wall);
        let mut absorb = |border: usize, inner: usize| {
            if !wall[border] {
                next[border] = u[inner] + MUR * (next[inner] - u[border]);
            }
        };
        // Top and bottom rows, then left and right columns, each only if
        // the live cells reach that side.
        let (xs, ys) = (lx0.max(1)..lx1.min(w - 1), ly0.max(1)..ly1.min(h - 1));
        for x in xs.clone() {
            if ly0 == 0 {
                absorb(x, w + x);
            }
            if ly1 == h {
                absorb((h - 1) * w + x, (h - 2) * w + x);
            }
        }
        for y in ys {
            if lx0 == 0 {
                absorb(y * w, y * w + 1);
            }
            if lx1 == w {
                absorb(y * w + w - 1, y * w + w - 2);
            }
        }
    }

    /// Sets the absorbing wall cells of the next tick (being built in
    /// `prev`). One cell thick, they work alike on every wavelength.
    fn absorb_at_surface(&mut self) {
        let (left, top, right, bottom) = self.active_cells();
        let live = |(x, y): (usize, usize)| (left..right).contains(&x) && (top..bottom).contains(&y);
        let (u, next, wall, w) = (&self.u, &mut self.prev, &self.wall, self.width);
        // Cells with several open neighbors come in a row: their first
        // entry replaces the old value, the next ones add to it.
        let mut last = None;
        for s in self.surface.iter().filter(|s| live(s.at) && live(s.open)) {
            let (cell, open) = (s.at.1 * w + s.at.0, s.open.1 * w + s.open.0);
            if !wall[cell] {
                continue;
            }
            let value = SURFACE_LEAK * s.share * (u[open] + s.factor * (next[open] - u[cell]));
            next[cell] = if last == Some(cell) { next[cell] + value } else { value };
            last = Some(cell);
        }
    }

    /// Zeroes the outer border, as the reflective boundary requires.
    fn clear_border(&mut self) {
        let (w, h) = (self.width, self.height);
        for i in (0..w).chain((h - 1) * w..h * w).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])) {
            self.u[i] = 0.0;
            self.prev[i] = 0.0;
        }
    }

    /// Back to the absorbing layer alone, on the edges that have one.
    fn rebuild_damping(&mut self) {
        self.damping.fill(0.0);
        if !self.absorbing_edges {
            return;
        }
        let (w, h, width) = (self.width, self.height, self.sponge_width);
        // Distance to the nearest edge that has a layer, along one axis.
        let distance = |v: usize, len: usize, (before, after): (bool, bool)| {
            let low = if before { v } else { usize::MAX };
            low.min(if after { len - 1 - v } else { usize::MAX })
        };
        let [left, top, right, bottom] = self.layers;
        let columns: Vec<usize> = (0..w).map(|x| distance(x, w, (left, right))).collect();
        for (y, row) in self.damping.chunks_mut(w).enumerate() {
            let from_rows = distance(y, h, (top, bottom));
            // A row out of reach of the top and bottom layers only has the
            // left and right ones.
            let reach = if from_rows < width { w } else { width.min(w) };
            for x in (0..reach).chain(w - reach..w) {
                let edge_dist = columns[x].min(from_rows);
                if edge_dist < width {
                    // Quadratic ramp: gentle at the inner side so waves
                    // enter the sponge without reflecting off it.
                    let t = (width - edge_dist) as f32 / width as f32;
                    row[x] = self.sponge_damping * t * t;
                }
            }
        }
    }

    fn index(&self, x: usize, y: usize) -> usize {
        assert!(x < self.width && y < self.height, "cell ({x}, {y}) out of bounds");
        y * self.width + x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_shared_once_each_and_side_by_side() {
        let pool = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        for rows in [0, 1, 15, 16, 17, 101] {
            let (mut a, mut b) = (vec![0; rows * 3], vec![0; rows * 3]);
            share_rows(Some(&pool), [&mut a, &mut b], 3, |k, [a, b]| {
                a.iter_mut().for_each(|v| *v += k + 1);
                b.iter_mut().for_each(|v| *v += 2 * (k + 1));
            });
            let numbers: Vec<usize> = (0..rows * 3).map(|i| i / 3 + 1).collect();
            assert_eq!(a, numbers, "{rows} rows");
            assert!(b.iter().zip(&a).all(|(b, a)| *b == 2 * a), "{rows} rows");
        }
    }

    #[test]
    fn threads_change_nothing_but_speed() {
        // The same shots on the same walls, stepped on one thread and on a
        // pool of several: identical, bit for bit.
        let setup = || {
            let mut f = WaveField::new(150, 120);
            for y in 30..90 {
                f.set_wall(80, y, true);
            }
            f.fire(Burst::beam(40, 60, 16.0, (1.0, 0.3), 8.0));
            f.fire(Burst::point(100, 30, 24.0));
            f
        };
        let pool = ThreadPoolBuilder::new().num_threads(4).build().unwrap();
        // Without a window, then with one (ramps on three sides).
        let window = Window { inner: (20, 15, 120, 100), ramp: [15, 10, 0, 12], edge_damping: 0.08 };
        for window in [None, Some(window)] {
            let (mut one, mut many) = (setup(), setup());
            one.set_window(window);
            many.set_window(window);
            for _ in 0..300 {
                one.step_with(None);
                many.step_with(Some(&pool));
            }
            assert!(one.values().iter().zip(many.values()).all(|(a, b)| a.to_bits() == b.to_bits()), "{window:?}");
        }
    }

    #[test]
    fn a_window_ramp_fades_waves_out() {
        // Waves live left of x = 150; a ramp 150 cells wide beyond (the
        // game's is 240 across, 150 down).
        let mut f = WaveField::new(400, 120);
        f.set_window(Some(Window { inner: (0, 0, 150, 120), ramp: [0, 0, 150, 0], edge_damping: 0.08 }));
        f.add_pulse(100.0, 60.0, 1.0, 2.0);
        let (mut inside, mut edge) = (0.0f32, 0.0f32);
        for _ in 0..900 {
            f.step();
            inside = inside.max(f.values()[60 * 400 + 145].abs());
            edge = edge.max(f.values()[60 * 400 + 290].abs());
        }
        assert!(inside > 0.01, "the pulse should reach the ramp: {inside}");
        assert!(edge < 0.05 * inside, "at the ramp's edge {edge}, against {inside} before it");
        assert!(f.values().iter().enumerate().all(|(i, &v)| i % 400 < 301 || v == 0.0), "nothing beyond");
    }

    #[test]
    fn cells_a_window_leaves_are_set_to_rest() {
        let mut f = WaveField::new(200, 120);
        f.add_pulse(100.0, 60.0, 1.0, 3.0);
        for _ in 0..100 {
            f.step(); // waves everywhere around the middle
        }
        let window = Window { inner: (80, 40, 120, 80), ramp: [10, 10, 10, 10], edge_damping: 0.08 };
        f.set_window(Some(window));
        let (x0, y0, x1, y1) = window.active(200, 120);
        for y in 0..120 {
            for x in 0..200 {
                if !(x0..x1).contains(&x) || !(y0..y1).contains(&y) {
                    assert_eq!(f.values()[y * 200 + x], 0.0, "({x}, {y}) kept a wave");
                    assert_eq!(f.velocity(x, y), 0.0, "({x}, {y}) kept moving");
                }
            }
        }
    }

    #[ignore = "a measure: what ice costs a step"]
    #[test]
    fn what_ice_costs() {
        // As large as what the game keeps, two channels, three steps a tick.
        let (w, h) = (1100, 700);
        let run = |share: f32, thread: Option<&ThreadPool>| {
            let mut f = WaveField::new(w, h);
            let rows = (h as f32 * share) as usize;
            (0..rows).for_each(|y| f.slow_row(y, (0, w), 0.6));
            (0..60).for_each(|k| f.fire(Burst::beam(100 + 15 * k, 100 + 8 * k, 24.0, (1.0, 0.3), 8.0)));
            f.stir_all();
            f.keep_faint();
            (0..60).for_each(|_| f.step_with(thread));
            let start = std::time::Instant::now();
            (0..600).for_each(|_| f.step_with(thread));
            start.elapsed().as_secs_f64() / 600.0 * 1e6
        };
        let pool = ThreadPoolBuilder::new().num_threads(8).build().unwrap();
        for share in [0.0, 0.1, 0.3, 1.0, 0.0, 0.1, 0.3, 1.0] {
            println!(
                "ice {:>3.0}%: {:>5.0} us a step alone, {:>5.0} us on 8",
                share * 100.0,
                run(share, None),
                run(share, Some(&pool))
            );
        }
    }

    #[test]
    fn waves_go_slower_in_ice_and_come_out_as_they_were() {
        // A thick sheet across the way: the wave gets behind it later, by what it lost in it.
        let arrival = |speed: f32| {
            let mut f = WaveField::new(400, 200);
            (0..200).for_each(|y| f.slow_row(y, (120, 220), speed));
            f.fire(Burst::beam(60, 100, 36.0, (1.0, 0.0), 30.0));
            let mut best = (0, 0.0_f32);
            for t in 0..1100 {
                f.step();
                let v = f.values()[100 * 400 + 300].abs();
                if v > best.1 {
                    best = (t, v);
                }
            }
            best
        };
        let (open, ice) = (arrival(1.0), arrival(0.6));
        let late = ice.0 as f32 - open.0 as f32;
        let expected = 100.0 / SPEED * (1.0 / 0.6 - 1.0);
        assert!((late - expected).abs() < 25.0, "late by {late} steps, {expected} expected");
        assert!(ice.1 > 0.6 * open.1, "{} left of {}", ice.1, open.1);
    }

    #[test]
    fn ice_that_comes_and_goes_never_makes_a_storm() {
        // Ice laid block by block under waves that go by, and taken away, over and over: once the
        // last shot has left, nothing is left of them.
        let mut f = WaveField::new(300, 300);
        f.fire(Burst::beam(60, 150, 15.0, (1.0, 0.1), 20.0));
        let highest = |f: &WaveField| f.values().iter().fold(0.0_f32, |m, v| v.abs().max(m));
        let mut most = 0.0_f32;
        for t in 0..6000_usize {
            if t % 60 == 0 && t < 3000 {
                f.fire(Burst::beam(60, 150, 15.0, (1.0, 0.1), 20.0));
            }
            // A block a step, all of them in turn, frozen then melted: none is left in the end.
            let (block, speed) = (t % 625, if t / 625 % 2 == 0 { 0.6 } else { 1.0 });
            let (x, y) = (90 + 6 * (7 * block % 25), 75 + 6 * (block / 25));
            if t < 3750 {
                (y..y + 6).for_each(|y| f.slow_row(y, (x, x + 6), speed));
            }
            f.step();
            most = most.max(highest(&f));
        }
        println!("highest {most}, then {}", highest(&f));
        assert!(most < 2.0, "it grew to {most}");
        assert!(highest(&f) < 0.01, "{} left", highest(&f));
    }

    /// Whether every cell outside `area` (left, top, right, bottom) is at
    /// rest. With a window, `area` is its live cells: the computed ones,
    /// plus the border where they reach it.
    fn at_rest_outside(f: &WaveField, area: (usize, usize, usize, usize)) -> Result<(), (usize, usize)> {
        let (x0, y0, x1, y1) = area;
        let (w, h) = (f.width(), f.height());
        let outside = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
        let mut outside = outside.filter(|&(x, y)| !(x0..x1).contains(&x) || !(y0..y1).contains(&y));
        outside.find(|&(x, y)| f.values()[y * w + x] != 0.0 || f.velocity(x, y) != 0.0).map_or(Ok(()), Err)
    }

    #[test]
    fn a_window_that_slides_leaves_nothing_behind() {
        let mut f = WaveField::new(300, 160);
        let mut window = Window { inner: (60, 50, 160, 110), ramp: [20, 20, 20, 20], edge_damping: 0.08 };
        f.set_window(Some(window));
        f.add_pulse(110.0, 80.0, 1.0, 3.0);
        for step in 0..120 {
            for _ in 0..5 {
                f.step();
            }
            // One cell right and, every other time, one down, as when
            // following a player; then back left and up.
            let (x0, y0, x1, y1) = window.inner;
            let d = |v: usize, by: usize| if step < 60 { v + by } else { v - by };
            let dy = step % 2;
            window.inner = (d(x0, 1), d(y0, dy), d(x1, 1), d(y1, dy));
            f.set_window(Some(window));
            assert_eq!(at_rest_outside(&f, f.live_cells()), Ok(()), "after {step} moves");
        }
    }

    #[test]
    fn bursts_outside_the_window_leave_nothing() {
        let mut f = WaveField::new(300, 160);
        let window = Window { inner: (20, 20, 100, 140), ramp: [10, 10, 10, 10], edge_damping: 0.08 };
        f.set_window(Some(window));
        f.fire(Burst::point(250, 80, 16.0));
        f.fire(Burst::beam(200, 80, 16.0, (1.0, 0.0), 6.0));
        // One just inside the ramp, writing partly past it.
        f.fire(Burst::beam(108, 80, 24.0, (0.0, 1.0), 12.0));
        for _ in 0..200 {
            f.step();
            assert_eq!(at_rest_outside(&f, f.live_cells()), Ok(()), "at step {}", f.steps());
        }
    }

    #[test]
    #[should_panic(expected = "does not fit the field")]
    fn a_window_must_fit_the_field() {
        WaveField::new(50, 50).set_window(Some(Window { inner: (10, 10, 60, 40), ramp: [0; 4], edge_damping: 0.1 }));
    }

    #[test]
    fn quiet_field_stays_quiet() {
        let mut f = WaveField::new(40, 30);
        for _ in 0..100 {
            f.step();
        }
        assert!(f.values().iter().all(|&v| v == 0.0));
    }

    #[test]
    fn pulse_travels_at_wave_speed() {
        let mut f = WaveField::new(161, 161);
        f.set_absorbing_edges(false);
        f.add_pulse(80.0, 80.0, 1.0, 1.5);

        // Tick at which the wavefront first reaches a point `d` cells east.
        let probes = [10usize, 40];
        let mut arrival = [None; 2];
        for tick in 1..=200u64 {
            f.step();
            for (k, &d) in probes.iter().enumerate() {
                if arrival[k].is_none() && f.values()[80 * 161 + 80 + d].abs() > 0.005 {
                    arrival[k] = Some(tick);
                }
            }
        }
        let (a, b) = (arrival[0].unwrap(), arrival[1].unwrap());
        let measured = (probes[1] - probes[0]) as f32 / (b - a) as f32;
        assert!((measured - SPEED).abs() < 0.05 * SPEED, "measured speed {measured}");
    }

    #[test]
    fn walls_block_waves() {
        let mut f = WaveField::new(60, 40);
        f.set_absorbing_edges(false);
        for y in 0..40 {
            f.set_wall(30, y, true);
        }
        f.add_pulse(15.0, 20.0, 1.0, 2.0);
        for _ in 0..500 {
            f.step();
        }
        for y in 0..40 {
            for x in 30..60 {
                assert_eq!(f.values()[y * 60 + x], 0.0, "leak at ({x}, {y})");
            }
        }
    }

    #[test]
    fn reflective_box_conserves_energy() {
        let mut f = WaveField::new(80, 80);
        f.set_absorbing_edges(false);
        f.add_pulse(40.0, 40.0, 1.0, 2.0);
        f.step();
        let e0 = f.energy();
        for _ in 0..3000 {
            f.step();
        }
        let ratio = f.energy() / e0;
        assert!((ratio - 1.0).abs() < 1e-3, "energy ratio {ratio}");
    }

    #[test]
    fn absorbing_edges_drain_energy() {
        let mut f = WaveField::new(120, 120);
        f.add_pulse(60.0, 60.0, 1.0, 2.0);
        f.step();
        let e0 = f.energy();
        for _ in 0..1500 {
            f.step();
        }
        let ratio = f.energy() / e0;
        assert!(ratio < 0.01, "energy ratio {ratio}");
    }

    #[test]
    fn absorbing_border_alone_lets_waves_out() {
        // No sponge: the border condition does all the work.
        let mut f = WaveField::new(120, 120);
        f.set_sponge(0, 0.0);
        f.add_pulse(60.0, 60.0, 1.0, 2.0);
        f.step();
        let e0 = f.energy();
        for _ in 0..600 {
            f.step();
        }
        let ratio = f.energy() / e0;
        assert!(ratio < 0.05, "energy ratio {ratio}");
    }

    #[test]
    fn switching_to_reflective_clears_the_border() {
        let mut f = WaveField::new(60, 60);
        f.add_pulse(30.0, 30.0, 1.0, 2.0);
        for _ in 0..70 {
            f.step(); // the front reaches the absorbing border
        }
        f.set_absorbing_edges(false);
        let (w, h) = (60, 60);
        for i in (0..w).chain((h - 1) * w..h * w) {
            assert_eq!(f.values()[i], 0.0);
        }
    }

    #[test]
    fn an_absorbing_surface_sends_back_its_echo_at_every_wavelength() {
        // A plane-like wave straight onto a wall: what comes back, against
        // the same wave with a wall that reflects it all.
        let back = |wavelength: f32, echo: f32| {
            let mut f = WaveField::new(700, 300);
            for y in 0..300 {
                f.set_wall_row(y, (500, 700), true);
            }
            let open = |y| SurfaceCell { at: (500, y), open: (499, y), share: 1.0, factor: surface_factor(echo) };
            f.add_surface((1..299).map(open));
            f.fire(Burst::beam(350, 150, wavelength, (1.0, 0.0), 60.0));
            // There (150 cells) and back to 100 cells from the wall.
            let mut peak = 0.0f32;
            for t in 0..1000 {
                f.step();
                if t as f32 * SPEED > 150.0 + 60.0 + 3.0 * wavelength {
                    peak = peak.max(f.values()[150 * 700 + 420].abs());
                }
            }
            peak
        };
        for wavelength in [15.0, 66.0] {
            let whole = back(wavelength, 1.0);
            for echo in [0.0, 0.2, 0.5] {
                let share = back(wavelength, echo) / whole;
                assert!((share - echo).abs() < 0.08, "λ {wavelength}: {share} sent back instead of {echo}");
            }
        }
    }

    #[test]
    fn absorbing_surfaces_never_add_energy() {
        // A ragged pit of absorbing cells, corners of both kinds, left to
        // itself for long.
        let mut f = WaveField::new(60, 60);
        let open =
            |x: usize, y: usize| (5..55).contains(&x) && (5..55).contains(&y) && !(x / 3 + y / 4).is_multiple_of(5);
        let mut cells = Vec::new();
        for (x, y) in (0..60).flat_map(|y| (0..60).map(move |x| (x, y))).filter(|&(x, y)| !open(x, y)) {
            f.set_wall(x, y, true);
            let sides = [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))];
            let sides: Vec<_> = sides.into_iter().filter(|&(x, y)| open(x, y)).collect();
            let share = 1.0 / sides.len().max(1) as f32;
            cells.extend(sides.into_iter().map(|open| SurfaceCell { at: (x, y), open, share, factor: 0.0 }));
        }
        for echo in [0.0, 0.2, 0.7] {
            let mut f =
                WaveField { u: f.u.clone(), prev: f.prev.clone(), wall: f.wall.clone(), ..WaveField::new(60, 60) };
            f.add_surface(cells.iter().map(|&s| SurfaceCell { factor: surface_factor(echo), ..s }));
            f.add_pulse(30.0, 30.0, 1.0, 5.0);
            let mut before = f.values().iter().fold(0.0f32, |m, v| m.max(v.abs()));
            for _ in 0..20 {
                (0..2000).for_each(|_| f.step());
                let now = f.values().iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(now <= before.max(1e-6), "echo {echo}: grew from {before} to {now}");
                before = now;
            }
            assert!(before < 1e-3, "echo {echo}: stays at {before}");
        }
    }

    #[test]
    fn an_absorbing_wall_that_opens_is_open_ground() {
        // A field where a wall that absorbs was opened, against one that
        // never had it: the same waves.
        let run = |opened: bool| {
            let mut f = WaveField::new(120, 100);
            if opened {
                f.set_wall_row(50, (60, 61), true);
                f.add_surface([SurfaceCell { at: (60, 50), open: (59, 50), share: 1.0, factor: surface_factor(0.2) }]);
                f.set_wall_row(50, (60, 61), false);
            }
            f.fire(Burst::beam(30, 50, 15.0, (1.0, 0.0), 10.0));
            (0..150).for_each(|_| f.step());
            f.values().to_vec()
        };
        assert_eq!(run(true), run(false));
    }
}
