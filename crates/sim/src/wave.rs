// SPDX-License-Identifier: GPL-3.0-or-later
//! 2D scalar wave propagation, explicit finite differences (leapfrog).
//!
//! Solves `u_tt = c² ∇²u` on a regular grid, in grid units: distances in
//! cells, time in ticks. Walls are fixed at `u = 0` (perfect reflectors).
//! The outer border is either reflective too, or absorbing: a "sponge"
//! layer damps outgoing waves, and the border cells themselves let what is
//! left pass out (Mur boundary), so the domain behaves as if it were open.

use std::f64::consts::TAU;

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

/// A point source oscillating sinusoidally. Each emitter has its own
/// frequency, phase and amplitude. Emitters with the same period are
/// coherent: they interfere in a stable pattern set by their phases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Emitter {
    /// Source cell.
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

/// A short wave packet: a few oscillations under a smooth (Hann) envelope,
/// so it starts and stops without a jolt and its energy stays concentrated
/// around one frequency.
///
/// Without `aim`, it is a point source radiating all around. With `aim`, it
/// is a beam: the source is a line `2 · aperture` cells wide across the aim,
/// doubled by a second line one cell behind that cancels the backward wave.
/// A source of a given width spreads its wave over an angle proportional to
/// the wavelength (diffraction): long waves fan out, short ones go nearly
/// straight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Burst {
    /// Column of the source cell.
    pub x: usize,
    /// Row of the source cell.
    pub y: usize,
    /// Oscillation period in ticks (clamped to `MIN_PERIOD` when simulated).
    pub period: f32,
    /// Peak value of the source signal.
    pub amplitude: f32,
    /// Number of oscillations in the packet. More cycles: a longer packet
    /// with a purer frequency.
    pub cycles: f32,
    /// Direction of the beam (any length, normalized when fired), or `None`
    /// to radiate all around.
    pub aim: Option<(f32, f32)>,
    /// Half-width of a beam's source line, in cells (1/e of its Gaussian
    /// taper). Wider: narrower beam.
    pub aperture: f32,
}

