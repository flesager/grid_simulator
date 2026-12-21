// SPDX-License-Identifier: GPL-3.0-or-later
//! Simulation core. Deterministic, headless, no graphics dependencies.

pub mod arena;
pub mod footprint;
pub mod map;
pub mod map_gen;
pub mod map_text;
pub mod rng;
mod sources;
mod spectrum;
pub mod structure;
pub mod tuning;
mod wave;
pub mod waves;
pub mod weapon;

pub use sources::{Burst, Shape};
use spectrum::Spectrum;
pub use wave::{MIN_PERIOD, MIN_WAVELENGTH, SPEED, WaveField, solver_threads};

/// Rate the game runs at, in ticks per second. Times and frequencies the
/// player sees (reloads, hertz, structure frequencies) follow from it.
pub const TICKS_PER_SECOND: f64 = 180.0;
