// SPDX-License-Identifier: GPL-3.0-or-later
//! Every gameplay balance value in one place, to tune by playing.
//!
//! Lengths are in cells and speeds in cells per tick, on a grid 1.5 times
//! finer than the first versions' (a screen is 480 by 300 cells, was 320 by
//! 200):
//! values carried over were multiplied by 1.5. A wave takes 1.5 times as
//! many solver steps over the same stretch of screen, so rates per step
//! (dampings) were lowered to do the same over that stretch: d became
//! 1 − (1 − d)^(2/3).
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
pub const SHOT_LEVELS: [f32; 3] = [15.0, 36.0, 66.0];

/// A fourth color, violet on screen: longer than red, so that no cannon
/// fires it nor imitates it. (Blue and red together read as any color in
/// between: a color there would be no secret.) Only exchangers send it out.
pub const VIOLET: f32 = 96.0;
/// A fifth one, yellow, between green and red: only a conch throws it. Both cannons at once
/// pass by it, and its triggers do not mind them (`YELLOW_IS_PURE`).
pub const YELLOW: f32 = 51.0;

/// Threads the wave solver uses at most (no more than the machine's
/// cores), unless the GAME_THREADS environment variable says otherwise.
/// The result is the same, bit for bit, whatever the number: only the
/// speed changes.
pub const SOLVER_THREADS: usize = 4;

/// How far waves live beyond the view, in screens: past the view's edges, a
/// ramp this thick damps them out, so they never travel much more than
/// about two screens across. Where the view reaches the map's edge, the
/// map's own absorbing margin does that job instead.
pub const WAVE_REACH: f32 = 0.5;
/// Velocity damping per solver step at the far edge of that ramp.
pub const WAVE_REACH_DAMPING: f32 = 0.054;

/// Share of a wave's height that the rock around the adventure's path sends
/// back, from 0 (it swallows it all) to 1 (it reflects like the other
/// walls). Closed in between walls that reflect, a shot would echo for ten
/// seconds, until its color could no longer be read.
pub const BEDROCK_ECHO: f32 = 0.2;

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
pub const CANNON_MOUNTS: [f32; 2] = [2.25, -2.25];

/// Solver steps per game tick (user's decision: a nervous game). The waves
/// move `SPEED` (0.5 cells) a step, so 1.5 cells a tick at 3 steps: faster
/// than the ship (0.9), which never outruns its shots. Bursts and reloads
/// are set in periods of the waves, so in solver steps.
pub const WAVE_STEPS_PER_TICK: u64 = 3;

/// The ship's top speed, in cells per tick (0.9: about 160 cells a second,
/// 3 s to cross a screen; user's decision: fast). The waves go faster
/// still (see `WAVE_STEPS_PER_TICK`): the ship never overtakes its shots.
pub const UNIT_SPEED: f32 = 0.9;
/// The ship's inertia: the ticks it takes to cover about two thirds of the
/// way to a new velocity (30 ticks: a sixth of a second), speeding up or
/// slowing down alike.
pub const UNIT_INERTIA: f32 = 30.0;

/// How much of a wave a breakable structure's surface absorbs at its own
/// color's wavelength: velocity damping per solver step of its skin, at the
/// structure's edge. The rest is reflected.
pub const SKIN_ABSORPTION: f32 = 0.212;
/// Thickness of that skin, in cells per cell of the structure's color:
/// proportional to the wavelength it absorbs best, so that every color
/// absorbs about the same share of its own waves. Its damping fades from
/// the edge outward: a gradual skin absorbs more than a thin one, which
/// would reflect much of the wave itself.
// 0.12 before the finer grid; 0.125 rounds the middle level's skin to 5
// cells rather than 4 (it absorbed too little, below the band tested).
pub const SKIN_DEPTH_PER_WAVELENGTH: f32 = 0.125;
/// How far from its color a structure still absorbs, in cells of
/// wavelength: absorption falls to 1/e this far from the color.
pub const ABSORPTION_BAND: f32 = 9.0;
/// Damage per unit of absorbed wave. One blue shot, 150 cells away, does
/// about a third of a blue block's strength (18 by 45 cells; tested). Set
/// so that shots do on the finer grid what they did before it (0.045
/// then).
pub const DAMAGE_PER_ENERGY: f32 = 0.029;
/// Default strength of a breakable structure of `STRENGTH_AREA` cells: the
/// damage it takes before breaking. It grows with the structure's area: a
/// structure twice as large takes twice the damage.
pub const STRUCTURE_STRENGTH: f32 = 1.0;
/// Area of a structure of strength `STRUCTURE_STRENGTH`, in cells: three
/// characters of a text map (3 × 12 × 12).
pub const STRENGTH_AREA: f32 = 432.0;
/// Speed of mobile structures, in cells per tick (a third of the player's).
pub const STRUCTURE_SPEED: f32 = 0.225;

/// What a trigger takes in before it goes on, in damage units (see
/// `DAMAGE_PER_ENERGY`): a few good shots of its color.
pub const TRIGGER_CHARGE: f32 = 0.4;
/// The same for a thick trigger, always a red one: held on it from the bank of its water, red
/// stays at five sixths of that, half of what it took being lost in a second
/// (`RECEIVER_MEMORY`); through the ice, it gets past it before the ice melts.
pub const THICK_CHARGE: f32 = 1.0;
/// The same for a door that any wave opens: a second or two of fire.
pub const GONG_CHARGE: f32 = 0.4;
/// What a gauge takes in to be full, in damage units; the shares of that its doors open
/// from, and shut below; and what it loses each tick (from full to that in 4 s).
pub const GAUGE_CHARGE: f32 = 3.6;
pub const GAUGE_MARK: f32 = 0.6;
pub const GAUGE_SHUTS: f32 = 0.55;
pub const GAUGE_FALLS: f32 = 0.45 / 720.0;
/// Share of what exchangers and triggers took in that they keep from one
/// tick to the next: half is lost in about one second.
pub const RECEIVER_MEMORY: f32 = 0.996;
/// What an exchanger takes in before it sends a burst, in damage units:
/// about one good shot of its color.
pub const EXCHANGER_CHARGE: f32 = 0.3;
/// Strength of an exchanger's burst, against a cannon's shot of the same color.
pub const EXCHANGER_GAIN: f32 = 2.2;
/// Width of its beam's source, as a share of its face: the wider the face,
/// the narrower the beam. On a face 96 cells wide, violet keeps half its
/// height about 30° off its axis, green 15°, blue 8°.
pub const EXCHANGER_APERTURE: f32 = 0.8;

