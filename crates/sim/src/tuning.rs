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
/// Velocity damping per solver step at the far edge of that ramp.
pub const WAVE_REACH_DAMPING: f32 = 0.08;

/// The ship's two cannons, left and right of its aim: the wavelength each
/// fires, in cells. The left one fires the high level (blue), the right
/// one the low level (red); both together blend into the middle (green),
/// by superposition (see `Spectrum`).
pub const CANNON_WAVELENGTHS: [f32; 2] = [SHOT_LEVELS[0], SHOT_LEVELS[2]];
/// Each cannon's reload, in periods of its wave: a cannon can fire again
/// this many periods after it last fired, even while that burst (3
/// periods) still emits. Whole periods, so that overlapping bursts of the
/// same cannon are in phase and add up instead of cancelling. Red reloads
/// faster than its burst lasts (user's decision: a higher rate for red).
pub const CANNON_RELOAD_PERIODS: [u32; 2] = [3, 2];
/// Strength of a breakable structure of each level's color, as a share of
/// the strength its area gives (user's decision: red blocks weaker, red
/// being the slowest color to break).
pub const LEVEL_STRENGTH: [f32; 3] = [1.0, 1.0, 0.5];
/// Where each cannon sits: how far left of the ship's axis, in cells
/// (negative: to the right).
pub const CANNON_MOUNTS: [f32; 2] = [1.5, -1.5];

/// Solver steps per game tick (user's decision: a nervous game). The waves
/// move `SPEED` (0.5 cells) a step, so 1 cell a tick at 2 steps: faster
/// than the ship, which never outruns its shots. Bursts and reloads, set
/// in periods of the waves, take half as many ticks; what a shot does is
/// the same, it just happens twice as fast.
pub const WAVE_STEPS_PER_TICK: u64 = 2;

/// The ship's top speed, in cells per tick (0.6: about 108 cells a
/// second, 3 s to cross a screen; user's decision: faster again). The
/// waves go faster still (1 cell a tick, see `WAVE_STEPS_PER_TICK`): the
/// ship never overtakes its own shots.
pub const UNIT_SPEED: f32 = 0.6;
/// The ship's inertia: the ticks it takes to cover about two thirds of the
/// way to a new velocity (30 ticks: a sixth of a second), speeding up or
/// slowing down alike.
pub const UNIT_INERTIA: f32 = 30.0;

/// How much of a wave a breakable structure's surface absorbs at its own
/// color's wavelength: velocity damping per solver step of its skin, at the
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

/// Hits the player's ship takes before the game is over: an enemy that
/// rams it breaks, and takes one.
pub const PLAYER_HULL: u32 = 5;
/// Hull points the Konami code adds, once per game (user's decision).
pub const KONAMI_HULL: u32 = 5;
/// A breaking enemy sends out a wave all around (user's decision): its
/// height, as a source (weaker for long waves, like the cannons' shots).
/// At 3, a red enemy breaking broke every red one within 80 cells.
pub const DEATH_BURST_AMPLITUDE: f32 = 1.0;
/// Its length, in periods of the enemy's color.
pub const DEATH_BURST_CYCLES: f32 = 2.0;

/// Ticks between two waves of enemies (and before the first): 3 s.
pub const WAVE_PAUSE: u64 = 540;
/// How far from the player's ship enemies appear, in cells (give or take
/// a quarter): beyond the view, so that they come in from the edges.
pub const SPAWN_DISTANCE: f32 = 260.0;
/// Enemy ships' speed at the first wave, in cells per tick (the player's
/// ship: 0.6).
pub const ENEMY_SPEED: f32 = 0.25;
/// How much faster they get each wave.
pub const ENEMY_SPEED_PER_WAVE: f32 = 0.02;
/// Their top speed, whatever the wave.
pub const MAX_ENEMY_SPEED: f32 = 0.5;
/// How much stronger enemies get each wave, as a share of their strength
/// at the first.
pub const ENEMY_STRENGTH_PER_WAVE: f32 = 0.15;
/// A shielded enemy moves this many ticks...
pub const SHIELD_MOVING: u32 = 150;
/// ...then stops, shielded, this many.
pub const SHIELD_RESTING: u32 = 150;
/// A generator sends out a small ship every this many ticks (5 s)...
pub const GENERATOR_EVERY: u64 = 900;
/// ...while fewer than this many of its ships are standing.
pub const GENERATOR_MAX_ALIVE: usize = 3;
/// Size of a random map, in screens (across, down).
pub const RANDOM_MAP_SCREENS: (usize, usize) = (4, 4);
