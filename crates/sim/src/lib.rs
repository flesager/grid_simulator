// SPDX-License-Identifier: GPL-3.0-or-later
//! Simulation core. Deterministic, headless, no graphics dependencies.

pub mod arena;
pub mod scenes;
mod spectrum;
mod wave;

pub use spectrum::Spectrum;
pub use wave::{Burst, Emitter, MIN_PERIOD, MIN_WAVELENGTH, SPEED, WaveField};