/// Hits the player's ship takes before the game is over: an enemy that
/// rams it breaks, and takes one.
pub const PLAYER_HULL: u32 = 5;
/// How near the middle of the last room the player completes the level, in
/// cells (until a boss waits there).
pub const END_RADIUS: f32 = 40.0;
/// Most rooms of the adventure's way from a checkpoint to the next.
pub const CHECKPOINT_EVERY: usize = 3;
/// Ticks in a room without anything new before what to use next glimmers (80 s).
pub const STUCK_AFTER: u64 = 180 * 80;
/// Ticks between the player's death and its return at the last checkpoint
/// (1.5 s).
pub const RESPAWN_PAUSE: u64 = 270;
/// Hull points and bombs the Konami code adds, once per game (user's decision).
pub const KONAMI_HULL: u32 = 5;
pub const KONAMI_BOMBS: u32 = 5;
/// A breaking enemy sends out a wave all around (user's decision): its
/// height, as a source (weaker for long waves, like the cannons' shots).
/// At 3, a red enemy breaking broke every red one within 120 cells.
pub const DEATH_BURST_AMPLITUDE: f32 = 1.0;
/// The same for a bird of the Murmuration, blue, green and red: they are far stronger
/// than small ships, and it has to take a good part of its neighbors of that color.
pub const FLOCK_BURST_AMPLITUDES: [f32; 3] = [9.5, 15.0, 8.5];
/// Its length, in periods of the enemy's color.
pub const DEATH_BURST_CYCLES: f32 = 2.0;

