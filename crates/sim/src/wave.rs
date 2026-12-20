// SPDX-License-Identifier: GPL-3.0-or-later
//! 2D scalar wave propagation, explicit finite differences (leapfrog).
//!
//! Solves `u_tt = c² ∇²u` on a regular grid, in grid units: distances in
//! cells, time in ticks. Walls and the outer border are fixed at `u = 0`
//! (perfect reflectors). An optional "sponge" layer along the border damps
//! outgoing waves so the domain behaves as if it were open.

use std::f64::consts::TAU;

/// Wave speed in cells per tick. The scheme is stable (CFL condition) for
/// speeds up to 1/√2 in 2D; staying well below keeps dispersion low.
pub const SPEED: f32 = 0.5;
const C2: f32 = SPEED * SPEED;

/// Shortest wavelength the grid resolves cleanly. Below ~8 cells per
/// wavelength the wave visibly breaks up.
pub const MIN_WAVELENGTH: f32 = 8.0;
pub const MIN_PERIOD: f32 = MIN_WAVELENGTH / SPEED;

/// Thickness of the absorbing layer along each edge, in cells.
const SPONGE_WIDTH: usize = 24;
/// Velocity damping applied per tick at the outermost sponge cell.
const SPONGE_MAX: f32 = 0.12;

/// A point source oscillating sinusoidally. Each emitter has its own
/// frequency, phase and amplitude. Emitters with the same period are
/// coherent: they interfere in a stable pattern set by their phases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    pub x: usize,
    pub y: usize,
    /// Oscillation period in ticks (clamped to `MIN_PERIOD` when simulated).
    pub period: f32,
    /// Phase offset in radians.
    pub phase: f32,
    pub amplitude: f32,
}

impl Emitter {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y, period: 20.0, phase: 0.0, amplitude: 1.0 }
    }

    /// Wavelength in cells.
    pub fn wavelength(&self) -> f32 {
        self.period.max(MIN_PERIOD) * SPEED
    }

    pub fn set_wavelength(&mut self, cells: f32) {
        self.period = cells.max(MIN_WAVELENGTH) / SPEED;
    }

    /// Source value at a given tick.
    pub fn signal(&self, tick: u64) -> f32 {
        let period = self.period.max(MIN_PERIOD) as f64;
        // fract() keeps precision for large tick counts.
        let angle = (tick as f64 / period).fract() * TAU + self.phase as f64;
        self.amplitude * angle.sin() as f32
    }
}

/// A short wave packet fired from one cell: a few oscillations under a
/// smooth (Hann) envelope, so it starts and stops without a jolt and its
/// energy stays concentrated around one frequency.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    pub x: usize,
    pub y: usize,
    /// Oscillation period in ticks (clamped to `MIN_PERIOD` when simulated).
    pub period: f32,
    pub amplitude: f32,
    /// Number of oscillations in the packet. More cycles: a longer packet
    /// with a purer frequency.
    pub cycles: f32,
}

impl Burst {
    pub fn new(x: usize, y: usize, wavelength: f32) -> Self {
        Self { x, y, period: wavelength.max(MIN_WAVELENGTH) / SPEED, amplitude: 1.0, cycles: 3.0 }
    }

    /// Wavelength in cells.
    pub fn wavelength(&self) -> f32 {
        self.period.max(MIN_PERIOD) * SPEED
    }

    /// Length of the packet in ticks.
    pub fn duration(&self) -> u64 {
        (self.period.max(MIN_PERIOD) * self.cycles.max(0.0)).ceil() as u64
    }

    /// Source value `age` ticks after firing; zero outside the packet.
    pub fn signal(&self, age: u64) -> f32 {
        let duration = self.duration();
        if age >= duration {
            return 0.0;
        }
        let period = self.period.max(MIN_PERIOD) as f64;
        let carrier = (age as f64 / period * TAU).sin();
        let envelope = 0.5 * (1.0 - (age as f64 / duration as f64 * TAU).cos());
        self.amplitude * (carrier * envelope) as f32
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
    damping: Vec<f32>,
    emitters: Vec<Emitter>,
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
            emitters: Vec::new(),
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

    pub fn emitters(&self) -> &[Emitter] {
        &self.emitters
    }

    /// Emitters can be edited (and moved) in place. One moved out of
    /// bounds or into a wall is simply silent.
    pub fn emitters_mut(&mut self) -> &mut [Emitter] {
        &mut self.emitters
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
    }

    pub fn in_bounds(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height
    }

    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        self.wall[self.index(x, y)]
    }

    pub fn set_wall(&mut self, x: usize, y: usize, wall: bool) {
        let i = self.index(x, y);
        self.wall[i] = wall;
        self.u[i] = 0.0;
        self.prev[i] = 0.0;
    }

    /// Adds an emitter and returns its index. An emitter already on that
    /// cell is replaced instead.
    pub fn add_emitter(&mut self, emitter: Emitter) -> usize {
        self.index(emitter.x, emitter.y); // bounds check
        match self.emitters.iter().position(|e| (e.x, e.y) == (emitter.x, emitter.y)) {
            Some(i) => {
                self.emitters[i] = emitter;
                i
            }
            None => {
                self.emitters.push(emitter);
                self.emitters.len() - 1
            }
        }
    }

    /// Removes an emitter. Indices of the following emitters shift down by one.
    pub fn remove_emitter(&mut self, index: usize) -> Emitter {
        self.emitters.remove(index)
    }

