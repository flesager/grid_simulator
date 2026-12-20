// SPDX-License-Identifier: GPL-3.0-or-later
//! 2D scalar wave propagation, explicit finite differences (leapfrog).
//!
//! Solves `u_tt = c² ∇²u` on a regular grid, in grid units: distances in
//! cells, time in ticks. Walls are fixed at `u = 0` (perfect reflectors).
//! The outer border is either reflective too, or absorbing: a "sponge"
//! layer damps outgoing waves, and the border cells themselves let what is
//! left pass out (Mur boundary), so the domain behaves as if it were open.

use crate::sources::{Burst, Shape};

/// Wave speed in cells per tick. The scheme is stable (CFL condition) for
/// speeds up to 1/√2 in 2D; staying well below keeps dispersion low.
pub const SPEED: f32 = 0.5;
const C2: f32 = SPEED * SPEED;

/// Shortest wavelength the grid resolves cleanly. Below ~8 cells per
/// wavelength the wave visibly breaks up.
pub const MIN_WAVELENGTH: f32 = 8.0;
/// Period of `MIN_WAVELENGTH`, in ticks: the fastest oscillation allowed.
pub const MIN_PERIOD: f32 = MIN_WAVELENGTH / SPEED;

/// Default absorbing layer: thickness along each edge in cells, and
/// velocity damping per tick at its outermost cell. See `set_sponge`.
const DEFAULT_SPONGE_WIDTH: usize = 24;
const DEFAULT_SPONGE_DAMPING: f32 = 0.12;
/// Mur's first-order absorbing boundary: a border cell takes the value its
/// inner neighbor had, moved outward by one cell at the wave speed. Exact
/// for waves leaving straight out, whatever their wavelength.
const MUR: f32 = (SPEED - 1.0) / (SPEED + 1.0);

pub struct WaveField {
    width: usize,
    height: usize,
    /// Displacement at the current tick.
    u: Vec<f32>,
    /// Displacement at the previous tick; overwritten in place with the
    /// next tick during `step()`, then swapped with `u`.
    prev: Vec<f32>,
    wall: Vec<bool>,
    damping: Vec<f32>,
    sponge_width: usize,
    sponge_damping: f32,
    /// Bursts in flight, with the tick they were fired at.
    bursts: Vec<(u64, Burst)>,
    absorbing_edges: bool,
    tick: u64,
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
            damping: vec![0.0; n],
            sponge_width: DEFAULT_SPONGE_WIDTH,
            sponge_damping: DEFAULT_SPONGE_DAMPING,
            bursts: Vec::new(),
            absorbing_edges: true,
            tick: 0,
        };
        field.rebuild_damping();
        field
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn values(&self) -> &[f32] {
        &self.u
    }

    pub fn walls(&self) -> &[bool] {
        &self.wall
    }

    /// Fires a burst from now on. It drives its cell until it ends, then
    /// is dropped.
    pub fn fire(&mut self, burst: Burst) {
        self.index(burst.x, burst.y); // bounds check
        self.bursts.push((self.tick, burst));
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
    /// velocity damping rising to `damping` per tick at the border. A thick,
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

    /// Velocity damping per tick at the absorbing layer's outer edge.
    pub fn sponge_damping(&self) -> f32 {
        self.sponge_damping
    }

    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        self.wall[self.index(x, y)]
    }

    /// Velocity damping per tick at a cell: the share of its motion it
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

    /// How fast a cell moves: its change over the last tick.
    pub fn velocity(&self, x: usize, y: usize) -> f32 {
        let i = self.index(x, y);
        self.u[i] - self.prev[i]
    }

    pub fn set_wall(&mut self, x: usize, y: usize, wall: bool) {
        let i = self.index(x, y);
        self.wall[i] = wall;
        self.u[i] = 0.0;
        self.prev[i] = 0.0;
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
    }

    /// Advances the simulation by one tick.
    pub fn step(&mut self) {
        let w = self.width;
        // Border cells are not updated here: they stay 0 (reflective edge)
        // unless the absorbing boundary below sets them.
        for y in 1..self.height - 1 {
            for x in 1..w - 1 {
                let i = y * w + x;
                if self.wall[i] {
                    continue;
                }
                let u = self.u[i];
                let laplacian = self.u[i - 1] + self.u[i + 1] + self.u[i - w] + self.u[i + w] - 4.0 * u;
                let velocity = (u - self.prev[i]) * (1.0 - self.damping[i]);
                self.prev[i] = u + velocity + C2 * laplacian;
            }
        }
        if self.absorbing_edges {
            self.absorb_at_border();
        }
        std::mem::swap(&mut self.u, &mut self.prev);
        self.tick += 1;

        let tick = self.tick;
        let (u, wall) = (&mut self.u, &self.wall);
        self.bursts.retain(|&(start, b)| {
            let age = tick - start;
            match b.shape {
                Shape::Beam { .. } => b.drive_beam(u, wall, w, age),
                Shape::Point if !wall[b.y * w + b.x] => u[b.y * w + b.x] = b.signal(age), // hard source
                Shape::Point => {}
            }
            age < b.lifetime()
        });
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
        let (u, next, wall) = (&self.u, &mut self.prev, &self.wall);
        let mut absorb = |border: usize, inner: usize| {
            if !wall[border] {
                next[border] = u[inner] + MUR * (next[inner] - u[border]);
            }
        };
        for x in 1..w - 1 {
            absorb(x, w + x);
            absorb((h - 1) * w + x, (h - 2) * w + x);
        }
        for y in 1..h - 1 {
            absorb(y * w, y * w + 1);
            absorb(y * w + w - 1, y * w + w - 2);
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

    fn rebuild_damping(&mut self) {
        let (w, h) = (self.width, self.height);
        for y in 0..h {
            for x in 0..w {
                let edge_dist = x.min(y).min(w - 1 - x).min(h - 1 - y);
                let width = self.sponge_width;
                self.damping[y * w + x] = if self.absorbing_edges && edge_dist < width {
                    // Quadratic ramp: gentle at the inner side so waves
                    // enter the sponge without reflecting off it.
                    let t = (width - edge_dist) as f32 / width as f32;
                    self.sponge_damping * t * t
                } else {
                    0.0
                };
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
}