/// The bombs the player has at the start of a game, and how many more for each
/// boss beaten.
pub const BOMBS_AT_START: u32 = 3;
pub const BOMBS_PER_BOSS: u32 = 1;
/// A well: how near one takes its charge, in cells; how long the charge lasts (10 s), and
/// how long after it is gone the well is full again (3 s).
pub const WELL_RADIUS: f32 = 26.0;
pub const CHARGE_LASTS: u64 = 1800;
pub const WELL_FILLS: u64 = 540;
/// A small vane: how long it is still as one comes in, then after each gust; how long it
/// turns at most, creaks and blows, in ticks; how fast it turns, in radians per tick
/// (nobody outruns it: one goes round while it is still); half the width of its
/// gust, in cells, and how strong it is, in cells per tick (the player flies at 0.9).
pub const VANE_WAKES: u64 = 45;
pub const VANE_STILL: u64 = 150;
pub const VANE_TURNS_FOR: u64 = 480;
pub const VANE_CREAKS: u64 = 150;
pub const VANE_BLOWS: u64 = 180;
pub const VANE_TURN: f32 = 0.0175;
pub const VANE_LANE: f32 = 22.0;
pub const VANE_GUST: f32 = 0.75;
/// A small moth: how fast it flies, in cells per tick; how high a wave it feels; how long
/// it stays where one landed (half a second) and by a lamp (4 s), in ticks.
pub const MOTH_FLIES: f32 = 1.25;
pub const MOTH_FEELS: f32 = 0.06;
pub const MOTH_STAYS: u64 = 90;
pub const MOTH_STAYS_BY_A_LAMP: u64 = 720;
/// An eye: how long it is open, then shut, in ticks; how long after it opens what it looks
/// at is struck; half the width of that, in cells; and how much stronger its iris is than a
/// block of its size.
pub const EYE_OPEN: u32 = 400;
pub const EYE_SHUT: u32 = 320;
pub const EYE_STRIKES: u64 = 200;
pub const EYE_LOOKS: f32 = 42.0;
pub const EYE_STRENGTH: f32 = 4.5;
/// A furnace: the ticks between the end of a ball and the next one (1.4 s), and how long
/// that one shows before it comes; the radius of a ball, in cells, how fast it flies, how
/// tough a red one is next to the others, and how hard they shove, in cells per tick.
pub const FURNACE_EVERY: u64 = 250;
pub const FURNACE_WARNS: u64 = 130;
pub const FURNACE_BALL: f32 = 7.0;
pub const FURNACE_SPEED: f32 = 0.55;
pub const FURNACE_RED: f32 = 0.3;
pub const FURNACE_SHOVE: f32 = 2.4;
/// A small train: how fast it runs, and how hard it shoves, in cells per tick (the player
/// flies at 0.9).
pub const TRAIN_SPEED: f32 = 0.5;
pub const TRAIN_SHOVE: f32 = 1.8;
/// A vat: what its blue and its red column take in before it spills, in damage units (one
/// short press brings about as much to each); how close
/// to their marks both have to be, as shares of that, and for how many ticks nothing must
/// be poured (0.5 s); for how long it does not drink after it spilled, in ticks;
/// how much of the lesser color makes what it spills green, as a share of the other (what
/// lingers of the last shots counts for up to 0.4).
pub const VAT_CHARGE: [f32; 2] = [8.0, 4.0];
pub const VAT_CLOSE: f32 = 0.1;
pub const VAT_SETTLES: u32 = 90;
pub const VAT_SPILLS: u32 = 540;
pub const VAT_MIXED: f32 = 0.5;
/// A lamp: how much red lights it, or blue blows it out, in damage units (one short press from
/// near).
pub const LAMP_TURNS: f32 = 0.4;
/// An iron: how much red softens it, how much softens one that was quenched, how much blue
/// quenches it, in damage units; how long it is soft after the last red (2.5 s), in ticks.
pub const IRON_HEAT: f32 = 0.8;
pub const IRON_REHEAT: f32 = 0.4;
pub const IRON_QUENCH: f32 = 0.4;
pub const IRON_SOFT: u32 = 450;
/// A bird on its perch: how fast it turns, in radians per tick (nobody gets behind it).
pub const PERCH_TURN: f32 = 0.035;
/// A shy lion: how fast it turns its back, in radians per tick, and for how long, turning
/// included (2 s); how many frights it takes, and for how long it fears nothing then, in
/// ticks: also how long it remembers the first one.
pub const LION_TURN: f32 = 0.07;
pub const LION_FLEES: u64 = 360;
pub const LION_USED_AFTER: u32 = 3;
pub const LION_FEARS_NOTHING: u64 = 1800;
/// A vine: how long its root is bare once it is cut (6 s), in ticks, and how much stronger
/// than at first it grows back at most.
pub const VINE_BARE: u64 = 1080;
pub const VINE_STRONGEST: f32 = 4.0;
/// Jaws: how long one may stay behind them, how long they blink then, and how long they
/// stay shut, in ticks; how fast they spit, in cells per tick.
pub const JAWS_WAIT: u64 = 180;
pub const JAWS_BLINK: u64 = 144;
pub const JAWS_SHUT: u64 = 540;
pub const JAWS_SPIT: f32 = 2.4;
/// A crane: how wide its stone is, how fast its shadow follows, in cells per tick (the
/// player flies at 0.9); how long it follows before it stops over the ship, and wherever
/// it is; how long the stone then takes to fall (1 s), and stands (3 s), in ticks.
pub const CRANE_STONE: usize = 14;
pub const CRANE_SPEED: f32 = 0.7;
pub const CRANE_FOLLOWS: u64 = 180;
pub const CRANE_TIRES: u64 = 720;
pub const CRANE_FALLS: u64 = 180;
pub const CRANE_STANDS: u64 = 540;
/// New basalt: how long it burns, then is hard (5 s and 3 s), in ticks; the share of its
/// strength that comes back as it hardens; and that strength, whatever its size.
pub const STONE_BURNS: u64 = 900;
pub const STONE_HARD: u64 = 540;
pub const STONE_MENDS: f32 = 0.33;
pub const STONE_STRENGTH: f32 = 4.0;
/// A hut: how fast it turns once its legs are broken, in radians per tick: one runs round it
/// faster.
pub const HUT_LIMPS: f32 = 0.01;
/// A listening post: how long after a shot the ground it left from is struck, how far round,
/// in cells, and how long before it answers another one, in ticks.
pub const POST_ANSWERS: u64 = 153;
pub const POST_RADIUS: f32 = 22.0;
pub const POST_AGAIN: u64 = 60;
/// A conch: what a pearl takes, in damage; how long it chews one, shakes before it throws,
/// and rests after, in ticks; how strong what it throws is, against a cannon's shot: it carries
/// some 16 blocks, and does not set off the colors next to its own.
pub const CONCH_PEARL: f32 = 0.13;
pub const CONCH_CHEWS: u32 = 144;
pub const CONCH_SHAKES: u32 = 108;
pub const CONCH_RESTS: u32 = 180;
pub const CONCH_GAIN: f32 = 1.3;
/// A lock in rings that sings: how long each note lasts (0.6 s), and how long after the last
/// one, or the last shot, it sings again, in ticks (5 s).
pub const SONG_NOTE: u64 = 108;
pub const SONG_AGAIN: u64 = 900;
/// Ice: how fast waves go in it, as a share of their speed; how much of what a block took is
/// left after a tick; the blue that freezes a block and the red that melts one, as the square
/// of a wave's height, tick after tick: a second of blue lays a bridge a ship or two wide.
pub const ICE_SPEED: f32 = 0.6;
pub const ICE_FADES: f32 = 0.99;
pub const ICE_FREEZES: f32 = 1.0;
pub const ICE_MELTS: f32 = 3.0;
/// How much faster red melts it by the feet of an enemy, that weighs on it.
pub const ICE_CRACKS: f32 = 8.0;
/// So many blocks of ice at the foot of a machine hold it still.
pub const ICE_HOLDS: usize = 4;
/// Sand: how much it damps waves each step: 2 blocks stop every color short of a trigger; how much
/// of what a block took is left after a tick; the red that melts one, and the blue that breaks hot
/// glass, counted as for ice. From 8 blocks, red opens a window in 2 blocks in a second. Harder to
/// melt, heat would die in what it has to melt.
pub const SAND_SMOTHERS: f32 = 0.16;
pub const SAND_FADES: f32 = 0.99;
pub const SAND_MELTS: f32 = 0.4;
pub const GLASS_BREAKS: f32 = 1.0;
/// How long glass is hot after the last red, and how long litter stays with nobody on it, in ticks
/// (4 s, 20 s).
pub const GLASS_GLOWS: u32 = 720;
pub const LITTER_LASTS: u32 = 3600;
/// How many times faster it heaps up again where it lets nobody through (2.2 s).
pub const HALF_A_BREACH: u32 = 8;
/// How many ticks a crack takes from one block of hot glass to the next.
pub const CRACK_RUNS: u64 = 5;
/// The share of the movement of the color it keeps back that a pane takes each step: less would leak
/// through one block of it.
pub const PANE_TAKES: f32 = 0.75;
/// How much more red it takes to warm a cold pane that keeps red back than to melt sand: in a fight it is
/// a shelter, that a few shots do not take away.
pub const PANE_WARMS: f32 = 4.0;
/// Hollow ground: how much of what a block took is left after a tick; the blue that wets one and the
/// red that dries one, counted as for ice. Rain falls far and straight, heat works close.
pub const RAIN_FADES: f32 = 0.99;
pub const WETS: f32 = 1.0;
pub const DRIES: f32 = 2.0;
/// Lightning: how long after it is called it falls, how often it falls on a rod by itself while one is
/// there, and how long it shows, in ticks (1 s, 12 s, 0.3 s).
pub const BOLT_WARNS: u64 = 180;
pub const ROD_EVERY: u64 = 2160;
pub const BOLT_LINGERS: u64 = 54;
/// How high the ring a horn sings is, blue then red, and how many waves long.
pub const HORN_SINGS: [f32; 2] = [5.0, 4.0];
pub const HORN_CYCLES: f32 = 3.0;
/// How long several lamps of one door have to be as it wants them, in ticks (0.3 s).
pub const LAMPS_SETTLE: u32 = 54;
/// An aurora changes color every so many ticks (4 s).
pub const AURORA_EVERY: u64 = 720;
/// How fast a current runs, in cells per tick: faster than one flies (`UNIT_SPEED`).
pub const CURRENT_RUNS: f32 = 1.1;
/// A yellow trigger, or a ring of a lock in rings, only takes in what is of its color at
/// least so many times over all the rest: both cannons at once pass by yellow, and would set
/// it off without a thought.
pub const YELLOW_IS_PURE: f32 = 2.0;
/// The light of a lantern: how strong it is next to a wave, times the square root of how far
/// off it is, as of a wave that spreads; how far it reaches, in cells, and over how many of
/// them it fades out.
pub const GLOWS: f32 = 3.0;
pub const GLOW_REACH: f32 = 170.0;
pub const GLOW_FADES: f32 = 60.0;
/// Up to this it counts for nothing, and for all of it from twice as much on.
pub const GLOW_SEEN: f32 = 0.1;
/// Sparrows: how far from their middle they fly, wide then tight, in cells; how long they
/// take to draw in and spread out again, how fast they turn, in radians per tick; how much
/// each takes; how long one that fell stays down; from when, and how often, one more does
/// not come back, in ticks.
pub const SPARROWS_WIDE: f32 = 32.0;
pub const SPARROWS_TIGHT: f32 = 12.0;
pub const SPARROW_ROUND: u64 = 900;
pub const SPARROW_TURN: f32 = 0.012;
pub const SPARROW_STRENGTH: [f32; 3] = [0.8, 2.0, 0.28];
/// What each gets back in a tick while they are wide, as a share of its strength.
pub const SPARROW_MENDS: f32 = 0.012;
pub const SPARROW_BACK: u64 = 720;
/// How near one that falls wears the others, in cells, and by what share of their strength.
pub const SPARROW_WEARS: (f32, f32) = (14.0, 0.45);
pub const SPARROW_TIRES: u64 = 180 * 60;
pub const SPARROW_TIRES_EVERY: u64 = 720;
/// Hammers: how long one is down before the other one is, and how long the ground shakes
/// before, in ticks.
pub const HAMMER_STAYS: u64 = 432;
pub const HAMMER_SHAKES: u64 = 126;
/// Chimes: how long one is lit, and how long it is dark before the next, in ticks.
pub const CHIME_LIT: u64 = 360;
pub const CHIME_DARK: u64 = 90;
/// From the second chapter on, weasels are that much faster.
pub const WEASELS_HURRY: f32 = 1.1;
/// How near one takes what waits on the way, in cells.
pub const GIFT_RADIUS: f32 = 14.0;
/// Ticks between two hull points given back in the room before a boss.
pub const MENDS_EVERY: u64 = 27;
/// The most the player can carry.
pub const BOMBS_MOST: u32 = 10;
/// In the survival mode, one more each time so many waves are cleared.
pub const BOMB_EVERY_WAVES: u32 = 5;
/// How far a bomb's electricity goes, in cells along its way: most of a boss's
/// room; the ticks it takes to crawl there (0.9 s), and to discharge (0.6 s).
pub const BOMB_REACH: f32 = 170.0;
pub const BOMB_GROWS: u64 = 160;
pub const BOMB_BURNS: u64 = 108;
/// The share of its strength each part of a boss loses to the first bomb of a
/// fight, to the second, and to each one after, but for a core behind its
/// plate: anything else breaks. It gets used to them: ten together do not beat
/// one.
pub const BOMB_BOSS_SHARES: [f32; 3] = [0.3, 0.15, 0.05];
/// The height of the waves it sends out, next to a cannon's.
pub const BOMB_WAVES: f32 = 2.0;