    /// Index of the emitter closest to (x, y), if any is within `radius` cells.
    pub fn emitter_near(&self, x: f32, y: f32, radius: f32) -> Option<usize> {
        let dist2 = |e: &Emitter| {
            let (dx, dy) = (e.x as f32 + 0.5 - x, e.y as f32 + 0.5 - y);
            dx * dx + dy * dy
        };
        self.emitters
            .iter()
            .enumerate()
            .map(|(i, e)| (i, dist2(e)))
            .filter(|&(_, d2)| d2 <= radius * radius)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Adds a Gaussian bump at rest (zero initial velocity), which splits
    /// into an expanding ring.
    pub fn add_pulse(&mut self, cx: f32, cy: f32, amplitude: f32, radius: f32) {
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

    /// Zeroes the waves, keeps walls and emitters.
    pub fn clear_waves(&mut self) {
        self.u.fill(0.0);
        self.prev.fill(0.0);
        self.bursts.clear(); // their start ticks would no longer make sense
        self.tick = 0;
    }

    /// Back to an empty field: no waves, walls or emitters.
    pub fn clear_all(&mut self) {
        self.clear_waves();
        self.wall.fill(false);
        self.emitters.clear();
    }

    /// Advances the simulation by one tick.
    pub fn step(&mut self) {
        let w = self.width;
        // Border cells are never written: they stay 0 (reflective edge).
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
        std::mem::swap(&mut self.u, &mut self.prev);
        self.tick += 1;

        // Hard sources: impose each emitter's signal on its cell.
        for e in &self.emitters {
            if e.x < w && e.y < self.height && !self.wall[e.y * w + e.x] {
                self.u[e.y * w + e.x] = e.signal(self.tick);
            }
        }
        let tick = self.tick;
        let (u, wall) = (&mut self.u, &self.wall);
        self.bursts.retain(|&(start, b)| {
            let age = tick - start;
            if !wall[b.y * w + b.x] {
                u[b.y * w + b.x] = b.signal(age);
            }
            age < b.duration()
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

    fn rebuild_damping(&mut self) {
        let (w, h) = (self.width, self.height);
        for y in 0..h {
            for x in 0..w {
                let edge_dist = x.min(y).min(w - 1 - x).min(h - 1 - y);
                self.damping[y * w + x] = if self.absorbing_edges && edge_dist < SPONGE_WIDTH {
                    // Quadratic ramp: gentle at the inner side so waves
                    // enter the sponge without reflecting off it.
                    let t = (SPONGE_WIDTH - edge_dist) as f32 / SPONGE_WIDTH as f32;
                    SPONGE_MAX * t * t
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
    use std::f32::consts::FRAC_PI_2;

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
    fn wavelength_is_clamped_to_grid_resolution() {
        let mut e = Emitter::new(0, 0);
        e.set_wavelength(1.0);
        assert_eq!(e.wavelength(), MIN_WAVELENGTH);
        e.set_wavelength(30.0);
        assert_eq!(e.period, 30.0 / SPEED);
    }

    #[test]
    fn emitters_drive_their_cell_independently() {
        let mut f = WaveField::new(60, 40);
        let a = Emitter { period: 20.0, ..Emitter::new(10, 10) };
        let b = Emitter { period: 32.0, phase: FRAC_PI_2, amplitude: 0.5, ..Emitter::new(40, 30) };
        f.add_emitter(a);
        f.add_emitter(b);
        for _ in 0..37 {
            f.step();
        }
        assert_eq!(f.values()[10 * 60 + 10], a.signal(37));
        assert_eq!(f.values()[30 * 60 + 40], b.signal(37));
        assert_ne!(a.signal(37), b.signal(37));
    }

    #[test]
    fn burst_starts_and_ends_smoothly() {
        let b = Burst::new(0, 0, 16.0);
        assert_eq!(b.duration(), 96); // 3 cycles of 32 ticks
        assert_eq!(b.signal(0), 0.0);
        assert!(b.signal(1).abs() < 0.01);
        assert!(b.signal(95).abs() < 0.01);
        assert_eq!(b.signal(96), 0.0);
        let peak = (0..96).map(|t| b.signal(t).abs()).fold(0.0, f32::max);
        assert!(peak > 0.8, "peak {peak}");
    }

    #[test]
    fn burst_radiates_then_expires() {
        let mut f = WaveField::new(120, 120);
        let b = Burst::new(60, 60, 16.0);
        f.fire(b);
        for _ in 0..b.duration() {
            assert_eq!(f.bursts().count(), 1);
            f.step();
        }
        assert_eq!(f.bursts().count(), 0);
        // The packet left its source: there is a wave 20 cells away.
        for _ in 0..30 {
            f.step();
        }
        let ring = (0..120).map(|x| f.values()[60 * 120 + x].abs()).fold(0.0, f32::max);
        assert!(ring > 0.05, "ring {ring}");
    }

    #[test]
    fn adding_on_an_occupied_cell_replaces() {
        let mut f = WaveField::new(20, 20);
        let i = f.add_emitter(Emitter::new(5, 5));
        f.add_emitter(Emitter::new(8, 8));
        let j = f.add_emitter(Emitter { amplitude: 2.0, ..Emitter::new(5, 5) });
        assert_eq!(i, j);
        assert_eq!(f.emitters().len(), 2);
        assert_eq!(f.emitters()[i].amplitude, 2.0);
    }

    #[test]
    fn emitter_near_picks_the_closest_within_radius() {
        let mut f = WaveField::new(40, 40);
        f.add_emitter(Emitter::new(10, 10));
        f.add_emitter(Emitter::new(13, 10));
        assert_eq!(f.emitter_near(12.9, 10.5, 3.0), Some(1));
        assert_eq!(f.emitter_near(10.5, 10.5, 3.0), Some(0));
        assert_eq!(f.emitter_near(30.0, 30.0, 3.0), None);
    }
}
