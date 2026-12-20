// SPDX-License-Identifier: GPL-3.0-or-later
//! Simulation core. Deterministic, headless, no graphics dependencies.

pub mod arena;
mod sources;
mod spectrum;
mod wave;
pub mod weapon;

pub use sources::{Burst, Shape};
pub use spectrum::Spectrum;
pub use wave::{MIN_PERIOD, MIN_WAVELENGTH, SPEED, WaveField};