/// How much stronger a part of a boss is than a breakable block of its size.
pub const BOSS_STRENGTH: f32 = 17.0;
/// Speed of a boss following the player sideways, in cells per tick (the
/// player: 0.9), and how much faster once it lost a limb.
pub const BOSS_SPEED: f32 = 0.25;
pub const BOSS_HURRY: f32 = 1.4;
/// The longest it takes to turn to a player it cannot line up with (4 s).
pub const BOSS_TURNING: u64 = 720;
/// How far around it a boss that strikes hits the player, in cells.
pub const BOSS_SNAP: usize = 6;
/// Speed it goes home at once the player left its room.
pub const BOSS_HOME_SPEED: f32 = 0.6;
/// Ticks the player must be beside or behind a boss before it turns to face
/// them (0.7 s), and how far from it, in cells.
pub const BOSS_TURNS_AFTER: u32 = 126;
pub const BOSS_TURNS_FROM: f32 = 5.0;
/// Nearer than this, in cells, a player who keeps it from turning is shoved
/// off.
pub const BOSS_SHOVES: f32 = 45.0;
/// Ticks between two turns at least (1.5 s).
pub const BOSS_TURNS_EVERY: u64 = 270;
/// Ticks between two strikes at least (2.5 s), and a strike's warning (0.9 s).
pub const BOSS_REST: u64 = 450;
/// How long after a shot of each cannon a boss of the kit still takes them for green
/// (0.7 s), and what its blue and red parts then feel of them.
pub const BLENDS_FOR: u64 = 126;
pub const BLENDED: f32 = 0.2;
/// A boss that runs away once beaten: how fast, in cells per tick, and for how
/// many ticks before it is gone (1.5 s).
pub const FLEES_AT: f32 = 2.0;
pub const FLEES_FOR: u64 = 270;
/// The ticks a boss takes to wake up, the first time one meets it (3 s).
pub const BOSS_WAKES: u64 = 540;
pub const BOSS_WARNING: u64 = 170;
/// How far past the player a strike goes, in cells, how fast, and how fast
/// it goes back.
pub const BOSS_STRIKE_MORE: u32 = 12;
pub const BOSS_STRIKE_SPEED: f32 = 0.8;
pub const BOSS_RETREAT_SPEED: f32 = 0.3;
/// How far ahead of the part that strikes it reaches the player, in cells.
/// Across its room: no place there is out of reach for long.
pub const BOSS_STRIKE_RANGE: f32 = 200.0;
/// Share of its strength a part of a boss gets back each tick the player is
/// out of its room (a tenth a second); nor can it be hurt from there.
pub const BOSS_MENDING: f32 = 0.1 / 180.0;
/// The Bonnacon: ticks between two fans of balls (2.3 s), their warning
/// (0.9 s), the angle between two balls, in degrees, their speed in cells per
/// tick (the player: 0.9), and how far behind it they start, in cells.
pub const BALLS_REST: u64 = 420;
pub const BALLS_WARNING: u64 = 160;
pub const BALLS_FAN: f32 = 17.0;
pub const BALL_SPEED: f32 = 0.85;
pub const BALLS_FIRST_AWAY: f32 = 6.0;
/// Its speed, in cells per tick, how far from the player it likes to be, and
/// how far to each side of them it trots, changing side this often.
pub const BONNACON_SPEED: f32 = 0.4;
pub const BONNACON_KEEPS: f32 = 90.0;
pub const BONNACON_SWAY: f32 = 45.0;
pub const BONNACON_SWAYS_EVERY: u64 = 400;
/// How much stronger the parts of Ammout are than breakable blocks of their
/// size. Her jaws take five times as much from the front as her mane from the
/// side, the only place it shows: her front legs hide it.
pub const AMMOUT_JAWS: f32 = 10.0;
pub const AMMOUT_MANE: f32 = 2.2;
pub const AMMOUT_BELLY: f32 = 12.0;
/// Ammout: her speed walking to the player and charging, in cells per tick
/// (the player: 0.9); ticks between two charges (2.5 s), a charge's warning
/// (0.8 s), and how long a wall stuns her (2 s).
pub const AMMOUT_SPEED: f32 = 0.35;
pub const AMMOUT_CHARGE_SPEED: f32 = 1.0;
pub const AMMOUT_REST: u64 = 450;
pub const AMMOUT_WARNING: u64 = 150;
pub const AMMOUT_STUNNED: u64 = 360;
/// How far she then steps back, in cells.
pub const AMMOUT_BACKS: u32 = 30;
/// How far from the player she stops walking, in cells, and the ticks before
/// she turns to someone behind her (1.5 s).
pub const AMMOUT_NEAR: f32 = 60.0;
pub const AMMOUT_TURNS_AFTER: u32 = 270;
/// The weighing: how much more hurt one of her two limbs can be than the
/// other, as a share of its strength, before waves do nothing more to it and
/// it heals; and what it then gets back each tick (an eighth a second).
pub const AMMOUT_BALANCE: f32 = 0.25;
pub const AMMOUT_HEALING: f32 = 0.125 / 180.0;
/// Ticks before a limb broken alone grows back (12 s), and how hurt it is
/// then.
pub const AMMOUT_GROWS_AFTER: u64 = 2160;
pub const AMMOUT_GROWN_HURT: f32 = 0.5;
/// How much stronger the parts of the Ghost Net are than breakable blocks of
/// their size.
pub const NET_FLOATS: f32 = 3.0;
pub const NET_WINGS: f32 = 4.5;
pub const NET_BAG: f32 = 36.0;
/// The Ghost Net: its speed, in cells per tick, how far from its bag it lets
/// the player be, how far to each side of them it sways, changing its way this
/// often.
pub const NET_SPEED: f32 = 0.35;
pub const NET_NEAR: f32 = 30.0;
pub const NET_SWAY: f32 = 16.0;
pub const NET_SWAYS_EVERY: u64 = 90;
/// Ticks between two times it spits (2.5 s), the warning (0.8 s), and the angle
/// between two of the things it spits, in degrees.
pub const NET_RESTS: u64 = 450;
pub const NET_WARNING: u64 = 144;
pub const NET_FAN: f32 = 20.0;
/// How fast its buoys and its bottles go, in cells per tick, and how far off
/// their way the buoys swing, in radians.
pub const BUOY_SPEED: f32 = 0.55;
pub const BOTTLE_SPEED: f32 = 0.9;
pub const BUOY_SWAY: f32 = 0.7;
/// The room it leaves between its wings and the rock ahead, in cells: a way out
/// for the player (over twice their width).
pub const NET_LEAVES: i64 = 16;
/// How near its mouth the player must come, in cells, for it to open wide: from
/// farther, it keeps it half shut.
pub const NET_GAPES: f32 = 40.0;
/// The player in its mouth: how much of their speed they keep, the ticks before
/// it shuts (1 s), and those each step of its wings takes, shutting (33 steps:
/// 1.5 s more) and opening.
pub const NET_DRAG: f32 = 0.65;
pub const NET_LURES: u64 = 180;
pub const NET_SHUTS: u64 = 8;
pub const NET_OPENS: u64 = 3;
/// How long it stays shut and still when the player got out in time (3 s): its
/// bag out of reach, its floats easy to go round to.
pub const NET_MISSED: u64 = 540;
/// Whirling: how many things it spits all around, and the ticks between two
/// times (1.8 s).
pub const NET_RING: usize = 8;
pub const NET_RING_RESTS: u64 = 330;
/// Nothing it spits around then starts nearer to the player, in cells.
pub const NET_SPARES: f32 = 32.0;
/// How much stronger the parts of the Eagle are than breakable blocks of their
/// size.
pub const EAGLE_TIPS: f32 = 4.0;
pub const EAGLE_ARMS: f32 = 3.5;
pub const EAGLE_BODY: f32 = 10.0;
/// The Eagle in flight: its speed, in cells per tick (the player: 0.9), how
/// much of it is left with a wing lame, how near the walls it goes, in cells,
/// how many it goes to between two gusts, in so many ticks at most (7 s).
pub const EAGLE_SPEED: f32 = 0.6;
pub const EAGLE_LAME: f32 = 0.7;
pub const EAGLE_KEEPS: i64 = 6;
pub const EAGLE_LEGS: u32 = 3;
pub const EAGLE_GLIDES: u64 = 1260;
/// The ticks it gives itself to turn to the player (4 s), the gust's warning
/// (0.9 s), how long it beats its wings (2 s), how far it pushes the player
/// before it, in cells per tick, and how often a feather comes, how fast.
pub const EAGLE_FACES: u64 = 720;
pub const EAGLE_WARNING: u64 = 160;
pub const EAGLE_BEATS: u64 = 360;
pub const EAGLE_GUST: f32 = 0.55;
pub const EAGLE_FEATHERS_EVERY: u64 = 45;
pub const FEATHER_SPEED: f32 = 1.0;
/// In flight, the ticks between two feathers it loses behind it (0.8 s), and how
/// fast they go.
pub const EAGLE_SHEDS: u64 = 144;
pub const SHED_SPEED: f32 = 0.8;
/// On the ground: its speed, how near its beak must be to peck, how far and how
/// fast it does, in cells and cells per tick, the warning (0.7 s) and the rest
/// after it (1.5 s).
pub const EAGLE_HOPS: f32 = 0.25;
/// The ticks it takes to turn to someone behind it, on the ground (1.6 s).
pub const EAGLE_HEAVY: u32 = 290;
pub const EAGLE_REACH: f32 = 50.0;
pub const EAGLE_PECK: u32 = 55;
pub const EAGLE_PECK_SPEED: f32 = 1.2;
pub const EAGLE_PECK_WARNING: u64 = 130;
pub const EAGLE_PECK_RESTS: u64 = 270;
/// How much stronger the millstones of the Sampo are than breakable blocks of
/// their size.
pub const SAMPO_SALT: f32 = 26.0;
pub const SAMPO_FLOUR: f32 = 24.0;
pub const SAMPO_MONEY: f32 = 26.0;
/// How long a stone of the Sampo grinds with one, two or three left (the last
/// one never stops: 4 s and 6 s), and the time between two (0.7 s), the next
/// one showing.
pub const SAMPO_GRINDS: [u64; 3] = [u64::MAX / 2, 720, 1080];
pub const SAMPO_CHANGES: u64 = 126;
/// The ticks between two throws of each stone, and how much of it is left for
/// the last one.
pub const SAMPO_RESTS: [u64; 3] = [330, 420, 400];
pub const SAMPO_FURY: f32 = 0.75;
/// How much harder than others what each stone throws is to break: the player
/// fires that very color at the stone.
pub const SAMPO_TOUGH: [f32; 3] = [2.0, 1.7, 3.5];
/// How long what it throws hangs at the edge of the mill, seen, before it goes
/// to where the player was (0.5 s).
pub const SAMPO_WAITS: u32 = 90;
/// Nothing it throws starts nearer to the player, in cells.
pub const SAMPO_SPARES: f32 = 20.0;
/// The share of their height waves keep in the hollows of a boss each time it
/// moves by a cell: a little less than what its walls give them.
pub const HOLLOWS_KEEP: f32 = 0.985;
/// No wave of the player's shots is as high as this, echoes included.
pub const SHOTS_MAKE: f32 = 3.0;
/// The ticks between two times it does so if it stays where it is.
pub const HOLLOWS_EVERY: u64 = 16;
/// How near one leans on a boss that never moves, in cells.
pub const PLANTED_LEANS: f32 = 6.0;
/// What the Sampo throws: how fast, in cells per tick, how large, in cells, and
/// how many times the coins bounce.
pub const SALT_SPEED: f32 = 1.1;
pub const SALT_RADIUS: f32 = 3.5;
pub const FLOUR_SPEED: f32 = 0.5;
pub const FLOUR_RADIUS: f32 = 4.0;
pub const COIN_SPEED: f32 = 0.65;
pub const COIN_RADIUS: f32 = 5.0;
pub const COIN_BOUNCES: u32 = 1;
/// How much stronger the sensors of the Great Ear and its heart are than
/// breakable blocks of their size.
pub const EAR_BLUE: f32 = 55.0;
pub const EAR_GREEN: f32 = 55.0;
pub const EAR_RED: f32 = 40.0;
pub const EAR_COCHLEA: f32 = 14.0;
/// The Great Ear: the ticks between a shot and its strike where it was fired
/// from (0.85 s), between two strikes at least, and before it turns there
/// (0.6 s).
pub const EAR_ANSWERS_AFTER: u64 = 153;
pub const EAR_ANSWERS_EVERY: u64 = 60;
pub const EAR_TURNS_AFTER: u64 = 108;
/// One strike out of so many lands where the player is going, not where they
/// were.
pub const EAR_LEADS_EVERY: u32 = 3;
/// It hears green when both cannons fire within so many ticks: about the red
/// one's reload.
pub const EAR_BLENDS: u64 = 90;
/// The silence after which it finds the player all the same (4 s), and once it
/// is deaf to their cannons (1.7 s).
pub const EAR_LISTENS: u64 = 720;
pub const EAR_LISTENS_DEAF: u64 = 300;
/// A strike on the ground: its radius, in cells, and how long it shows after it
/// landed.
pub const STRIKE_RADIUS: f32 = 22.0;
pub const STRIKE_LINGERS: u64 = 36;
/// How much stronger the moons in the belly of Bakunawa and its throat are than
/// breakable blocks of their size.
pub const BAKUNAWA_BLUE: f32 = 17.0;
pub const BAKUNAWA_GREEN: f32 = 16.0;
pub const BAKUNAWA_RED: f32 = 17.0;
pub const BAKUNAWA_THROAT: f32 = 3.0;
/// Bakunawa: the ticks between two steps round the moon (a turn takes 13 s at
/// first), and how much faster it goes for each moon it lost.
pub const BAKUNAWA_STEPS: u64 = 10;
pub const BAKUNAWA_HURRY: f32 = 0.08;
/// The ticks between two times it spits (1.8 s), the warning (0.7 s), how long
/// its crescents hang before they go (0.3 s); how far from the moon they can go
/// round it, at least and at most, and how far each is from where the player is,
/// in cells.
pub const BAKUNAWA_RESTS: u64 = 330;
pub const BAKUNAWA_WARNING: u64 = 126;
pub const BAKUNAWA_WAITS: u32 = 54;
pub const BAKUNAWA_REACH: (f32, f32) = (74.0, 120.0);
pub const BAKUNAWA_LANES: [f32; 4] = [0.0, 16.0, -16.0, 30.0];
/// How near the parts that bite of a boss that turns do, in cells.
pub const TURNING_BITES: f32 = 2.0;
/// Its crescents: how fast, in cells per tick, and how large, in cells.
pub const CRESCENT_SPEED: f32 = 0.75;
pub const CRESCENT_RADIUS: f32 = 4.0;
/// How much stronger the radiances of Humbaba are than breakable blocks of their
/// size, his mouth too.
pub const HUMBABA_BLUE: f32 = 28.0;
pub const HUMBABA_GREEN: f32 = 26.0;
pub const HUMBABA_RED: f32 = 28.0;
pub const HUMBABA_VIOLET: f32 = 7.0;
/// Humbaba: the ticks between his mouth shut and the next warning (1.7 s), the
/// warning (0.8 s), how long his
/// mouth stays open (1.8 s), how long what he roars hangs before it goes
/// (0.45 s), and how many bodies a roar has.
pub const HUMBABA_RESTS: u64 = 300;
pub const HUMBABA_WARNING: u64 = 144;
pub const HUMBABA_OPENS: u64 = 324;
pub const HUMBABA_WAITS: u32 = 80;
pub const HUMBABA_RING: usize = 20;
/// The ticks between his claw shown on the ground and its blow (1 s), and
/// between a trunk shown and its fall (1.2 s).
pub const HUMBABA_CLAWS: u64 = 180;
pub const FALLS_AFTER: u64 = 216;
/// What he roars: how fast, in cells per tick, and how large, in cells.
pub const ROAR_SPEED: f32 = 0.55;
pub const ROAR_RADIUS: f32 = 4.0;
/// How much stronger the new stones of Ullikummi, the seam at his feet and the
/// columns round him are than breakable blocks of their size.
pub const ULLIKUMMI_RED: f32 = 32.0;
pub const ULLIKUMMI_SEAM: f32 = 10.0;
pub const ULLIKUMMI_COLUMN: f32 = 4.0;
/// Ullikummi: the ticks his new stones burn (9 s), then stay hard (3 s), and the
/// share of their strength mended then.
pub const ULLIKUMMI_BURNS: u64 = 1620;
pub const ULLIKUMMI_COOLS: u64 = 540;
pub const ULLIKUMMI_MENDS: f32 = 0.35;
/// How long before they harden his stones and his columns show it (1.2 s).
pub const ULLIKUMMI_COOLING: u64 = 216;
/// The ticks between two columns (3 s), between a column shown and its rise
/// (1.2 s), and that it burns before it hardens (5 s).
pub const ULLIKUMMI_GROWS: u64 = 540;
pub const ULLIKUMMI_RISES: u64 = 216;
pub const ULLIKUMMI_COLUMN_BURNS: u64 = 900;
/// The ticks he rests between two volleys of shards, his fists on the ground
/// half way (2 s; 2.6 s in all with the warning), the warning (0.6 s), between
/// the ground shown and struck (1 s), how long his shards hang before they go
/// (0.45 s), and the angle between two, in degrees.
pub const ULLIKUMMI_RESTS: u64 = 360;
pub const ULLIKUMMI_WARNING: u64 = 108;
pub const ULLIKUMMI_FISTS: u64 = 180;
pub const ULLIKUMMI_WAITS: u32 = 80;
pub const ULLIKUMMI_FAN: f32 = 16.0;
/// His shards: how fast, in cells per tick, and how large, in cells.
pub const SHARD_SPEED: f32 = 0.85;
pub const SHARD_RADIUS: f32 = 4.5;
/// Radius of a projectile, in cells, and what it takes from waves before it
/// breaks: one blue shot at point-blank, two from afar.
pub const PROJECTILE_RADIUS: f32 = 4.0;
pub const PROJECTILE_STRENGTH: f32 = 2.0;
/// Speed the player is thrown at by a strike, in cells per tick, and the
/// ticks it then takes no other hit from the boss (1.5 s).
pub const THROWN_SPEED: f32 = 2.5;
pub const SAFE_AFTER_HIT: u64 = 270;

