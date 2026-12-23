// SPDX-License-Identifier: GPL-3.0-or-later
//! The filter all measures are made with.

use std::f32::consts::TAU;

/// A second-order filter.
#[derive(Clone, Copy)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Biquad {
    pub fn new(b: [f32; 3], a: [f32; 2]) -> Self {
        Self { b, a, z: [0.0; 2] }
    }

    /// A Butterworth filter, low-pass or high-pass.
    pub fn pass(high: bool, cutoff: f32, rate: u32) -> Self {
        let w = TAU * cutoff / rate as f32;
        let (cos, alpha) = (w.cos(), w.sin() / std::f32::consts::SQRT_2);
        let a0 = 1.0 + alpha;
        let side = if high { (1.0 + cos) / 2.0 } else { (1.0 - cos) / 2.0 } / a0;
        let middle = if high { -2.0 * side } else { 2.0 * side };
        Self::new([side, middle, side], [-2.0 * cos / a0, (1.0 - alpha) / a0])
    }

    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}