impl Burst {
    /// A burst of amplitude 1 and 3 cycles; `wavelength` in cells, at least
    /// `MIN_WAVELENGTH`.
    pub fn new(x: usize, y: usize, wavelength: f32) -> Self {
        Self {
            x,
            y,
            period: wavelength.max(MIN_WAVELENGTH) / SPEED,
            amplitude: 1.0,
            cycles: 3.0,
            aim: None,
            aperture: 15.0,
        }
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

    /// How long the burst drives the field, in ticks: a beam's back line
    /// lags behind by `BEAM_LAG`.
    fn lifetime(&self) -> u64 {
        self.duration() + if self.aim.is_some() { BEAM_LAG } else { 0 }
    }

    /// Adds one tick of a beam's source to the field: a soft source (added
    /// to the field, so waves cross it freely) on two lines across the aim.
    /// The back line plays the front line's signal inverted and `BEAM_LAG`
    /// ticks late: behind the burst the two cancel, ahead they add up.
    ///
    /// Each half of the lines grows from the center and stops at the first
    /// wall, so a beam never starts on the far side of a wall.
    fn drive_beam(&self, u: &mut [f32], wall: &[bool], width: usize, age: u64) {
        let Some((ax, ay)) = self.aim else { return };
        let len = ax.hypot(ay);
        if !(len > 1e-6 && len.is_finite()) {
            return;
        }
        let (dx, dy) = (ax / len, ay / len);
        let (nx, ny) = (-dy, dx); // across the aim
        let front = self.signal(age);
        let back = if age >= BEAM_LAG { -self.signal(age - BEAM_LAG) } else { 0.0 };
        if front == 0.0 && back == 0.0 {
            return;
        }
        let gain = self.beam_gain();
        let aperture = self.aperture.max(MIN_APERTURE);
        let height = u.len() / width;
        let (cx, cy) = (self.x as f32 + 0.5, self.y as f32 + 0.5);
        let blocked = |x: f32, y: f32| {
            let (x, y) = (x.floor(), y.floor());
            x < 1.0 || y < 1.0 || x >= (width - 1) as f32 || y >= (height - 1) as f32 || {
                wall[y as usize * width + x as usize]
            }
        };
        // A source whose center is in a wall emits nothing, on either side.
        if blocked(cx, cy) || blocked(cx - BEAM_SPACING * dx, cy - BEAM_SPACING * dy) {
            return;
        }
        let reach = (BEAM_TAPER_REACH * aperture).ceil() as i32 * 2; // half-cell steps
        for side in [1.0f32, -1.0] {
            // The center point belongs to the first side only.
            let first = if side > 0.0 { 0 } else { 1 };
            for k in first..=reach {
                let t = side * k as f32 * 0.5;
                let (px, py) = (cx + t * nx, cy + t * ny);
                let (bx, by) = (px - BEAM_SPACING * dx, py - BEAM_SPACING * dy);
                if blocked(px, py) || blocked(bx, by) {
                    break;
                }
                let taper = (-(t / aperture).powi(2)).exp() * 0.5 * gain;
                splat(u, wall, width, height, px, py, taper * front);
                splat(u, wall, width, height, bx, by, taper * back);
            }
        }
    }

    /// Scales a beam so that its strength on the axis matches `amplitude`
    /// whatever the wavelength: the two lines reinforce each other less for
    /// long waves, and a soft source drives long waves harder.
    fn beam_gain(&self) -> f32 {
        let wavelength = self.wavelength();
        let pair = 2.0 * (std::f32::consts::PI * BEAM_SPACING * 2.0 / wavelength).sin();
        let aperture = self.aperture.max(MIN_APERTURE);
        // No `amplitude` here: `signal` already carries it, and the field
        // must stay linear in it (see `Spectrum`).
        BEAM_DRIVE / (pair * aperture) * (MIN_WAVELENGTH / wavelength).powf(BEAM_LONG_WAVE_EXP)
    }
}

/// Distance between a beam's two source lines, in cells, and the delay
/// that matches it (the time the wave takes to cross it).
const BEAM_SPACING: f32 = 1.0;
const BEAM_LAG: u64 = (BEAM_SPACING / SPEED) as u64;
/// The source line stops where its Gaussian taper is negligible.
const BEAM_TAPER_REACH: f32 = 2.5;
/// Narrowest source line, in cells: narrower adds nothing (the beam is
/// already as wide as the cardioid of the two lines) and 0 would divide by 0.
const MIN_APERTURE: f32 = 1.0;
/// Overall strength of beams: on the axis, 120 cells away, a beam peaks at
/// about `amplitude` / 5 (measured).
const BEAM_DRIVE: f32 = 1.5;
/// Evens out the beam's strength across wavelengths (measured: within ±6%
/// on the axis from λ = 8 to 48).
const BEAM_LONG_WAVE_EXP: f32 = 0.57;

/// Adds `value` at a continuous position, shared between the 4 nearest
/// cells (bilinear), so a line at any angle is smooth.
fn splat(u: &mut [f32], wall: &[bool], width: usize, height: usize, x: f32, y: f32, value: f32) {
    let (x, y) = (x - 0.5, y - 0.5); // cell centers at integer coordinates
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    for (ox, oy, weight) in
        [(0, 0, (1.0 - fx) * (1.0 - fy)), (1, 0, fx * (1.0 - fy)), (0, 1, (1.0 - fx) * fy), (1, 1, fx * fy)]
    {
        let (cx, cy) = (x0 as i64 + ox, y0 as i64 + oy);
        // Border cells belong to the boundary condition: leave them alone.
        if cx >= 1 && cy >= 1 && (cx as usize) < width - 1 && (cy as usize) < height - 1 {
            let i = cy as usize * width + cx as usize;
            if !wall[i] {
                u[i] += weight * value;
            }
        }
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
    sponge_width: usize,
    sponge_damping: f32,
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
            sponge_width: DEFAULT_SPONGE_WIDTH,
            sponge_damping: DEFAULT_SPONGE_DAMPING,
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
            if b.aim.is_some() {
                b.drive_beam(u, wall, w, age);
            } else if !wall[b.y * w + b.x] {
                u[b.y * w + b.x] = b.signal(age); // hard point source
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

    /// Peak |u| on a circle of radius 80 around a beam fired at the center
    /// of an open field, every 5°, starting on the aim and going clockwise
    /// on screen.
    fn beam_pattern(wavelength: f32, aim_deg: f32, aperture: f32) -> Vec<f32> {
        let n = 360;
        let mut f = WaveField::new(n, n);
        let aim = aim_deg.to_radians();
        let aim_vec = (aim.cos(), aim.sin());
        f.fire(Burst { aim: Some(aim_vec), aperture, ..Burst::new(180, 180, wavelength) });
        let probes: Vec<usize> = (0..72)
            .map(|k| {
                let t = aim + (k as f32 * 5.0).to_radians();
                (180.5 + 80.0 * t.sin()) as usize * n + (180.5 + 80.0 * t.cos()) as usize
            })
            .collect();
        let mut peak = vec![0.0f32; 72];
        let ticks = 160 + f.bursts().next().unwrap().lifetime() + 60;
        for _ in 0..ticks {
            f.step();
            for (k, &i) in probes.iter().enumerate() {
                peak[k] = peak[k].max(f.values()[i].abs());
            }
        }
        peak
    }

    /// Number of 5° directions where the beam is at least half power.
    fn beam_width(pattern: &[f32]) -> usize {
        pattern.iter().filter(|&&p| p >= pattern[0] / 2f32.sqrt()).count()
    }

    #[test]
    fn beam_goes_forward_and_spreads_with_wavelength() {
        let short = beam_pattern(8.0, 0.0, 6.0);
        let long = beam_pattern(32.0, 0.0, 6.0);
        for (name, p) in [("short", &short), ("long", &long)] {
            assert!(p[0] > 0.05, "{name}: axis {}", p[0]);
            assert!(p[36] < 0.05 * p[0], "{name}: backward {} vs axis {}", p[36], p[0]);
        }
        assert!(beam_width(&long) >= 2 * beam_width(&short), "{} vs {}", beam_width(&long), beam_width(&short));
    }

    #[test]
    fn beam_never_starts_behind_a_wall() {
        // A full wall 3 cells to the right of the source, beam aimed up: the
        // source line would cross the wall. Nothing may appear beyond it.
        let n = 200;
        let mut f = WaveField::new(n, n);
        for y in 0..n {
            f.set_wall(103, y, true);
        }
        f.fire(Burst { aim: Some((0.0, -1.0)), aperture: 15.0, ..Burst::new(100, 150, 8.0) });
        let mut left = 0.0f32;
        for _ in 0..200 {
            f.step();
            for y in 0..n {
                assert_eq!(f.values()[y * n + 120], 0.0, "wave beyond the wall at y {y}");
                left = left.max(f.values()[y * n + 90].abs());
            }
        }
        assert!(left > 0.05, "the beam should still fire on the open side: {left}");
    }

    #[test]
    fn beam_whose_center_is_blocked_emits_nothing() {
        // Aimed diagonally from (50, 50), the source's back point falls in
        // cell (49, 51). With only that cell walled, the first points of one
        // half of the lines are free: without the check on the center, that
        // half alone would fire, a lopsided shot.
        let mut f = WaveField::new(100, 100);
        f.set_wall(49, 51, true);
        f.fire(Burst { aim: Some((1.0, -1.0)), aperture: 10.0, ..Burst::new(50, 50, 8.0) });
        for _ in 0..20 {
            f.step();
        }
        assert!(f.values().iter().all(|&v| v == 0.0));
    }

    #[test]
    fn beam_line_stops_where_its_back_line_meets_a_wall() {
        // Aim up from (50, 50): the back line runs along row 51. A wall on
        // that row from x = 56 on stops the right half of both lines there.
        let mut f = WaveField::new(100, 100);
        for x in 56..100 {
            f.set_wall(x, 51, true);
        }
        f.fire(Burst { aim: Some((0.0, -1.0)), aperture: 10.0, ..Burst::new(50, 50, 8.0) });
        for _ in 0..3 {
            f.step(); // too soon for the wave to spread 10 cells
        }
        assert_eq!(f.values()[50 * 100 + 66], 0.0, "front line emitted past the wall's start");
        assert_ne!(f.values()[50 * 100 + 44], 0.0, "left half should emit");
    }

    #[test]
    fn beam_is_linear_in_its_amplitude() {
        // Twice the amplitude, twice the wave, everywhere: the field must be
        // linear in its sources (`Spectrum` relies on it).
        let shot = |amplitude: f32| {
            let mut f = WaveField::new(120, 120);
            f.fire(Burst { amplitude, aim: Some((1.0, 0.4)), aperture: 8.0, ..Burst::new(60, 60, 16.0) });
            for _ in 0..80 {
                f.step();
            }
            f.values().to_vec()
        };
        let (one, two) = (shot(1.0), shot(2.0));
        for (a, b) in one.iter().zip(&two) {
            assert!((b - 2.0 * a).abs() <= 1e-6 * (1.0 + b.abs()), "{a} doubled is not {b}");
        }
    }

    #[test]
    fn zero_aperture_beam_stays_finite() {
        let mut f = WaveField::new(100, 100);
        f.fire(Burst { aim: Some((1.0, 0.0)), aperture: 0.0, ..Burst::new(50, 50, 16.0) });
        for _ in 0..100 {
            f.step();
        }
        assert!(f.values().iter().all(|v| v.is_finite()));
    }

    #[test]
    fn beam_can_aim_anywhere() {
        let straight = beam_pattern(16.0, 0.0, 8.0);
        let oblique = beam_pattern(16.0, 37.0, 8.0);
        assert!((oblique[0] / straight[0] - 1.0).abs() < 0.1, "{} vs {}", oblique[0], straight[0]);
        assert!(oblique[36] < 0.05 * oblique[0]);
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