/// Ticks between two waves of enemies (and before the first): 3 s.
pub const WAVE_PAUSE: u64 = 540;
/// How far from the player's ship enemies appear, in cells (give or take
/// a quarter): beyond the view, so that they come in from the edges.
pub const SPAWN_DISTANCE: f32 = 390.0;
/// Enemy ships' speed at the first wave, in cells per tick (the player's
/// ship: 0.9).
pub const ENEMY_SPEED: f32 = 0.375;
/// How much faster they get each wave.
pub const ENEMY_SPEED_PER_WAVE: f32 = 0.03;
/// Their top speed, whatever the wave.
pub const MAX_ENEMY_SPEED: f32 = 0.75;
/// How much stronger enemies get each wave, as a share of their strength
/// at the first.
pub const ENEMY_STRENGTH_PER_WAVE: f32 = 0.15;

/// The enemies that live in a room come out by packs of that many, never more than
/// `DEN_CROWD` at once.
pub const DEN_PACK: usize = 3;
pub const DEN_CROWD: usize = 6;
/// Ticks before the first pack comes out, once the player is in, or the next once nobody
/// is left (1 s); and from one to the next at most (4 s). Their burrow shows it that long
/// before.
pub const DEN_WAKES: u64 = 180;
pub const DEN_PACK_EVERY: u64 = 720;
pub const DEN_WARNS: u64 = 120;
/// None comes out that near the player, in cells.
pub const DEN_APART: f32 = 48.0;
/// How long after one rammed the ship the others spare it, in ticks (0.7 s).
pub const DEN_SPARES: u64 = 126;
/// How much stronger a weasel is than a small ship of its area.
pub const WEASEL_STRENGTH: f32 = 8.8;
/// Koschei's egg, layer after layer: how much stronger than a small ship of its area, and
/// how fast, in cells per tick (a weasel: 0.375). The colors of its layers.
pub const EGG_STRENGTH: [f32; 3] = [4.0, 6.0, 9.0];
pub const EGG_SPEED: [f32; 3] = [0.32, 0.45, 0.54];
pub const EGG_COLORS: [f32; 3] = [SHOT_LEVELS[2], SHOT_LEVELS[1], SHOT_LEVELS[0]];
/// How many of them come out together.
pub const EGG_PACK: usize = 2;
/// Ahuizotls, two in a pack but on the field of the shore: how much stronger than a small ship,
/// how fast they come, and run once they have no hand left (a weasel: 0.375), in cells per
/// tick; how far from the ship they stand, in cells.
pub const BEAST_PACK: usize = 2;
/// How tough a child of snow is, next to a block of its size: a shot or two.
pub const CHILD_STRENGTH: f32 = 0.35;
pub const BEAST_STRENGTH: f32 = 15.0;
pub const BEAST_SPEED: f32 = 0.4;
pub const BEAST_RUNS: f32 = 0.6;
pub const BEAST_STANDS: f32 = 70.0;
/// Their hands: how long the tail is up before one flies, how fast it goes and comes back, how
/// far, how near it catches the ship, how long it holds it at most, and rests after.
pub const HAND_WARNS: u64 = 126;
pub const HAND_FLIES: f32 = 3.0;
pub const HAND_BACK: f32 = 1.5;
pub const HAND_REACH: f32 = 84.0;
pub const HAND_CATCHES: f32 = 19.0;
pub const HAND_HOLDS: u64 = 720;
pub const HAND_RESTS: u64 = 540;
/// The share of its speed the ship keeps in one, and how fast it is drawn, in cells per tick:
/// slower than it still flies, straight away from the beast.
pub const HAND_SLOWS: f32 = 0.5;
pub const HAND_PULLS: f32 = 0.35;
/// What one takes: about 0.6 s of blue.
pub const HAND_STRENGTH: f32 = 1.2;
/// A trio of weasels: how far from the ship the green one stops, from how far it mends the
/// others, in cells, and the share of their strength it gives back each tick (a quarter in
/// a second); how hard the red one shoves, in cells per tick, and the ticks before it
/// comes again.
pub const TRIO_BACK: f32 = 80.0;
pub const TRIO_REACH: f32 = 110.0;
pub const TRIO_MENDS: f32 = 0.25 / 180.0;
pub const TRIO_SHOVE: f32 = 2.6;
pub const TRIO_RESTS: u64 = 200;
/// The survival mode. A pack of sprats, the smallest ships, and how much faster than the others
/// they are; one behind a shield and its sprats; the fastest an enemy ever goes, in cells per tick:
/// the ship is faster (`UNIT_SPEED`).
pub const SPRATS_PACK: usize = 4;
pub const SPRATS_HURRY: f32 = 1.15;
pub const GUARDED_PACK: usize = 3;
pub const FASTEST_ENEMY: f32 = 0.8;
/// A bell toad and its weasels: how many they are, how fast they go while it lives, against the others,
/// how strong it is, against a small ship of its area, and how high the wave is that it sends as it
/// breaks, blue, green and red.
pub const TOAD_PACK: usize = 4;
pub const TOAD_WALKS: f32 = 0.7;
pub const TOAD_STRENGTH: f32 = 10.0;
pub const TOAD_RINGS: [f32; 3] = [8.5, 5.5, 5.0];
/// Ermines: how many come together, how strong one is, how long each coat lasts, in ticks (5 s), and
/// for how long, at its end, it stands still and shows the next one.
pub const ERMINE_PACK: usize = 2;
pub const ERMINE_STRENGTH: f32 = 14.0;
pub const ERMINE_COAT: u64 = 900;
pub const ERMINE_CHANGES: u64 = 180;
/// A jerboa: how strong it is, against a small ship of its area; how fast it goes in a hop, in cells per
/// tick; how long a hop lasts, and it stands after it; how many it takes to kick up a heap, and how long
/// it rests behind that one; how fast its ball goes, and how long it hangs before.
pub const JERBOA_STRENGTH: f32 = 5.5;
pub const JERBOA_SPEED: f32 = 0.78;
pub const JERBOA_HOPS: u64 = 60;
pub const JERBOA_LANDS: u64 = 24;
pub const JERBOA_KICKS: u32 = 3;
pub const JERBOA_RESTS: u64 = 150;
pub const JERBOA_BALL: f32 = 0.8;
pub const JERBOA_BALL_WAITS: u32 = 80;
/// Its heaps: how many there are at most in a room; how many blocks are left free round one, so that it
/// shuts no way, and two of them pass side by side.
pub const KICKED_HEAPS: usize = 8;
pub const KICKED_ROOM: usize = 4;
/// What a wave is worth, in points to spend on packs: the first one, then so many more each; how
/// fast enemies are, in cells per tick, the same way, and at most; how much tougher each wave; and
/// the ticks between two packs.
pub const HUNT_POINTS: [f32; 2] = [9.0, 0.5];
pub const HUNT_SPEED: [f32; 3] = [0.5, 0.014, 0.74];
pub const HUNT_TOUGH: f32 = 0.04;
pub const HUNT_EVERY: u64 = 300;
/// How tough the violet weasel of the forge is, next to another, as it stands before a plate for a moment
/// only; how fast, as one leads it there; and it comes with one wave in so many.
pub const VIOLET_ONE: f32 = 0.33;
pub const VIOLET_WALKS: f32 = 0.6;
pub const VIOLET_EVERY: u32 = 2;
/// The rest between two waves, before their first burrow glows; how long after its last pack a wave
/// waits for those that are left; the time to breathe once a boss is beaten.
pub const FIELD_RESTS: u64 = 420;
pub const FIELD_WAITS: u64 = 10800;
pub const FIELD_BACK: u64 = 540;
/// The medal of a boss: how long it only shows, and how long it waits for the player; the shutter
/// that falls then.
pub const MEDAL_SHOWS: u64 = 270;
pub const MEDAL_WAITS: u64 = 2700;
pub const SHUTTER_TAKES: u64 = 72;
/// What breaks so soon after the last one goes on with the chain (1.5 s), and counts so many times
/// at most.
pub const CHAIN_LASTS: u64 = 270;
pub const CHAIN_MOST: u32 = 5;
/// A boss comes back every so many waves.
pub const BOSS_EVERY: u32 = 10;
/// The score: a sprat, a shielded one or a layer of an egg, a weasel, an ahuizotl, a bell toad, an
/// ermine; a wave, by its number, once more without a wound; the boss after a wave, by its number.
pub const SPRAT_POINTS: u32 = 10;
pub const SHELL_POINTS: u32 = 20;
pub const WEASEL_POINTS: u32 = 30;
pub const BEAST_POINTS: u32 = 60;
pub const TOAD_POINTS: u32 = 40;
pub const ERMINE_POINTS: u32 = 50;
pub const WAVE_POINTS: u32 = 10;
pub const BOSS_POINTS: u32 = 50;
/// The hull points a wave without a wound gives back, and those given before a boss.
pub const MENDS_A_WAVE: u32 = 1;
pub const MENDS_BEFORE_A_BOSS: u32 = 2;
/// How long ahead a burrow of the field glows, and how far from the ship it is at least; how many
/// are out at once at most, in the first waves then after, and so few left bring the next pack.
pub const HUNT_WARNS: u64 = 270;
pub const HUNT_APART: f32 = 150.0;
pub const HUNT_CROWD: [usize; 2] = [8, 12];
pub const HUNT_FEW: usize = 1;
/// Who stays within so many cells for so long gets packs from the nearest burrows, that run so much
/// faster.
pub const HUNT_RUNS: f32 = 1.25;
pub const HUNT_CAMPS: f32 = 90.0;
pub const HUNT_CAMPS_FOR: u64 = 1800;
/// Who stays that near one place for as long hides there, and does not fight: nobody spares such a ship.
pub const HUNT_HIDES: f32 = 30.0;
/// From how near one of the field touches the ship though something stops it there, in cells; for a ship
/// that hides, one more for each so many ticks nobody reached it, up to so many.
pub const HUNT_TOUCHES: usize = 3;
pub const HUNT_TOUCHES_MORE: u64 = 360;
pub const HUNT_TOUCHES_AT_MOST: usize = 8;
/// In the field, water and ice are as they were again after so long (20 s), or once nobody has had
/// a way to the ship, or it has been dug in, for so long (5 s), as the sand round the ship lies flat
/// then; and red melts ice under them only so much faster.
pub const FIELD_FREEZES_AGAIN: u64 = 3600;
pub const FIELD_NO_WAY: u64 = 900;
pub const FIELD_CRACKS: f32 = 1.0;
/// How much of what blows a lamp out in a room does in the field, where blue goes everywhere.
pub const FIELD_BLOWS: f32 = 0.25;
/// How near the ship, in cells, the sand of a field lies flat once nobody has a way to it; farther, it
/// heaps up again between two waves. More than a heap is long, as nobody is to be shut in one.
pub const FIELD_HEAPS_UP: f32 = 110.0;
/// How much more a wave of the fair is worth, where one has two pairs of voices.
pub const FAIR_CROWD: f32 = 1.3;
/// How far a lit lamp of the field shines, how much harder one hits there, and how near a blue
/// enemy blows it out, in cells.
pub const LAMP_SHINES: f32 = 60.0;
pub const LAMP_HELPS: f32 = 1.5;
pub const LAMP_BLOWN: f32 = 26.0;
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

