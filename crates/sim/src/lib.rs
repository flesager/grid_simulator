// SPDX-License-Identifier: GPL-3.0-or-later
//! Simulation core. Deterministic, headless, no graphics dependencies.

pub mod adventure;
pub mod arena;
pub mod boss;
pub mod footprint;
pub mod map;
pub mod map_gen;
pub mod map_text;
pub mod path_gen;
pub mod rng;
mod sources;
mod spectrum;
pub mod structure;
pub mod survival;
pub mod tuning;
mod wave;
pub mod waves;
pub mod weapon;

pub use sources::{Burst, Shape};
pub use wave::{MIN_PERIOD, MIN_WAVELENGTH, SPEED, WaveField, fill_rows, solver_threads};

/// Rate the game runs at, in ticks per second. With
/// `tuning::WAVE_STEPS_PER_TICK` solver steps a tick, the times and
/// frequencies the player sees (wave speed, reloads, bursts) follow from
/// it.
pub const TICKS_PER_SECOND: f64 = 180.0;
