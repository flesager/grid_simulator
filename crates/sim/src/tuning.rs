// SPDX-License-Identifier: GPL-3.0-or-later
//! Every gameplay balance value in one place, to tune by playing.
//!
//! Physics calibration (wave speed, beam shape) lives with the physics;
//! what is here is a matter of taste: how strong, how fast, how tough.
//! Change a value, run the game, try again.

/// Peak value of a shot's source signal, at the shortest wavelength.
pub const BURST_AMPLITUDE: f32 = 1.5;
/// Strength of a shot at the longest wavelength, relative to the shortest:
/// low frequencies fire wide but weaker, high frequencies narrow and
/// stronger. In between, it goes linearly with the wavelength.
pub const LOW_FREQUENCY_STRENGTH: f32 = 0.5;
/// Oscillations per shot. The weapon reloads while they are emitted, so a
/// shot takes `BURST_CYCLES` periods: low frequencies fire more slowly.
pub const BURST_CYCLES: f32 = 3.0;

/// The three frequency levels a unit can fire, from high to low frequency
/// (short to long wavelength, in cells): blue, green, red on screen. They
/// are also the colors of the structures on the map, so each level matches
/// a color.
pub const SHOT_LEVELS: [f32; 3] = [10.0, 24.0, 44.0];

/// Threads the wave solver uses, unless the GAME_THREADS environment
/// variable says otherwise. The result is the same, bit for bit, whatever
/// the number: only the speed changes.
pub const SOLVER_THREADS: usize = 4;

/// How far waves live beyond the view, in screens: past the view's edges, a
/// ramp this thick damps them out, so they never travel much more than
/// about two screens across. Where the view reaches the map's edge, the
/// map's own absorbing margin does that job instead.
pub const WAVE_REACH: f32 = 0.5;
/// Velocity damping per tick at the far edge of that ramp.
pub const WAVE_REACH_DAMPING: f32 = 0.08;

/// The ship's two cannons, left and right of its aim: the wavelength each
/// fires, in cells. The left one fires the high level (blue), the right
/// one the low level (red); both together blend into the middle (green),
/// by superposition (see `Spectrum`).
pub const CANNON_WAVELENGTHS: [f32; 2] = [SHOT_LEVELS[0], SHOT_LEVELS[2]];
/// Where each cannon sits: how far left of the ship's axis, in cells
/// (negative: to the right).
pub const CANNON_MOUNTS: [f32; 2] = [1.5, -1.5];

/// Unit speed in cells per tick (0.45: about 81 cells a second, 4 s to
/// cross a screen): still below the wave speed (0.5), so a burst always
/// outruns its shooter, if only just. Inertia will come later.
pub const UNIT_SPEED: f32 = 0.45;

/// How much of a wave a breakable structure's surface absorbs at its own
/// color's wavelength: velocity damping per tick of its skin, at the
/// structure's edge. The rest is reflected.
pub const SKIN_ABSORPTION: f32 = 0.3;
/// Thickness of that skin, in cells per cell of the structure's color:
/// proportional to the wavelength it absorbs best, so that every color
/// absorbs about the same share of its own waves. Its damping fades from
/// the edge outward: a gradual skin absorbs more than a thin one, which
/// would reflect much of the wave itself.
pub const SKIN_DEPTH_PER_WAVELENGTH: f32 = 0.12;
/// How far from its color a structure still absorbs, in cells of
/// wavelength: absorption falls to 1/e this far from the color.
pub const ABSORPTION_BAND: f32 = 6.0;
/// Damage per unit of absorbed wave. With the defaults, one shot of a
/// structure's own color, from about 200 cells away in the open, does about
/// this share of its strength (measured): 0.38 (color 10), 0.3 to 0.4 (16),
/// 0.26 to 0.30 (26), 0.18 (44), so 3 to 6 shots; from 10 cells, 0.7 to
/// 1.2: one or two shots. On the V2 map, holding fire from the start: 10
/// to 70 shots (cover and the patrol get in the way); from the middle of
/// the map, 2 to 6. (Measured before strength grew with area: see
/// docs/ROADMAP.md for the counts on maps/first.map.)
pub const DAMAGE_PER_ENERGY: f32 = 0.045;
/// Default strength of a breakable structure of `STRENGTH_AREA` cells: the
/// damage it takes before breaking. It grows with the structure's area: a
/// structure twice as large takes twice the damage.
pub const STRUCTURE_STRENGTH: f32 = 1.0;
/// Area of a structure of strength `STRUCTURE_STRENGTH`, in cells: three
/// characters of a text map (3 × 8 × 8).
pub const STRENGTH_AREA: f32 = 192.0;
/// Speed of mobile structures, in cells per tick (a third of the player's).
pub const STRUCTURE_SPEED: f32 = 0.15;