/// By the lamps of the fair, somebody does again all that the player did, so many ticks later:
/// sixty-six blue waves and fifteen red ones, whole numbers, so that both ships fire in step.
pub const LATE_BY: usize = 660;
/// Nearer to the ship than that, in cells, it is silent: two that fire the same thing from the
/// same place would add up, or cancel out.
pub const LATE_HUSHED: f32 = 30.0;
/// How long a step stays down once nobody stands on it, in ticks.
pub const STEP_RISES: u64 = 36;
/// Half a mask goes off once it lost so much of what set it off, half being lost in a second
/// (`RECEIVER_MEMORY`): 0.4 s after the last wave, a violet one, that a charge sets off once, 1.5 s.
pub const HALF_FORGETS: f32 = 0.75;
pub const HALF_FORGETS_VIOLET: f32 = 0.34;
/// How long a blow puts the late one out for, and who bit it stands dazed, in ticks.
pub const LATE_OUT: u64 = 180;

/// In the wood a thing is there while a wave higher than that touches it, and for so many ticks after
/// (2 s): count to three. A while after the last wave was sent (1.2 s: all that goes straight has
/// arrived) nothing calls any more, or echoes would keep a room there for six seconds.
pub const WOOD_HEARS: f32 = 0.10;
pub const WOOD_STAYS: u64 = 360;
pub const WOOD_DEAF: u64 = 216;
/// How far the light of a lantern keeps things there, in cells.
pub const WOOD_LIGHT: f32 = 48.0;
/// A hollow tree calls so long after a wave touched it (1.5 s), one ring of that height and so many
/// waves, then hears nothing for a while (2 s).
pub const HOLLOW_HUMS: u64 = 270;
pub const HOLLOW_CALLS: (f32, f32) = (1.0, 3.0);
pub const HOLLOW_RESTS: u64 = 360;
/// A tree knocks every so many ticks (0.7 s), then waits for the next knock back so long (3 s). It was
/// answered once nothing more came for that long (0.6 s); a key down for longer than that is no knock
/// (0.5 s); it starts again after a pause (1.5 s).
pub const KNOCK_EVERY: u64 = 126;
pub const KNOCK_WAITS: u64 = 540;
pub const KNOCK_OVER: u64 = 108;
pub const KNOCK_HELD: u64 = 90;
pub const KNOCK_PAUSE: u64 = 270;

/// The colors leaves can have, in the order of their letters in a drawing.
pub const LEAVES_COLORS: [f32; 4] = [SHOT_LEVELS[0], SHOT_LEVELS[1], YELLOW, SHOT_LEVELS[2]];
/// The leaves of the garden give their color to what goes through them, by such a share a solver step; a
/// tree at least so many cells thick by less at its edge, ring by ring of two cells: without it a long
/// wave would leave an echo of its old color before it.
pub const LEAVES_DRESS: f32 = 0.75;
pub const LEAVES_THIN: usize = 16;
pub const LEAVES_EDGE: [f32; 4] = [0.04, 0.09, 0.18, 0.3];
/// A loose tree turns once it heard so much of a color, blue, green, yellow or red: how high its waves
/// are, squared, summed over ticks. It forgets so much a tick (1.1 a second).
pub const LEAVES_FULL: [f32; 4] = [5.4, 8.5, 6.0, 7.4];
pub const LEAVES_FORGET: f32 = 1.1 / 180.0;
/// However loud it is, a tree does not turn in fewer ticks than that; and it only listens for so long after
/// the ship last sang (2 s): what others send teaches it nothing.
pub const LEAVES_SOONEST: f32 = 240.0;
pub const LEAVES_LISTEN: u64 = 360;
/// How much of a big voice comes back from among the leaves, in their color.
pub const LEAVES_HOLD_BACK: f32 = 0.2;
/// How wide an orange tree in its tub is, in cells.
pub const TUB_WIDE: usize = 24;
/// A cricket sings every so many ticks (4 s), one blue ring of that height and so many waves.
pub const CRICKET_EVERY: u64 = 720;
pub const CRICKET_SINGS: (f32, f32) = (5.0, 10.0);

/// A hush, shut, damps waves by that much, less and less over so many cells at its edge; open, it takes such a
/// share of the other voice out of them, a solver step, by rings of two cells.
pub const HUSH_SWALLOWS: f32 = 0.2;
pub const HUSH_EDGE: f32 = 10.0;
pub const HUSH_TAKES: [f32; 4] = [0.04, 0.10, 0.22, 0.40];
/// It listens all round by pieces of its edge so many cells long, to waves so high, squared.
pub const HUSH_EAR: usize = 12;
pub const HUSH_HEARS: f32 = 0.001;
/// What is lower than this share of an answer at its loudest is only its echo.
pub const HUSH_ECHO: f32 = 0.12;
/// A voice has to be alone for so many ticks (0.15 s); then the other one goes by for that long (2 s).
pub const HUSH_WORD: u64 = 27;
pub const HUSH_STAYS: u64 = 360;
/// What the ship sang with both keys down is no word, nor so many ticks before and after it.
pub const HUSH_DEAF: (u64, u64) = (6, 60);
