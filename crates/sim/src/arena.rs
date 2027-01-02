// SPDX-License-Identifier: GPL-3.0-or-later
//! The game: seen from above, the player's ship flies around a map and
//! fires wave bursts from its two cannons (blue on the left, red on the
//! right; both together blend into green).
//!
//! On the map: scenery and mirrors, which reflect; the rock around the
//! adventure's path, which swallows most of the waves; breakable structures,
//! which absorb the shots near their color and break; exchangers, which
//! reflect waves of one color in another; triggers, which their color sets
//! off, and the doors they open (see `structure` for all of them); and,
//! played in waves, enemies that head for the ship and ram it (see `enemies`
//! and `waves`). Matching a structure's color is what breaks it.
//!
//! Shots are beams aimed by the player: low frequencies fan out wide (about
//! 120° at the longest wavelength), high frequencies go nearly straight
//! (about 22° at the shortest). See `weapon`.
//!
//! The visible map is surrounded by a hidden absorbing margin: waves leave
//! the map as if it were open ground, and the whole map is playable.
//! Positions are in map cells.
//!
//! On a map larger than the screen, waves live only in a window around the
//! player's view, and fade out past it; only that part of the map's waves is
//! kept in memory (see `medium`): the cost of a tick depends on the screen,
//! not on the map.

use crate::boss::Boss;
use crate::map::{Keeper, Map, MapError};
use crate::structure::{self, Absorbed, Motion, Rect, Structure};
use crate::tuning::{
    BOMBS_AT_START, BURST_AMPLITUDE, BURST_CYCLES, CANNON_MOUNTS, CANNON_RELOAD_PERIODS, CANNON_WAVELENGTHS,
    PLAYER_HULL, SHOT_LEVELS, UNIT_INERTIA, UNIT_SPEED, WAVE_STEPS_PER_TICK,
};
use crate::waves::Waves;

mod blocks;
mod bomb;
mod bosses;
mod charge;
mod chimes;
mod conches;
mod cranes;
mod crickets;
mod currents;
mod dens;
mod embers;
mod enemies;
mod eyes;
mod flow;
mod forgotten;
mod furnaces;
mod gauges;
mod glass;
mod hammers;
mod hand_lamp;
mod hands;
mod hollows;
mod hunt;
mod hush;
mod ice;
mod jaws;
mod knocks;
mod landing;
mod lanterns;
mod late;
mod leaves;
mod medium;
mod moths;
mod panes;
mod perches;
mod posts;
mod projectiles;
mod rings;
mod sand;
mod sparrows;
mod steps;
mod stones;
mod storm;
mod strikes;
mod trains;
mod vanes;
mod vats;
mod vines;
mod voices;
mod winds;

pub use bomb::{Bolt, Bomb};
pub use bosses::bells::BellLook;
pub(crate) use bosses::bells::{HIS as HIS_BELL, YOURS as YOUR_BELL, takes_cold};
pub(crate) use bosses::cart::Way;
pub use bosses::fair::FairSight;
pub(crate) use bosses::flock::Shape;
pub use bosses::garden::{Eyes, GardenSight};
pub use bosses::holds::Whirl;
pub use bosses::kit::InTurn;
pub(crate) use bosses::kit::LAMPS;
pub use bosses::kite::KiteAct;
pub(crate) use bosses::lantern::pane_before;
pub(crate) use bosses::necks::NeckAct;
pub use bosses::net::Knot;
pub(crate) use bosses::net::first_mesh;
pub(crate) use bosses::runs::Run;
pub use bosses::silence::{
    Answer, DoorLamp, Flame, FlameLook, GnatLook, HeartLook, LampState, Plank, Question, SilenceSight, Wreck,
    WreckState,
};
pub(crate) use bosses::simoom::GAP;
pub use bosses::simoom::{Gust, WhirlOfSand};
pub(crate) use bosses::stinger::{STRUCK, UP};
pub use bosses::storms::StormSight;
pub use bosses::tails::TailLook;
pub(crate) use bosses::tails::{CRACK_CLIMBS, HEADS};
pub use bosses::wood::WoodSight;
pub use charge::Well;
pub use chimes::{Chime, Chimes};
pub use conches::{Conch, PEARLS, Shell};
pub use cranes::{Crane, Load};
pub use crickets::Cricket;
pub use currents::Current;
pub(crate) use dens::Tempo;
pub use dens::{Burrow, Den, Pack};
pub use embers::{Ember, EmberLook, Heat as EmberHeat, Temper, Tempered};
pub use eyes::Eye;
pub use forgotten::{Forgotten, ForgottenLook, Kind as ForgottenKind};
pub use furnaces::{Furnace, FurnaceLook};
pub use glass::Glass;
pub use hammers::Hammers;
pub use hand_lamp::{HandLamp, HandLampLook};
pub use hands::Hand;
pub use hollows::Hollow;
pub use hunt::ChangingErmine;
pub(crate) use hush::cell_of;
pub use hush::{Hush, HushLook, Voice};
pub use ice::{IceLook, Water};
pub use jaws::{Bite, Jaws};
pub(crate) use knocks::Talk;
pub use knocks::{Knocker, Knocking};
pub use lanterns::Lantern;
pub use late::{Late, Moment};
pub use leaves::{Kind as LeavesKind, Leaves, LeavesLook};
pub use moths::{Flight, Moth};
pub use panes::Pane;
pub use posts::{Hearing, Post};
pub use projectiles::Projectile;
pub use rings::{Rings, Song};
pub use sand::{Dust, Sand, SandLook, SandState};
pub use sparrows::{Flock, SPARROWS};
pub use steps::Step;
pub use stones::{Heat, Stone};
pub use storm::{Lead, LeadLook, Storm};
pub use strikes::{Strike, Zone};
pub use trains::{Train, TrainLook, Wagon, smooth};
pub(crate) use vanes::SWEEPS;
pub use vanes::{ARROW, Gusts, Kind as VaneKind, Vane};
pub use vats::{Vat, is_close};
pub use vines::Vine;
pub use winds::Wind;

use crate::weapon::{beam_aperture, shot_strength, shot_wavelength};
use crate::{Burst, MIN_PERIOD, SPEED, WaveField};
use flow::FlowField;
use medium::Medium;

/// Half-size of a unit's body, in cells: walls keep it at that distance.
pub const UNIT_RADIUS: f32 = 3.0;
/// How far ahead of a unit's center its beams start, in cells: at the
/// ship's nose.
const MUZZLE: f32 = UNIT_RADIUS + 1.5;
/// How far from a wall an exchanger's burst starts at least, in cells.
const WALL_CLEARANCE: usize = 4;
/// Step used to pull the muzzle back from a wall, in cells.
const MUZZLE_STEP: f32 = 0.25;

/// What the player asks for during one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    /// Movement direction, any length (normalized here). (0, 0) stands still.
    pub move_dir: (f32, f32),
    /// The triggers held, one per cannon (left, right): a cannon fires
    /// whenever its trigger is held and it is not reloading, so holding a
    /// trigger fires continuously.
    pub fire: [bool; 2],
    /// Where the player aims, as a direction from the player (any length,
    /// for example toward the mouse). (0, 0) keeps the previous aim.
    pub aim: (f32, f32),
    /// Drops a bomb, if there is one left and none under way.
    pub bomb: bool,
    /// Takes the charge of the well that is there, or lets it go.
    pub action: bool,
}

/// What happened during one tick, for the display to react to. Positions
/// in map cells, like the rest of `Arena`'s interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Events {
    /// The shots fired this tick: none, one, or one per cannon.
    pub fired: Vec<Shot>,
    /// Those the late one fired again.
    pub fired_late: Vec<Shot>,
    /// Those one's image fired, beyond a glass.
    pub fired_beyond: Vec<Shot>,
    /// Structures that broke this tick, by index in `Arena::structures`.
    pub broken: Vec<usize>,
    /// Those of them that a bomb broke.
    pub bombed: Vec<usize>,
    /// Exchangers that sent out a burst this tick, by index too.
    pub exchanged: Vec<usize>,
    /// Triggers set off this tick, by index too.
    pub triggered: Vec<usize>,
    /// Doors that opened this tick, by index too.
    pub opened: Vec<usize>,
    /// Doors that shut again this tick, a gauge being too low or an iron hard, by index too.
    pub shut: Vec<usize>,
    /// Projectiles that a wave broke in flight this tick, as they were.
    pub shot_down: Vec<Projectile>,
    /// Projectiles that ended against a wall, or on the player, as they were.
    pub missed: Vec<Projectile>,
    /// The player was spat out of jaws this tick.
    pub spat: bool,
    /// Vats that spilled this tick, by index of their body.
    pub spilled: Vec<usize>,
    /// The color of each pearl a conch swallowed this tick, and of each wave one threw.
    pub swallowed: Vec<f32>,
    pub thrown: Vec<f32>,
    /// The colors locks in rings sang this tick.
    pub sung: Vec<f32>,
    /// Steps that went down this tick, or came up again (`false`), by number.
    pub stepped: Vec<(usize, bool)>,
    /// Stones of cranes and hammers that landed this tick, by index too.
    pub landed: Vec<usize>,
    /// What lamps and irons did this tick, by index of their body.
    pub tempered: Vec<(usize, Tempered)>,
    /// How many blocks of water froze this tick, and how many of ice melted.
    pub froze: usize,
    pub melted: usize,
    /// How many blocks of sand melted this tick, and how many of glass broke.
    pub melted_sand: usize,
    pub shattered: usize,
    /// How many blocks of hollow ground got wet this tick, and how many dried.
    pub rained: usize,
    pub dried: usize,
    /// How many times lightning was called this tick, and fell; the color of each horn it sounded.
    pub called: usize,
    pub bolts: usize,
    pub horns: Vec<f32>,
    /// Those the ice gave way under this tick, where they were.
    pub drowned: Vec<(f32, f32)>,
    /// How many knocks, or flashes, wait for as many back from now on; how many hollow trees called.
    pub knocked: u32,
    pub hollows_called: u32,
    /// How many trees of the garden took another color this tick; how many crickets sang.
    pub leaves_turned: u32,
    pub crickets_sang: u32,
    /// Furnaces that choked this tick, by index of their body.
    pub choked: Vec<usize>,
    /// The boss woke this tick: the player came into its room.
    pub boss_woke: bool,
    /// The player entered the room of a boss for the first time: it wakes up.
    pub boss_met: bool,
    /// The boss was beaten this tick.
    pub boss_beaten: bool,
    /// A bomb was dropped this tick; the one under way began to discharge.
    pub bomb_dropped: bool,
    pub bomb_burst: bool,
    /// The player won a bomb this tick.
    pub bomb_won: bool,
    /// A charge was taken from a well, or let go.
    pub taken: bool,
    pub let_go: bool,
    /// The player's ship was hit this tick: rammed, or struck by a boss.
    pub hit: bool,
    /// A wave of enemies came this tick: its number.
    pub wave: Option<u32>,
    /// The game ended this tick: the ship's hull is gone.
    pub game_over: bool,
}

/// What a door shows of something it waits for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    /// A wave of this color.
    Wave(f32),
    /// No wave: a pad that waits for a stone, or a ring that sings its color.
    Plain,
    /// A lamp, that has to burn or not to.
    Lamp { lit: bool },
    /// An iron to soften.
    Iron,
    /// A step to stand on, by its number among those of its room: as many marks on both.
    Step { marks: usize },
    /// A tree that knocks so many times, and wants as many back.
    Knocks { times: u32 },
}

/// A shot, as fired.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    /// The cannon that fired it: 0 left, 1 right.
    pub cannon: usize,
    /// Center of its source, in map cells (the cell it was fired from).
    pub at: (usize, usize),
    /// Wavelength in cells, within the weapon's range.
    pub wavelength: f32,
    /// Unit vector of its aim.
    pub aim: (f32, f32),
    /// How long it is emitted, in game ticks.
    pub duration: u64,
}

/// One of a unit's cannons: the wavelength it fires and its reload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cannon {
    wavelength: f32,
    /// Its reload, in periods of its wave.
    reload_periods: u32,
    /// How far left of the unit's axis it sits, in cells (negative: right).
    mount: f32,
    /// Tick at which it can fire again, and the length of its current
    /// reload (for the HUD gauge).
    ready_at: u64,
    reload: u64,
}

impl Cannon {
    /// A cannon firing `wavelength` (clamped to the weapon's range),
    /// `mount` cells left of the axis, reloading in `reload_periods`
    /// periods of its wave.
    fn new(wavelength: f32, mount: f32, reload_periods: u32) -> Self {
        Self { wavelength: shot_wavelength(wavelength), reload_periods, mount, ready_at: 0, reload: 0 }
    }

    /// The wavelength it fires, in cells.
    pub fn wavelength(&self) -> f32 {
        self.wavelength
    }

    /// Whether it can fire at `tick`.
    pub fn ready(&self, tick: u64) -> bool {
        tick >= self.ready_at
    }

    /// The tick it fired last at, if it did.
    pub(crate) fn fired_at(&self) -> Option<u64> {
        (self.reload > 0).then(|| self.ready_at - self.reload)
    }

    /// Reload left at `tick`, from 1 (just fired) to 0 (ready).
    pub fn reload_left(&self, tick: u64) -> f32 {
        if self.ready(tick) { 0.0 } else { (self.ready_at - tick) as f32 / self.reload as f32 }
    }
}

/// A unit on the map: the player's ship for now, with two cannons, left
/// and right of its aim (see `CANNON_WAVELENGTHS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unit {
    /// Column, from the map's left edge (continuous).
    pub x: f32,
    /// Row, from the map's top edge (continuous).
    pub y: f32,
    /// Unit vector it aims at.
    aim: (f32, f32),
    /// Velocity, in cells per tick: it changes gradually (inertia).
    velocity: (f32, f32),
    cannons: [Cannon; 2],
    /// Hits it can still take.
    hull: u32,
}

impl Unit {
    /// A unit at (x, y), aiming right, ready to fire.
    fn new((x, y): (f32, f32)) -> Self {
        let cannons =
            std::array::from_fn(|k| Cannon::new(CANNON_WAVELENGTHS[k], CANNON_MOUNTS[k], CANNON_RELOAD_PERIODS[k]));
        Self { x, y, aim: (1.0, 0.0), velocity: (0.0, 0.0), cannons, hull: PLAYER_HULL }
    }

    /// A point on the line of `cannon`, `forward` cells ahead of the
    /// unit's center along its aim (behind it if negative), in map cells.
    /// Left of the aim (dx, dy) is (dy, -dx), y pointing down.
    pub fn along_cannon(&self, cannon: usize, forward: f32) -> (f32, f32) {
        self.along(forward, self.cannons[cannon].mount)
    }

    /// The point `forward` cells ahead of the unit's center along its aim
    /// and `left` cells to its left, in map cells.
    pub fn along(&self, forward: f32, left: f32) -> (f32, f32) {
        let (dx, dy) = self.aim;
        (self.x + forward * dx + left * dy, self.y + forward * dy - left * dx)
    }

    /// Unit vector it aims at.
    pub fn aim(&self) -> (f32, f32) {
        self.aim
    }

    /// Hits it can still take; 0: the game is over.
    pub fn hull(&self) -> u32 {
        self.hull
    }

    /// Its velocity, in cells per tick.
    pub fn velocity(&self) -> (f32, f32) {
        self.velocity
    }

    /// Its cannons: left, right.
    pub fn cannons(&self) -> &[Cannon; 2] {
        &self.cannons
    }
}

/// Game ticks that `steps` solver steps take, rounded up (see
/// `WAVE_STEPS_PER_TICK`).
fn ticks_for(steps: u64) -> u64 {
    steps.div_ceil(WAVE_STEPS_PER_TICK)
}

/// The unit vector along `v`, if it has a usable direction (finite, not 0).
fn unit((x, y): (f32, f32)) -> Option<(f32, f32)> {
    let len = x.hypot(y);
    (len > 1e-6 && len.is_finite()).then(|| (x / len, y / len))
}

/// A cell of the skin of a structure: whose it is, its share of what the skin absorbs, and how the
/// ground there damps waves without it.
#[derive(Clone, Copy)]
struct SkinCell {
    at: (usize, usize),
    of: usize,
    share: f32,
    ground: f32,
}

/// The game state: wave field, map, structures and the player.
pub struct Arena {
    /// The waves, and which wavelength passes where: for the display, and
    /// for the structures' absorption.
    medium: Medium,
    /// Indices stay stable: a broken structure stays, marked broken.
    structures: Vec<Structure>,
    /// Size of the map, in cells.
    width: usize,
    height: usize,
    player: Unit,
    /// Map cells under the skin of a structure this tick: the ground there gets its own
    /// damping back before the next.
    skin_cells: Vec<(usize, usize)>,
    /// The boss of the map, if any, and what it was before the fight.
    boss: Option<Boss>,
    lair: Option<bosses::Lair>,
    /// What the boss fired, in flight.
    projectiles: Vec<Projectile>,
    /// The places it strikes.
    strikes: Vec<Strike>,
    winds: Vec<Wind>,
    /// What a boss of several bodies keeps as it moves them.
    moving: Option<bosses::Moving>,
    /// Whether the player already met the boss: it wakes up only once.
    knows_the_boss: bool,
    /// The tick until which nothing hurts the ship again: neither a boss nor those who
    /// live in a room.
    safe_until: u64,
    /// Where who holds the player holds them.
    held: Option<(f32, f32)>,
    /// The water that turns round a boss, said again every tick too.
    whirl: Option<Whirl>,
    /// The masts of a boss's room.
    masts: Vec<(f32, f32)>,
    /// The heaps of snow there, and who carries parts back from them.
    heaps: Vec<(f32, f32)>,
    porters: Vec<bosses::porters::Porter>,
    /// The light that goes with a boss; the color most fired by who fell before it last, and how
    /// many shots of each cannon were fired there since.
    light_of_a_boss: Option<medium::Glow>,
    fell_here: Option<usize>,
    fired_here: [u32; 2],
    net: bosses::net::Net,
    /// The hands of those that live in rooms.
    tails: Vec<hands::Tail>,
    /// The bombs left, and the one under way.
    bombs: u32,
    bomb: Option<Bomb>,
    /// Waves of enemies, if the game is played in waves (see `start_waves`).
    waves: Option<Waves>,
    /// The enemies that live in some of the rooms.
    dens: Vec<dens::Lived>,
    /// Where the packs of a field come from, in the survival mode.
    hunt: Option<hunt::Hunt>,
    /// The wells, and the tick each one is full again at.
    wells: Vec<(Well, u64)>,
    carried: Option<charge::Carried>,
    vanes: Vec<vanes::Turning>,
    moths: Vec<moths::Flying>,
    /// The eyes, and whether each was open a tick ago.
    eyes: Vec<(Eye, bool)>,
    furnaces: Vec<furnaces::Burning>,
    trains: Vec<trains::Running>,
    /// What keeps doors shut, and the lock each is for.
    keepers: Vec<(usize, Keeper)>,
    vats: Vec<Vat>,
    vines: Vec<vines::Growing>,
    jaws: Vec<(Jaws, Bite)>,
    cranes: Vec<cranes::Lifting>,
    chimes: Vec<chimes::Ringing>,
    hammers: Vec<hammers::Beating>,
    stones: Vec<stones::Cooling>,
    posts: Vec<posts::Listening>,
    flocks: Vec<sparrows::Flying>,
    lanterns: Vec<lanterns::Shining>,
    conches: Vec<conches::Swallowing>,
    embers: Vec<embers::Burning>,
    /// The water that can freeze, room by room.
    sheets: Vec<ice::Sheet>,
    /// Its sand, and the glass red makes of it.
    dunes: Vec<sand::Dune>,
    /// The ground lightning runs through, room by room.
    circuits: Vec<storm::Circuit>,
    /// The panes that go with the boss, for this tick.
    panes: Vec<Pane>,
    currents: Vec<Current>,
    /// Who does again what the player did, where the lamps of the fair burn.
    late: Late,
    /// The great glasses, and one's image in them.
    images: glass::Images,
    steps: Vec<steps::Stepped>,
    /// What is only there when it is called, and the lanterns that keep it there.
    wood: Vec<forgotten::Remembered>,
    /// The dark a boss carries, this tick: round where, and how far.
    dark: Option<((f32, f32), f32)>,
    hand_lamps: Vec<hand_lamp::Carried>,
    hollows: Vec<hollows::Humming>,
    /// The leaves of the garden, and whether waves are counted as they are there; its crickets.
    trees: Vec<leaves::Tree>,
    is_a_garden: bool,
    /// What is left of the Silence; which keys that fire are down, and when both were, from and to.
    hushes: Vec<hush::Hushed>,
    keys: [bool; 2],
    past: bosses::silence::Past,
    both_keys: std::collections::VecDeque<(u64, u64)>,
    /// The last tick a key that fires was down.
    sang_at: u64,
    /// Until when each cannon is silent: somebody took its voice; the point its two voices are parted about.
    silent_until: [u64; 2],
    parted: Option<(f32, f32)>,
    crickets: Vec<crickets::Caged>,
    /// The rooms where it is night.
    nights: Vec<Rect>,
    /// Whether a key that fires is down, for who counts them.
    key_down: bool,
    knockers: Vec<knocks::Asking>,
    rings: Vec<rings::Peeling>,
    /// Whether a beaten boss leaves a bomb.
    boss_leaves_a_bomb: bool,
    /// Game ticks so far (the field counts its own steps, more of them).
    tick: u64,
    /// The way to the player's ship, for the enemies heading for it, and
    /// how many times obstacles' cells changed (for it to follow).
    flow: FlowField,
    obstacle_changes: u64,
    /// Whether the waves stand still (tests).
    #[cfg(test)]
    no_waves: bool,
}

impl Arena {
    /// The game's map (see `Map::game`).
    pub fn new() -> Self {
        Self::from_map(&Map::game())
    }

    /// A one-screen map with the player at `start` and these structures.
    pub fn with_layout(start: (f32, f32), structures: &[Structure]) -> Self {
        Self::from_map(&Map::one_screen(start, structures.to_vec()))
    }

    /// A game on this map. Its structures must lie on the map and not
    /// overlap; the player must not start inside one.
    pub fn from_map(map: &Map) -> Self {
        Self::try_from_map(map).unwrap_or_else(|e| panic!("invalid map: {e}"))
    }

    /// A game on this map, or what is wrong with it (see `Map::check`).
    pub fn try_from_map(map: &Map) -> Result<Self, MapError> {
        map.check()?;
        let (width, height, start) = (map.width, map.height, map.start);
        let player = Unit::new(start);
        let mut arena = Self {
            medium: Medium::new((width, height), start),
            width,
            height,
            structures: Vec::new(),
            player,
            skin_cells: Vec::new(),
            boss: None,
            lair: None,
            projectiles: Vec::new(),
            strikes: Vec::new(),
            winds: Vec::new(),
            moving: None,
            knows_the_boss: false,
            safe_until: 0,
            held: None,
            whirl: None,
            masts: Vec::new(),
            heaps: Vec::new(),
            porters: Vec::new(),
            light_of_a_boss: None,
            fell_here: None,
            fired_here: [0; 2],
            net: Default::default(),
            tails: Vec::new(),
            bombs: BOMBS_AT_START,
            bomb: None,
            waves: None,
            dens: map.dens.iter().cloned().map(dens::Lived::new).collect(),
            hunt: None,
            wells: map.wells.iter().map(|&w| (w, 0)).collect(),
            carried: None,
            vanes: map.vanes.iter().map(|&v| vanes::Turning::new(v)).collect(),
            moths: Vec::new(),
            eyes: map.eyes.iter().map(|&e| (e, false)).collect(),
            keepers: map.keepers(),
            vats: map.vats.clone(),
            vines: map.vines.iter().map(|&v| vines::Growing::new(v)).collect(),
            jaws: map.jaws.iter().map(|&j| (j, Bite::Waits)).collect(),
            cranes: map.cranes.iter().cloned().map(cranes::Lifting::new).collect(),
            chimes: map.chimes.iter().cloned().map(chimes::Ringing::new).collect(),
            posts: map.posts.iter().map(|&p| posts::Listening::new(p)).collect(),
            flocks: map.flocks.iter().map(|&f| sparrows::Flying::new(f)).collect(),
            stones: map.stones.iter().map(|&s| stones::Cooling::new(s)).collect(),
            hammers: map.hammers.iter().map(|&h| hammers::Beating::new(h)).collect(),
            lanterns: Vec::new(),
            currents: map.currents.clone(),
            late: Late::new(&map.fairs),
            images: glass::Images::new(&map.glasses),
            steps: map.steps.iter().map(|&s| steps::Stepped::new(s)).collect(),
            dark: None,
            wood: map.forgotten.iter().map(|&f| forgotten::Remembered::new(f)).collect(),
            hand_lamps: map.hand_lamps.iter().map(|&l| hand_lamp::Carried::new(l)).collect(),
            hollows: map.hollows.iter().map(|&h| hollows::Humming::new(h)).collect(),
            trees: map.leaves.iter().map(|&l| leaves::Tree::new(l)).collect(),
            is_a_garden: map.is_a_garden,
            hushes: map.hushes.iter().map(|&h| hush::Hushed::new(h)).collect(),
            keys: [false; 2],
            past: Default::default(),
            both_keys: Default::default(),
            sang_at: 0,
            silent_until: [0; 2],
            parted: None,
            crickets: map.crickets.iter().map(|&c| crickets::Caged::new(c)).collect(),
            nights: map.nights.clone(),
            key_down: false,
            knockers: map.knockers.iter().map(|&k| knocks::Asking::new(k)).collect(),
            rings: map.rings.iter().cloned().map(rings::Peeling::new).collect(),
            conches: map.conches.iter().map(|&c| conches::Swallowing::new(c)).collect(),
            embers: map.embers.iter().map(|&e| embers::Burning::new(e)).collect(),
            sheets: map.waters.iter().map(ice::Sheet::new).collect(),
            dunes: map.sands.iter().map(sand::Dune::new).collect(),
            circuits: map.storms.iter().map(storm::Circuit::new).collect(),
            panes: Vec::new(),
            trains: map.trains.iter().cloned().map(trains::Running::new).collect(),
            furnaces: map.furnaces.iter().cloned().map(furnaces::Burning::new).collect(),
            boss_leaves_a_bomb: true,
            tick: 0,
            flow: FlowField::new((width, height)),
            obstacle_changes: 0,
            #[cfg(test)]
            no_waves: false,
        };
        for structure in &map.structures {
            arena.add_structure(structure.clone());
        }
        arena.add_moths(&map.moths);
        arena.add_lanterns(&map.lanterns);
        arena.restore_ice();
        arena.restore_sand();
        arena.link_the_circuits();
        arena.empty_the_jars();
        arena.forget_all();
        Ok(arena)
    }

    /// The part of the wave field kept in memory, around the player's
    /// view. For tools that inspect it (energy, bursts in flight).
    pub fn field(&self) -> &WaveField {
        self.medium.field()
    }

    /// Width of the map, in cells.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Height of the map, in cells.
    pub fn height(&self) -> usize {
        self.height
    }

    /// It is night in the room of the boss too, if it is in some room of its level.
    pub(crate) fn fall_the_night(&mut self, room: Rect) {
        if !self.nights.is_empty() {
            self.nights.push(room);
        }
    }

    /// The rooms where it is night: one sees what is near, and what waves touch.
    pub fn nights(&self) -> &[Rect] {
        &self.nights
    }

    /// Ticks since the game started.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// The structures on the map.
    pub fn structures(&self) -> &[Structure] {
        &self.structures
    }

    /// Breakable structures still standing, and how many there were.
    pub fn targets_left(&self) -> (usize, usize) {
        let breakable = || self.structures.iter().filter(|s| s.is_breakable());
        (breakable().filter(|s| !s.is_broken()).count(), breakable().count())
    }

    /// Whether a map cell is a wall.
    pub fn is_wall(&self, x: usize, y: usize) -> bool {
        let standing = |s: &Structure| !s.is_broken() && s.stops_waves() && s.covers_any((x, y, x + 1, y + 1));
        x < self.width
            && y < self.height
            // Far from the view, walls are not kept: ask the structures.
            && self.medium.wall(x, y).unwrap_or_else(|| self.structures.iter().any(standing))
    }

    /// Wavelength of the waves at a map cell: exact where one shot passes,
    /// a blend weighted by strength where shots overlap (see `Spectrum`).
    /// `None` where there is no wave.
    pub fn local_wavelength(&self, x: usize, y: usize) -> Option<f32> {
        assert!(x < self.width && y < self.height, "({x}, {y}) is off the map");
        self.medium.wavelength(x, y)
    }

    /// Goes through the waves of the map cells `xs` of row `y`, off the walls: the column, their value, and
    /// their wavelength (see `local_wavelength`). Much faster than asking cell by cell.
    pub fn waves_in_row(&self, y: usize, xs: (usize, usize), each: impl FnMut(usize, f32, f32)) {
        self.medium.waves_in_row(y, xs, each);
    }

    /// Wave value at a map cell.
    pub fn value(&self, x: usize, y: usize) -> f32 {
        assert!(x < self.width && y < self.height, "({x}, {y}) is off the map");
        self.medium.value(x, y)
    }

    /// The player.
    pub fn player(&self) -> &Unit {
        &self.player
    }

    /// Where a shot of `cannon` (0 left, 1 right) toward `aim` would
    /// start: the center of its source line, ahead of the cannon at the
    /// ship's nose, or closer to the ship when a wall is in the way (so a
    /// point-blank shot still fires). Map cells.
    pub fn muzzle(&self, cannon: usize, aim: (f32, f32)) -> (f32, f32) {
        let aim = unit(aim).unwrap_or(self.player.aim);
        self.muzzle_of(&Unit { aim, ..self.player }, cannon)
    }

    /// The same for any unit, where it aims.
    fn muzzle_of(&self, ship: &Unit, cannon: usize) -> (f32, f32) {
        let (dx, dy) = ship.aim;
        // The cannon, beside the axis, within the ship's body: always free.
        let (x, y) = ship.along_cannon(cannon, 0.0);
        // The source's back line, one cell behind its center, then lies
        // within the ship's body too.
        let steps = (MUZZLE / MUZZLE_STEP) as usize;
        (0..=steps)
            .map(|k| k as f32 * MUZZLE_STEP)
            .take_while(|&r| self.is_open(x + r * dx, y + r * dy))
            .last()
            .map_or((x, y), |r| (x + r * dx, y + r * dy))
    }

    /// The burst exchanger `i` sends, its source brought back toward the
    /// face if a wall stands before it: a slanted beam starts some way ahead,
    /// and must not start behind a wall. `None` if something covers the face
    /// itself (a structure passing by): the burst is lost.
    fn before_walls(&self, i: usize, burst: Burst) -> Option<Burst> {
        let (dx, dy) = structure::outward(self.structures[i].exchange()?.face);
        // The cell `k` cells back from the source, toward the face.
        let back = |k: usize| (burst.x as f32 + 0.5 - k as f32 * dx, burst.y as f32 + 0.5 - k as f32 * dy);
        let own = |(x, y): (f32, f32)| {
            let (x, y) = (x as usize, y as usize);
            self.structures[i].covers_any((x, y, x + 1, y + 1))
        };
        let ahead = (0..).find(|&k| own(back(k)))?;
        let open = (0..ahead).rev().take_while(|&k| self.is_open(back(k).0, back(k).1)).count();
        // Against a wall, a source would be smothered: a little before it,
        // its back line still clear of the exchanger itself.
        let k = if open == ahead { 0 } else { ahead - open.checked_sub(WALL_CLEARANCE)?.max(2) };
        let (x, y) = back(k);
        Some(Burst { x: x as usize, y: y as usize, ..burst })
    }

    /// Whether a point (map cells) is on the map and not in a wall.
    fn is_open(&self, x: f32, y: f32) -> bool {
        x >= 0.0 && y >= 0.0 && x < self.width as f32 && y < self.height as f32 && !self.is_wall(x as usize, y as usize)
    }

    /// Plays in waves of enemies drawn from `seed` (see `Waves`): the
    /// first comes after a short pause.
    pub fn start_waves(&mut self, seed: u64) {
        self.waves = Some(Waves::new(seed, self.tick()));
    }

    /// Plays in waves from `seed`, the first one coming now (tests: no
    /// need to wait for `WAVE_PAUSE`).
    #[cfg(test)]
    pub(crate) fn start_waves_now(&mut self, seed: u64) {
        self.waves = Some(Waves::due_at(seed, self.tick()));
    }

    /// The waves of enemies, if the game is played in waves.
    pub fn waves(&self) -> Option<&Waves> {
        self.waves.as_ref()
    }

    /// Adds `points` to the ship's hull (the Konami code), unless the game
    /// is over.
    pub fn add_hull(&mut self, points: u32) {
        if !self.is_over() {
            self.player.hull += points;
        }
    }

    /// The player comes from another arena: hull, bombs and aim, and puts the ship there, if that is
    /// not where it is.
    pub(crate) fn take_over(&mut self, from: &Arena, at: Option<(f32, f32)>) {
        let at = at.unwrap_or((self.player.x, self.player.y));
        self.player = Unit { aim: from.player.aim, hull: from.player.hull, ..Unit::new(at) };
        (self.bombs, self.bomb) = (from.bombs, None);
        self.safe_until = 0;
        self.follow_player();
        self.starts_anew();
    }

    /// The boss, once beaten, leaves no bomb: the way there gave one.
    pub(crate) fn boss_leaves_no_bomb(&mut self) {
        self.boss_leaves_a_bomb = false;
    }

    /// Puts the player's ship at a free place (map cells), as at the start
    /// of a game: hull full, at rest, ready to fire. The waves are gone; the
    /// structures stay as they are, doors open and triggers on, but for a
    /// boss still standing: it is back as before the fight.
    pub(crate) fn put_player(&mut self, at: (f32, f32)) {
        self.player = Unit { aim: self.player.aim, ..Unit::new(at) };
        // Trains go on from where they are, vats keep what they hold, lamps and irons are as
        // they were left.
        self.restore_boss();
        self.go_back_to_the_dens();
        self.let_the_vines_be();
        self.put_out_the_charge();
        self.late.forget();
        self.images.forget();
        self.still_the_vanes();
        self.call_the_moths_back();
        self.calm_the_furnaces();
        self.open_the_jaws();
        self.still_the_cranes();
        self.hush_the_chimes();
        self.rest_the_hammers();
        self.cool_the_stones();
        self.silence_the_posts();
        self.call_the_flocks_back();
        self.calm_the_storms();
        self.hang_the_lamps();
        self.hush_the_hollows();
        self.restore_the_leaves();
        self.give_the_voices_back();
        self.hush_the_crickets();
        self.forget_all();
        self.projectiles.clear();
        self.strikes.clear();
        self.winds.clear();
        self.bomb = None;
        self.safe_until = 0;
        self.held = None;
        self.whirl = None;
        self.medium = Medium::new((self.width, self.height), at);
        self.skin_cells.clear();
        self.restore_walls();
        // Once all that could be there went home.
        debug_assert!(self.fits(at.0, at.1), "no room for the ship at {at:?}");
    }

    /// Puts the player's ship elsewhere, nothing else changed.
    #[cfg(test)]
    pub(crate) fn move_player_to(&mut self, (x, y): (f32, f32)) {
        (self.player.x, self.player.y) = (x, y);
    }

    /// Gives the player's ship this velocity, as a blow does.
    #[cfg(test)]
    pub(crate) fn throw_player(&mut self, velocity: (f32, f32)) {
        self.player.velocity = velocity;
    }

    /// Takes hull points off the player's ship.
    #[cfg(test)]
    pub(crate) fn wound_player(&mut self, points: u32) {
        self.player.hull = self.player.hull.saturating_sub(points);
    }

    /// Breaks a structure at once, as waves would.
    pub(crate) fn break_part(&mut self, i: usize) {
        self.structures[i].fall();
        self.break_structure(i, &mut Events::default());
    }

    /// Damages a structure by this share of its strength.
    #[cfg(test)]
    pub(crate) fn wound_structure(&mut self, i: usize, share: f32) {
        self.structures[i].wound(share);
    }

    /// Has the boss of the kit stay where it is in its fight, for a while; and a part of it as new.
    #[cfg(test)]
    pub(crate) fn hold_the_step(&mut self) {
        if let Some(crate::boss::Mood::Fighting(crate::boss::Act::Kit(play))) = self.boss.as_mut().map(|b| &mut b.mood)
        {
            play.until = self.tick + 400;
        }
    }

    /// Structure `i` goes nowhere any more, or hardly.
    #[cfg(test)]
    pub(crate) fn still(&mut self, i: usize) {
        self.structures[i] = self.structures[i].clone().with_speed(0.0001);
    }

    /// The boss is beaten at once.
    #[cfg(test)]
    pub(crate) fn beat_the_boss(&mut self) {
        self.boss.as_mut().expect("a boss").mood = crate::boss::Mood::Beaten;
        self.win_a_bomb();
    }

    #[cfg(test)]
    pub(crate) fn make_whole(&mut self, i: usize) {
        self.structures[i].mend(1.0);
    }

    /// Whether the player met the boss, awake or not since.
    pub fn knows_the_boss(&self) -> bool {
        self.knows_the_boss
    }

    /// Whether the game is over: the ship's hull is gone. Nothing moves or
    /// fires any more; the waves under way still travel, fade, and may
    /// still break what they reach.
    pub fn is_over(&self) -> bool {
        self.player.hull == 0
    }

    /// Advances the game by one tick.
    pub fn step(&mut self, input: Input) -> Events {
        let mut events = Events::default();
        let tick = self.tick();
        self.key_down = (0..2).any(|k| input.fire[k] && !self.is_silent(k));
        if self.key_down {
            self.sang_at = tick;
        }
        let sings = [0, 1].map(|k| input.fire[k] && !self.is_silent(k));
        self.count_both_keys(sings, tick);
        if !self.is_over() {
            self.move_player(input.move_dir);
            // Before firing: a shot leaves from where the waves now live,
            // even if the ship was put elsewhere.
            self.follow_player();
            if let Some(aim) = unit(input.aim) {
                self.player.aim = aim;
            }
            for cannon in 0..self.player.cannons.len() {
                if input.fire[cannon] && !self.is_silent(cannon) && self.player.cannons[cannon].ready(tick) {
                    events.fired.push(self.fire(cannon, tick));
                    self.fired_here[cannon] += u32::from(self.in_the_lair());
                }
            }
            if input.bomb {
                self.drop_bomb(tick, &mut events);
            }
            if input.action {
                self.act(tick, &mut events);
            }
            self.run_late(tick, &mut events);
            self.keep_the_past([0, 1].map(|k| events.fired.iter().any(|s| s.cannon == k)));
            self.run_the_image(&mut events);
            for s in &mut self.structures {
                s.update_shield();
            }
            self.move_structures(tick, &mut events);
            // The blow first, then what comes down there: a boss that lands moves
            // whoever is under it.
            if !self.is_over() {
                self.run_strikes(&mut events);
            }
            if !self.is_over() {
                self.run_boss(tick, &mut events);
            }
            if !self.is_over() {
                self.run_projectiles(&mut events);
            }
            // Rammed to the end just now: no more ships nor waves.
            if !self.is_over() {
                self.run_generators();
                self.run_waves(tick, &mut events);
                self.run_dens(tick, &mut events);
                self.watch_the_field(tick, &events.fired);
                self.run_the_ermines(tick);
                self.run_trios();
                self.run_hands(tick);
                self.run_vanes(tick);
                self.run_moths(tick);
                self.run_eyes(&mut events);
                self.run_furnaces(tick);
                self.run_trains(tick, &mut events);
                self.run_vines(tick);
                self.run_jaws(tick, &mut events);
                self.run_cranes(tick, &mut events);
                self.run_chimes(tick);
                self.run_hammers(tick, &mut events);
                self.run_stones(&mut events);
                self.run_posts(tick, &events);
                self.run_flocks(tick, &mut events);
                self.run_lanterns();
                self.run_rings(tick, &mut events);
            }
        }
        self.run_charge(tick, &events);
        // Under way, it goes off even if the player fell.
        self.run_bomb(tick, &mut events);
        if !self.is_over() {
            self.run_storms(tick, &mut events);
        }
        // The waves move on `WAVE_STEPS_PER_TICK` solver steps; what each
        // structure absorbs over them adds up.
        let mut absorbed = vec![Absorbed::default(); self.structures.len()];
        #[cfg(test)]
        let steps = if self.no_waves { 0 } else { WAVE_STEPS_PER_TICK };
        #[cfg(not(test))]
        let steps = WAVE_STEPS_PER_TICK;
        let skins = self.skins();
        self.take_over_from_old_skins(&skins);
        for _ in 0..steps {
            let taken = self.apply_skins(&skins);
            for (total, step) in absorbed.iter_mut().zip(taken) {
                total.energy += step.energy;
                total.sideways += step.sideways;
                total.red += step.red;
                total.others += step.others;
            }
            self.medium.step();
            self.tint_the_waves();
            self.tint_by_the_panes();
            self.dress_the_waves();
            self.hush_the_waves();
        }
        self.tick += 1;
        // Out of its room, the player cannot hurt a boss, asleep or not.
        // Nor before it is up.
        let safe_boss = !self.in_the_lair() || self.boss.as_ref().is_some_and(|b| !b.is_awake());
        let sheltered: Vec<bool> = (0..self.structures.len())
            .map(|i| self.structures[i].is_of_a_boss() && (safe_boss || self.is_sheltered(i)))
            .collect();
        for (i, absorbed) in absorbed.into_iter().enumerate() {
            if sheltered[i] {
                // Nothing more, but it no longer shakes from what it took.
                self.structures[i].rest();
                continue;
            }
            let absorbed = self.felt_by_the_boss(i, absorbed);
            let absorbed = self.felt_in_the_field(i, absorbed);
            if self.structures[i].absorb(absorbed) {
                self.break_structure(i, &mut events);
            }
            let burst = self.structures[i].discharge();
            if let Some(burst) = burst.and_then(|b| self.before_walls(i, b)) {
                self.medium.emit(burst);
                events.exchanged.push(i);
            }
            if self.structures[i].switch_on(tick) {
                events.triggered.push(i);
                self.peel(i);
            }
        }
        self.wear_boss(&mut events);
        for k in 0..events.triggered.len() {
            let i = events.triggered[k];
            match self.structures[i].as_trigger() {
                Some(trigger) => self.open_doors(trigger.lock, &mut events),
                // A gong is its own door.
                None => {
                    self.open_door(i);
                    events.opened.push(i);
                }
            }
        }
        self.run_the_half_masks(tick);
        self.run_steps(tick, &mut events);
        self.run_hand_lamps();
        self.run_hollows(tick, &mut events);
        self.run_leaves(tick, &mut events);
        self.run_hushes(tick);
        self.run_crickets(&mut events);
        self.run_forgotten(tick, &mut events);
        self.run_knockers(self.key_down, tick, &mut events);
        self.run_ice(&mut events);
        self.run_sand(&mut events);
        self.run_embers(tick, &mut events);
        self.feed_the_furnaces(&mut events);
        self.run_vats(tick, &mut events);
        self.run_conches(tick, &mut events);
        self.run_gauges(tick, &mut events);
        events
    }

    /// Whether this is an iris, a vine, a stone or a sparrow of a room where the player is not.
    pub fn is_of_another_room(&self, s: &Structure) -> bool {
        let eyes = self.eyes.iter().map(|(e, _)| (e.iris, e.room));
        let vines = self.vines.iter().map(|g| (g.vine.body, g.vine.room));
        let all = eyes.chain(vines).chain(self.map_stones().map(|s| (s.body, s.room)));
        let sparrow = |f: &sparrows::Flying| {
            (f.flock.first..f.flock.first + SPARROWS).map(|i| (i, f.flock.room)).collect::<Vec<_>>()
        };
        let mut all = all.chain(self.flocks.iter().flat_map(sparrow));
        all.any(|(i, room)| std::ptr::eq(&self.structures[i], s) && !self.is_in(room))
    }

    /// The triggers set off less than so many ticks ago: their number, and since when.
    pub fn set_off_since(&self, ticks: u64) -> impl Iterator<Item = (usize, u64)> + '_ {
        let age = |s: &Structure| s.on_since().map(|at| self.tick.saturating_sub(at));
        let ages = self.structures.iter().enumerate().filter_map(move |(i, s)| Some((i, age(s)?)));
        ages.filter(move |&(_, age)| age < ticks)
    }

    /// What keeps a lock shut, by number, and whether each is done with.
    pub(crate) fn keepers_of(&self, lock: usize) -> impl Iterator<Item = (Keeper, bool)> + '_ {
        let keepers = self.keepers.iter().filter(move |(l, _)| *l == lock);
        keepers.map(|&(_, keeper)| (keeper, self.states_of(keeper).iter().all(|(_, on)| *on)))
    }

    /// Where what keeps a door shut is: nowhere for those who live there.
    pub(crate) fn place_of(&self, keeper: Keeper) -> Option<(f32, f32)> {
        let body = match keeper {
            Keeper::Trigger(i) | Keeper::Stone(i) => i,
            Keeper::Eye(k) => self.eyes[k].0.iris,
            Keeper::Furnace(k) => self.furnaces[k].furnace.body,
            Keeper::Vat(k) => self.vats[k].body,
            Keeper::Ember(k) => self.embers[k].body(),
            Keeper::Flock(k) => return Some(self.flocks[k].flock.at),
            Keeper::Pad(k, pad) => return Some(structure::middle(self.cranes[k].crane.pads[pad].0)),
            Keeper::Step(k) => return Some(self.place_of_step(k)),
            Keeper::Knocker(k) => self.body_of_knocker(k),
            Keeper::Den(_) => return None,
        };
        Some(self.structures[body].center())
    }

    /// What a lock waits for, by number: what each of its triggers shows of itself and whether
    /// it is done with, then all else that keeps it shut.
    pub fn lock(&self, lock: usize) -> impl Iterator<Item = (Sign, bool)> + '_ {
        let keepers = self.keepers.iter().filter(move |(l, _)| *l == lock);
        keepers.flat_map(|&(_, keeper)| self.states_of(keeper))
    }

    /// What a keeper shows of itself, and whether it is done, once or several times.
    fn states_of(&self, keeper: Keeper) -> Vec<(Sign, bool)> {
        match keeper {
            Keeper::Trigger(i) if self.is_in_rings(i) => self.states_of_rings(i),
            Keeper::Trigger(i) => {
                let s = &self.structures[i];
                vec![(s.as_trigger().map_or(Sign::Plain, |t| Sign::Wave(t.color)), s.is_on())]
            }
            Keeper::Den(k) => self.packs_of(&self.dens[k]).map(|(color, dead)| (Sign::Wave(color), dead)).collect(),
            Keeper::Eye(k) => vec![(Sign::Wave(SHOT_LEVELS[2]), self.structures[self.eyes[k].0.iris].is_broken())],
            Keeper::Furnace(k) => {
                let f = &self.furnaces[k];
                vec![(f.furnace.colors.last().map_or(Sign::Plain, |&c| Sign::Wave(c)), f.is_choked())]
            }
            // Blue and red, each as its column is right: what to pour.
            Keeper::Vat(k) => self.right_columns(k).map(|(color, right)| (Sign::Wave(color), right)).into(),
            Keeper::Ember(k) => vec![self.state_of_ember(k)],
            Keeper::Flock(k) => {
                let color = self.structures[self.flocks[k].flock.first].color();
                vec![(color.map_or(Sign::Plain, Sign::Wave), self.flocks[k].done)]
            }
            Keeper::Stone(i) => vec![(Sign::Wave(SHOT_LEVELS[2]), self.structures[i].is_broken())],
            Keeper::Pad(k, pad) => vec![(Sign::Plain, self.cranes[k].set[pad])],
            Keeper::Step(k) => vec![(Sign::Step { marks: self.marks_of(k) }, self.holds_its_door(k))],
            Keeper::Knocker(k) => {
                let (times, done) = self.state_of_knocker(k);
                vec![(Sign::Knocks { times }, done)]
            }
        }
    }

    /// Something a lock waits for just happened: opens its doors if it was the last one
    /// missing.
    fn open_doors(&mut self, lock: usize, events: &mut Events) {
        if self.lock(lock).any(|(_, on)| !on) {
            return;
        }
        for d in 0..self.structures.len() {
            if self.structures[d].door_lock() == Some(lock) && !self.structures[d].is_broken() {
                self.open_door(d);
                events.opened.push(d);
            }
        }
    }

    fn open_door(&mut self, d: usize) {
        self.clear_cells(d);
        self.structures[d].open();
    }

    /// Opens all the doors, whatever their triggers.
    pub(crate) fn open_every_door(&mut self) {
        for d in 0..self.structures.len() {
            if self.structures[d].is_door() && !self.structures[d].is_broken() {
                self.open_door(d);
            }
        }
        // For good.
        let tick = self.tick;
        self.structures.iter_mut().filter(|s| s.is_gauge()).for_each(|g| g.seal(tick));
        self.let_all_steps_be();
        self.let_the_embers_be();
    }

    /// Keeps the waves around the player's view (see `Medium::follow`).
    /// When the part of the map kept in memory moves, puts its walls back;
    /// the skins' damping is set again every step (see `apply_skins`).
    fn follow_player(&mut self) {
        if self.medium.follow((self.player.x, self.player.y)) {
            self.skin_cells.clear();
            self.restore_walls();
        }
    }

    /// Makes walls of the standing structures in the part of the map kept.
    fn restore_walls(&mut self) {
        for s in self.structures.iter().filter(|s| !s.is_broken() && s.stops_waves()) {
            self.medium.restore_walls(s);
        }
        self.restore_ice();
        self.restore_sand();
    }

    /// Moves the mobile structures one tick: patrols along their way, and
    /// seekers toward the player's ship (see `seek`). A patrol whose way is
    /// blocked (by another structure or the player) waits, then turns back
    /// (see `Structure::blocked`).
    fn move_structures(&mut self, tick: u64, events: &mut Events) {
        if self.structures.iter().any(|s| matches!(s.motion(), Motion::Seek { .. }) && !s.is_broken()) {
            let mut water = self.open_water();
            water.extend(self.heaps_of_sand());
            let obstacles = (&self.structures[..], &water[..]);
            let hunted = (self.player.x, self.player.y);
            self.flow.update((hunted, self.late_at()), tick, obstacles, self.obstacle_changes);
        }
        for i in 0..self.structures.len() {
            // Rammed to the end: nothing moves any more.
            if self.is_over() {
                break;
            }
            if self.waits_for_the_player(i) {
                continue;
            }
            if self.structures[i].seek_step_due() {
                self.seek(i, events);
                continue;
            }
            let Some(next) = self.structures[i].advance_patrol() else { continue };
            let s = &self.structures[i];
            let others_clear =
                self.structures.iter().enumerate().all(|(j, o)| j == i || o.is_broken() || !s.overlaps_at(next, o));
            if !others_clear || s.covers_any_at(next, self.player_cells()) {
                self.structures[i].blocked();
                continue;
            }
            self.clear_cells(i);
            self.structures[i].move_on();
            self.fill_cells(i);
        }
    }

    /// The cells the player's body touches.
    fn player_cells(&self) -> Rect {
        let Unit { x, y, .. } = self.player;
        let r = UNIT_RADIUS;
        let left = (x - r).floor().max(0.0) as usize;
        let top = (y - r).floor().max(0.0) as usize;
        (left, top, (x + r).floor() as usize + 1, (y + r).floor() as usize + 1)
    }

    /// The cells of all skins within the waves' reach, in the same order every run (determinism), those
    /// that share a cell one after the other. Nothing of it changes while the waves of a tick move on.
    fn skins(&self) -> Vec<SkinCell> {
        // Only where waves may pass meanwhile: elsewhere there is nothing to absorb.
        let (area, deep) = (self.medium.live_in(WAVE_STEPS_PER_TICK), self.counts_by_height());
        let mut cells = Vec::new();
        for (of, s) in self.structures.iter().enumerate() {
            // What waves cannot hurt for now reflects them.
            if !s.absorbs() || (s.is_of_a_boss() && self.is_sheltered(of)) {
                continue;
            }
            let open = s.skin(area, deep).filter(|&(x, y, _)| !self.is_wall(x, y));
            cells.extend(open.map(|(x, y, share)| SkinCell { at: (x, y), of, share, ground: 0.0 }));
        }
        // By cell, then by whose it is, in one number: there are thousands to sort.
        cells.sort_unstable_by_key(|c| (c.at.0 as u64) << 48 | (c.at.1 as u64) << 32 | c.of as u64);
        for c in &mut cells {
            c.ground = self.ground_damping(c.at);
        }
        cells
    }

    /// Gives the ground its own damping back where skins set it, and remembers where these will.
    fn take_over_from_old_skins(&mut self, skins: &[SkinCell]) {
        // Skins only lie on the map, never in the absorbing margin around
        // it: clearing their damping leaves the margin's alone.
        for (x, y) in std::mem::take(&mut self.skin_cells) {
            self.medium.set_damping(x, y, self.ground_damping((x, y)));
        }
        self.skin_cells.extend(skins.chunk_by(|a, b| a.at == b.at).map(|c| c[0].at));
    }

    /// Sets the absorbing skin of every breakable structure for a step of the waves,
    /// each skin cell absorbing according to the wavelength passing there,
    /// and returns what each structure is about to absorb. Where skins
    /// overlap, a cell belongs to the structure that absorbs most there.
    fn apply_skins(&mut self, skins: &[SkinCell]) -> Vec<Absorbed> {
        let is_lit = self.medium.is_lit();
        let mut absorbed = vec![Absorbed::default(); self.structures.len()];
        for shared in skins.chunk_by(|a, b| a.at == b.at) {
            let SkinCell { at: (x, y), ground, .. } = shared[0];
            let Some(own) = self.medium.own_wavelength(x, y) else {
                self.medium.set_damping(x, y, ground);
                continue;
            };
            // Of those that share a cell, the one that absorbs most: what it damps, which one it is, and
            // the wavelength this one is taken for.
            let mut most = (0.0, 0, own);
            for c in shared {
                let s = &self.structures[c.of];
                // The light of a lantern adds to what a wave can do, and takes nothing from it.
                let lit = if is_lit && !s.is_pure() { self.medium.wavelength(x, y).unwrap_or(own) } else { own };
                let wavelength = if s.absorption(lit) > s.absorption(own) { lit } else { own };
                let damping = s.absorption(wavelength) * c.share;
                most = if damping > most.0 { (damping, c.of, wavelength) } else { most };
            }
            let (damping, i, wavelength) = most;
            if damping <= 0.0 {
                self.medium.set_damping(x, y, ground);
                continue;
            }
            let velocity = self.motion_at((x, y), own);
            let taken = self.structures[i].split((velocity, own, damping), wavelength);
            absorbed[i].energy += taken.energy;
            absorbed[i].red += taken.red;
            absorbed[i].others += taken.others;
            if let Some(e) = self.structures[i].exchange() {
                let slope = self.medium.slope(x, y, e.along());
                absorbed[i].sideways += structure::sideways(velocity, slope, own, damping);
            }
            self.medium.set_damping(x, y, damping);
        }
        absorbed
    }

    /// Moves the ship one tick: its velocity eases toward full speed along
    /// `dir` (toward rest with no direction), then it moves by it. Each
    /// axis is tried on its own, so pushing diagonally into a wall slides
    /// along it; an axis blocked by a wall loses its speed.
    fn move_player(&mut self, dir: (f32, f32)) {
        if let Some((x, y)) = self.held {
            // Drawn there, over whatever is in the way.
            const DRAWN: f32 = 0.2;
            self.player.x += DRAWN * (x - self.player.x);
            self.player.y += DRAWN * (y - self.player.y);
            self.player.velocity = (0.0, 0.0);
            return;
        }
        let (kept, (wx, wy)) = self.flight();
        let speed = UNIT_SPEED * kept;
        let (tx, ty) = unit(dir).map_or((0.0, 0.0), |(x, y)| (x * speed, y * speed));
        let (tx, ty) = (tx + wx, ty + wy);
        let ease = 1.0 / UNIT_INERTIA;
        let (vx, vy) = self.player.velocity;
        let (dx, dy) = (vx + (tx - vx) * ease, vy + (ty - vy) * ease);
        // Each way on its own: a key held across a blow is not flying out.
        let dx = if self.is_thrown_out((dx, 0.0), dir) { 0.0 } else { dx };
        let dy = if self.is_thrown_out((0.0, dy), dir) { 0.0 } else { dy };
        let Unit { x, y, .. } = self.player;
        let dx = if self.fits(x + dx, y) { dx } else { 0.0 };
        self.player.x += dx;
        let x = self.player.x;
        let dy = if self.fits(x, y + dy) { dy } else { 0.0 };
        self.player.y += dy;
        self.player.velocity = (dx, dy);
    }

    /// Whether a unit's body fits at (x, y): on the map, off the walls and the ditches.
    /// Samples one point per cell across the body, so even one-cell walls
    /// are caught.
    pub(crate) fn fits(&self, x: f32, y: f32) -> bool {
        let r = UNIT_RADIUS;
        if x - r < 0.0 || y - r < 0.0 || x + r >= self.width as f32 || y + r >= self.height as f32 {
            return false;
        }
        let body = ((x - r) as usize, (y - r) as usize, (x + r) as usize + 1, (y + r) as usize + 1);
        if self.is_over_water(body)
            || self.is_in_sand(body)
            || self.is_in_a_pane(body)
            || self.structures.iter().any(|s| s.is_ditch() && !s.is_broken() && s.covers_any(body))
        {
            return false;
        }
        let steps = (2.0 * r).ceil() as usize;
        (0..=steps).all(|j| {
            (0..=steps).all(|i| {
                let px = x - r + 2.0 * r * i as f32 / steps as f32;
                let py = y - r + 2.0 * r * j as f32 / steps as f32;
                !self.is_wall(px as usize, py as usize)
            })
        })
    }

    /// Fires `cannon` at `tick`. The burst stays where it was fired while
    /// the ship moves on (see the open questions in docs/ROADMAP.md).
    fn fire(&mut self, cannon: usize, tick: u64) -> Shot {
        let shot = self.shoot(self.whose_cannon(cannon), cannon, false);
        // Ready again after its reload: whole periods of its wave, in solver
        // steps, rounded up to whole ticks.
        let c = &mut self.player.cannons[cannon];
        let steps = ((shot.wavelength / SPEED).max(MIN_PERIOD) * c.reload_periods as f32).ceil() as u64;
        c.reload = ticks_for(steps);
        c.ready_at = tick + c.reload;
        shot
    }

    /// The shot of a cannon of this ship, from where it is: the wave alone, troughs for crests if
    /// `upside_down`.
    fn shoot(&mut self, ship: Unit, cannon: usize, upside_down: bool) -> Shot {
        let (aim, wavelength) = (ship.aim, ship.cannons[cannon].wavelength);
        let muzzle = self.muzzle_of(&ship, cannon);
        let x = (muzzle.0.max(0.0) as usize).min(self.width - 1);
        let y = (muzzle.1.max(0.0) as usize).min(self.height - 1);
        let burst = Burst {
            amplitude: BURST_AMPLITUDE * shot_strength(wavelength) * if upside_down { -1.0 } else { 1.0 },
            cycles: BURST_CYCLES,
            ..Burst::beam(x, y, wavelength, aim, beam_aperture(wavelength))
        };
        self.medium.emit(burst);
        Shot { cannon, at: (x, y), wavelength, aim, duration: ticks_for(burst.duration()) }
    }

    /// Puts a structure on the map (checked by `Map::check`).
    pub(crate) fn add_structure(&mut self, structure: Structure) {
        // A part of a boss may only come later: broken until then.
        let stands = !structure.is_broken();
        let taken = |s: &Structure| !s.is_broken() && s.overlaps(&structure);
        debug_assert!(!stands || !self.structures.iter().any(taken), "unchecked map");
        self.structures.push(structure);
        if stands {
            self.fill_cells(self.structures.len() - 1);
        }
    }

    /// Makes structure `i`'s cells walls, where it is now, unless waves go over or
    /// under it.
    fn fill_cells(&mut self, i: usize) {
        if self.structures[i].stops_waves() {
            self.set_walls(i, true);
        }
    }

    /// Frees structure `i`'s cells, where it is now: none of them in the air, those under it are
    /// others'.
    fn clear_cells(&mut self, i: usize) {
        if !self.structures[i].is_aloft() {
            self.set_walls(i, false);
        }
    }

    /// The same for one that is gone from there, alone: what it was over has its cells back.
    fn give_cells_back(&mut self, i: usize) {
        self.clear_cells(i);
        let was = self.structures[i].bounds();
        self.fill_those_under(i, was);
    }

    /// All that stands there, but for structure `i`, has its cells.
    fn fill_those_under(&mut self, i: usize, was: Rect) {
        let under = |s: &Structure| !s.is_broken() && crate::structure::rects_overlap(s.bounds(), was);
        let under: Vec<usize> = (0..self.structures.len()).filter(|&j| j != i && under(&self.structures[j])).collect();
        for j in under {
            if self.structures[j].surface().is_empty() {
                self.fill_cells(j);
            } else {
                // The rock absorbs: its surface is there already.
                self.medium.mark_walls(&self.structures[j]);
            }
        }
    }

    fn set_walls(&mut self, i: usize, wall: bool) {
        let structure = &self.structures[i];
        // The flow field follows the obstacles: a change to their cells
        // (appearing, moving, breaking) has it work them out again.
        if flow::blocks_enemies(structure) {
            self.obstacle_changes += 1;
        }
        self.medium.set_walls(structure, wall);
    }
}

impl Default for Arena {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Shape;
    use crate::footprint::Footprint;
    use crate::footprint::Side;
    use crate::map::{SCREEN_HEIGHT, SCREEN_WIDTH, view};
    use crate::path_gen;
    use crate::rng::Rng;
    use crate::tuning::{VIOLET, WAVE_PAUSE};
    use crate::waves::{self, EnemyKind};
    use crate::weapon::{LONGEST_WAVELENGTH, MAX_SHOT_WAVELENGTH, MIN_SHOT_WAVELENGTH};
    use medium::MARGIN;

    /// The version 1 map, as scenery: tests of movement and shots that do
    /// not depend on the game's current map.
    const V1_START: (f32, f32) = (48.0, 100.0);
    const V1_RECTS: [Rect; 3] = [(240, 40, 252, 70), (259, 90, 272, 112), (240, 130, 252, 160)];

    fn v1() -> Vec<Structure> {
        V1_RECTS.iter().map(|&r| Structure::scenery(r)).collect()
    }

    fn v1_arena() -> Arena {
        Arena::with_layout(V1_START, &v1())
    }

    /// Game ticks for `steps` solver steps (waves move on several steps a
    /// tick): for tests that wait for waves to get somewhere.
    fn ticks(steps: usize) -> usize {
        ticks_for(steps as u64) as usize
    }

    /// Sets the left cannon to `wavelength` (tests fire any wavelength,
    /// not only the cannons' own) and holds its trigger for one tick.
    fn fire_with(a: &mut Arena, wavelength: f32, aim: (f32, f32)) -> Events {
        a.player.cannons[0].wavelength = Cannon::new(wavelength, 0.0, 3).wavelength;
        a.step(Input { fire: [true, false], aim, ..Input::default() })
    }

    /// Whether the walls in `area` are exactly the cells of the standing
    /// structures.
    fn walls_match_structures(a: &Arena, area: Rect) -> bool {
        let covered: std::collections::BTreeSet<_> =
            a.structures().iter().filter(|s| !s.is_broken()).flat_map(|s| s.cells()).collect();
        let (x0, y0, x1, y1) = area;
        (y0..y1).all(|y| (x0..x1).all(|x| a.is_wall(x, y) == covered.contains(&(x, y))))
    }

    #[test]
    fn shapes_move_into_hollows_and_break_cell_for_cell() {
        use crate::footprint::Footprint;
        // A U, open at the top, 30 by 30 with arms 6 thick.
        let u_cells =
            (0..30).flat_map(|y| (0..30).map(move |x| (x, y))).filter(|&(x, y)| !(6..24).contains(&x) || y >= 24);
        let (u, _) = Footprint::from_cells(u_cells).unwrap();
        // A block above it, patrolling down into its hollow, farther than
        // the hollow goes.
        let block =
            Structure::breakable((110, 20, 120, 30), 24.0).with_strength(1e9).patrolling((0, 70)).with_speed(1.0);
        // An L to break, in the line of fire.
        let l = Footprint::from_rows(&["#.....", "#.....", "######"]).unwrap();
        let l = Structure::breakable_shaped((200, 140), l, 15.0).with_strength(1e-6);
        // A rock in the L's corner, inside its box: breaking the L must not
        // free it.
        let rock = Structure::scenery((203, 140, 205, 142));
        let mut a = Arena::with_layout((40.0, 150.0), &[Structure::scenery_shaped((100, 60), u), block, l, rock]);
        assert!(walls_match_structures(&a, (190, 130, 215, 150)));
        let mut deepest = 0;
        for _ in 0..120 {
            a.step(Input::default());
            deepest = deepest.max(a.structures()[1].bounds().1);
            assert!(
                walls_match_structures(&a, (90, 10, 140, 100)),
                "walls differ from the shapes at tick {}",
                a.tick()
            );
        }
        // Down the hollow (y 60 to 84) to the U's bottom arm.
        assert_eq!(deepest, 74, "the block stops on the U's bottom arm");
        // Fire at the L until it breaks: only its own cells are freed.
        let mut broken = false;
        for _ in 0..600 {
            broken |= fire_with(&mut a, 15.0, (1.0, -0.05)).broken.contains(&2);
        }
        assert!(broken, "the L should break");
        assert!(walls_match_structures(&a, (190, 130, 215, 150)));
        assert!(a.is_wall(203, 140), "the rock in the L's corner stays");
        assert!(walls_match_structures(&a, (90, 10, 140, 100)));
    }

    fn scenery(rects: &[Rect]) -> Vec<Structure> {
        rects.iter().map(|&r| Structure::scenery(r)).collect()
    }

    fn moving(dir: (f32, f32)) -> Input {
        Input { move_dir: dir, ..Input::default() }
    }

    #[test]
    fn shots_go_where_the_player_aims() {
        // Aim up: strong wave above the player, almost nothing below.
        let mut a = Arena::with_layout((160.0, 100.0), &v1());
        fire_with(&mut a, 16.0, (0.0, -1.0));
        let (mut above, mut below) = (0.0f32, 0.0f32);
        for _ in 0..300 {
            a.step(Input::default());
            above = above.max(a.value(160, 40).abs());
            below = below.max(a.value(160, 160).abs());
        }
        assert!(above > 0.1, "above {above}");
        assert!(below < 0.05 * above, "above {above}, below {below}");
    }

    #[test]
    fn aim_is_kept_when_no_direction_is_given() {
        let mut a = v1_arena();
        a.step(Input { aim: (0.0, 3.0), ..Input::default() });
        a.step(Input::default());
        a.step(Input { aim: (f32::INFINITY, 0.0), ..Input::default() });
        assert_eq!(a.player().aim(), (0.0, 1.0));
    }

    /// Field energy after `ticks` ticks of one shot fired by a player at
    /// `player`, aiming `aim`.
    fn shot_energy(player: (f32, f32), aim: (f32, f32), wavelength: f32, ticks: usize) -> f32 {
        let mut a = Arena::with_layout(player, &v1());
        fire_with(&mut a, wavelength, aim);
        for _ in 0..ticks {
            a.step(Input::default());
        }
        a.field().energy()
    }

    #[test]
    fn point_blank_shots_still_fire() {
        // Flush against the left face of the first structure (x = 240),
        // aiming at it, straight or at an angle.
        let flush = (240.0 - UNIT_RADIUS - 0.05, 55.0);
        for aim in [(1.0, 0.0), (1.0, 0.5), (1.0, -0.5)] {
            for wavelength in [MIN_SHOT_WAVELENGTH, MAX_SHOT_WAVELENGTH] {
                // Compared with the same shot in the open, as long as the
                // shot itself: up close, much of it hits the wall at once.
                let ticks = ticks((6.0 * wavelength) as usize);
                let energy = shot_energy(flush, aim, wavelength, ticks);
                let open = shot_energy((100.0, 100.0), aim, wavelength, ticks);
                assert!(energy > 0.15 * open, "aim {aim:?}, λ {wavelength}: energy {energy} vs {open} in the open");
            }
        }
    }

    #[test]
    fn muzzle_stays_out_of_walls_and_at_the_tip_in_the_open() {
        let a = v1_arena();
        let p = *a.player();
        // Aiming up, the left cannon is on the left, the right one on the
        // right, both at the nose.
        for (cannon, side) in [(0, -CANNON_MOUNTS[0]), (1, -CANNON_MOUNTS[1])] {
            let open = a.muzzle(cannon, (0.0, -1.0));
            let at_tip = (open.0 - p.x - side).abs() < 1e-4 && (p.y - open.1 - MUZZLE).abs() < 1e-4;
            assert!(at_tip, "cannon {cannon}: {open:?}");
        }
        let a = Arena::with_layout((240.0 - UNIT_RADIUS - 0.05, 55.0), &v1());
        for k in 0..16 {
            let t = k as f32 * std::f32::consts::TAU / 16.0;
            for cannon in 0..2 {
                let (mx, my) = a.muzzle(cannon, (t.cos(), t.sin()));
                assert!(!a.is_wall(mx as usize, my as usize), "aim {t}: muzzle ({mx}, {my}) in a wall");
            }
        }
    }

    #[test]
    fn each_shot_keeps_its_own_wavelength() {
        // λ 48 aimed down-right, then λ 12 aimed up-right 300 solver steps
        // later.
        let mut a = v1_arena();
        assert_eq!(a.local_wavelength(60, 100), None, "no wave yet");
        fire_with(&mut a, 48.0, (1.0, 0.6));
        for t in 1..ticks(420) {
            if t == ticks(300) {
                fire_with(&mut a, MIN_SHOT_WAVELENGTH, (1.0, -0.6));
            } else {
                a.step(Input { aim: (1.0, -0.6), ..Input::default() });
            }
        }
        // Lower half: the long wave only, still λ 48.
        let mut checked = 0;
        for y in 150..SCREEN_HEIGHT {
            for x in 0..SCREEN_WIDTH {
                if a.value(x, y).abs() > 0.02 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!(w > 46.0, "({x}, {y}) in the long wave reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 100, "only {checked} cells checked");
        // Along the short wave's axis, where it dominates: λ 8 or close.
        let p = *a.player();
        let (dx, dy) = unit((1.0, -0.6)).unwrap();
        for d in 50..56 {
            let (x, y) = ((p.x + d as f32 * dx) as usize, (p.y + d as f32 * dy) as usize);
            if a.value(x, y).abs() > 0.05 {
                let w = a.local_wavelength(x, y).unwrap();
                assert!(w < 16.0, "({x}, {y}) on the short wave's axis reads {w}");
            }
        }
    }

    #[test]
    fn colors_stay_exact_around_structures() {
        // The spectrum must see the same walls as the field: a single shot
        // reads its exact wavelength everywhere, echoes off structures
        // included.
        let mut a = v1_arena();
        fire_with(&mut a, 16.0, (1.0, 0.0));
        for _ in 0..ticks(600) {
            a.step(Input::default());
        }
        let mut checked = 0;
        for y in 0..SCREEN_HEIGHT {
            for x in 180..SCREEN_WIDTH {
                if a.value(x, y).abs() > 0.005 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!((w - 16.0).abs() < 0.01, "({x}, {y}) reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 1000, "only {checked} cells checked");
    }

    #[test]
    fn step_reports_the_shot_it_fires() {
        let mut a = v1_arena();
        let first = fire_with(&mut a, 16.0, (0.0, 0.0));
        let [fired] = first.fired[..] else { panic!("ready: one shot should fire, not {:?}", first.fired) };
        // 3 periods of 32 solver steps.
        assert_eq!((fired.cannon, fired.wavelength, fired.duration), (0, 16.0, ticks(96) as u64));
        assert_eq!(fired.at, (52, 97), "from the ship's nose, left of its axis (aiming right), in map cells");
        let held = fire_with(&mut a, 16.0, (0.0, 0.0));
        assert!(held.fired.is_empty(), "reloading: no second shot");
        // Both at once: one shot per cannon, left first, on either side.
        let both = v1_arena().step(Input { fire: [true, true], ..Input::default() }).fired;
        let at: Vec<_> = both.iter().map(|s| (s.cannon, s.at)).collect();
        assert_eq!(at, [(0, (52, 97)), (1, (52, 102))]);
    }

    #[test]
    #[should_panic(expected = "overlap")]
    fn structures_may_not_overlap() {
        Arena::with_layout(V1_START, &scenery(&[(100, 100, 120, 120), (110, 110, 130, 130)]));
    }

    /// A breakable structure of color 24 in the open, 120 cells ahead of
    /// the player.
    const TARGET: Rect = (180, 85, 192, 115);
    const TARGET_COLOR: f32 = 24.0;

    fn target_arena(kind: &Structure) -> Arena {
        Arena::with_layout((60.0, 100.0), std::slice::from_ref(kind))
    }

    /// Damage one shot does to the target, and field energy left on the
    /// shooter's side (x < 120) once the shot has bounced back.
    fn hit(target: &Structure, wavelength: f32) -> (f32, f32) {
        hit_from(target, wavelength, (60.0, 100.0), 1.0)
    }

    /// `hit`, the shooter at `start`, distances (the echo's area, the time
    /// waited) `scale` times as long.
    fn hit_from(target: &Structure, wavelength: f32, start: (f32, f32), scale: f32) -> (f32, f32) {
        let mut a = Arena::with_layout(start, std::slice::from_ref(target));
        fire_with(&mut a, wavelength, (1.0, 0.0));
        for _ in 0..ticks((6.0 * wavelength + 520.0 * scale) as usize) {
            a.step(Input::default());
        }
        let width = (120.0 * scale) as usize;
        let echo =
            (0..SCREEN_HEIGHT).flat_map(|y| (0..width).map(move |x| (x, y))).map(|(x, y)| a.value(x, y).powi(2)).sum();
        (a.structures()[0].damage(), echo)
    }

    #[test]
    fn a_structure_takes_most_damage_from_its_own_color() {
        // A very strong target, so that damage never saturates.
        let strength = 1000.0;
        // The middle level's color, and wavelengths about it as far as the
        // absorption band reaches and beyond.
        let color = SHOT_LEVELS[1];
        let target = Structure::breakable(TARGET, color).with_strength(strength);
        let damage: Vec<(f32, f32)> = [12.0, 24.0, 30.0, 36.0, 42.0, 48.0, 60.0, 72.0]
            .into_iter()
            .map(|w| (w, hit(&target, w).0 * strength))
            .collect();
        let best = damage.iter().copied().fold((0.0, 0.0), |b, d| if d.1 > b.1 { d } else { b });
        assert!((best.0 - color).abs() <= 6.0, "most damage at λ {} instead of near {color}: {damage:?}", best.0);
        let far: f32 = damage.iter().filter(|d| (d.0 - color).abs() >= 24.0).map(|d| d.1).fold(0.0, f32::max);
        assert!(far < 0.05 * best.1, "far from its color it should barely suffer: {damage:?}");
    }

    #[test]
    fn scenery_never_takes_damage() {
        let (damage, _) = hit(&Structure::scenery(TARGET), TARGET_COLOR);
        assert_eq!(damage, 0.0);
    }

    #[test]
    fn absorption_weakens_the_echo() {
        // A tall wall that catches the whole beam. At its own color, a
        // structure absorbs a good part of a wave and reflects the rest.
        let wall = (180, 20, 192, 180);
        let (_, absorbed) = hit(&Structure::breakable(wall, TARGET_COLOR).with_strength(1e9), TARGET_COLOR);
        let (_, reflected) = hit(&Structure::scenery(wall), TARGET_COLOR);
        assert!(absorbed < 0.6 * reflected, "echo {absorbed} with absorption vs {reflected} off scenery");
    }

    #[test]
    fn enough_hits_break_a_structure_and_free_its_cells() {
        let mut a = target_arena(&Structure::breakable(TARGET, TARGET_COLOR));
        let mut broken_at = None;
        for t in 0..6000 {
            let events = fire_with(&mut a, TARGET_COLOR, (1.0, 0.0));
            if !events.broken.is_empty() {
                assert_eq!(events.broken, vec![0]);
                broken_at = Some(t);
                break;
            }
        }
        assert!(broken_at.is_some(), "never broke");
        let s = &a.structures()[0];
        assert!(s.is_broken() && s.damage() == 1.0);
        let (x0, y0, x1, y1) = TARGET;
        assert!((y0..y1).all(|y| (x0..x1).all(|x| !a.is_wall(x, y))), "its cells are free");
        // Waves now pass where it stood.
        for _ in 0..400 {
            fire_with(&mut a, TARGET_COLOR, (1.0, 0.0));
        }
        assert!((0..SCREEN_HEIGHT).any(|y| a.value(230, y).abs() > 0.01), "waves pass through");
    }

    #[test]
    fn colors_stay_exact_on_absorbing_skins() {
        // The skin damps the real field and its spectrum alike.
        let mut a = target_arena(&Structure::breakable(TARGET, TARGET_COLOR));
        fire_with(&mut a, TARGET_COLOR, (1.0, 0.0));
        for _ in 0..ticks(400) {
            a.step(Input::default());
        }
        let mut checked = 0;
        for y in 60..140 {
            for x in 150..220 {
                if a.value(x, y).abs() > 0.005 {
                    let w = a.local_wavelength(x, y).unwrap();
                    assert!((w - TARGET_COLOR).abs() < 0.01, "({x}, {y}) reads {w}");
                    checked += 1;
                }
            }
        }
        assert!(checked > 200, "only {checked} cells checked");
    }

    #[test]
    fn a_mobile_structure_patrols_and_never_crushes_the_player() {
        // Patrolling down toward a player standing in its way.
        let mover = Structure::breakable((100, 20, 110, 30), 16.0).patrolling((0, 150));
        let mut a = Arena::with_layout((105.0, 100.0), &[mover]);
        let mut lowest = 0;
        for _ in 0..4000 {
            a.step(Input::default());
            let (x0, y0, x1, y1) = a.structures()[0].bounds();
            lowest = lowest.max(y1);
            assert!((y0..y1).all(|y| (x0..x1).all(|x| a.is_wall(x, y))), "its walls follow it");
            let p = *a.player();
            assert!(a.fits(p.x, p.y), "the player is crushed at {p:?}");
        }
        assert!(lowest > 40, "it moved: lowest edge {lowest}");
        // The player's body starts at row 98: the structure stops there.
        assert!(lowest <= 98, "it ran into the player: lowest edge {lowest}");
    }

    #[test]
    fn a_patrol_blocked_by_the_player_waits_instead_of_shuttling() {
        // The player just below where a patrol starts, heading down.
        let mover = Structure::breakable((100, 20, 110, 30), 16.0).patrolling((0, 100));
        let mut a = Arena::with_layout((105.0, 33.0), &[mover]);
        let mut moves = 0;
        let mut last = a.structures()[0].bounds();
        // A little over two waits.
        for _ in 0..1000 {
            a.step(Input::default());
            let now = a.structures()[0].bounds();
            moves += (now != last) as usize;
            last = now;
        }
        // Before: 122 one-cell moves in 20 seconds, so about 34 in these.
        assert!(moves < 10, "{moves} moves in 5.5 s next to the player");
    }

    #[test]
    fn on_a_large_map_waves_live_around_the_view() {
        // Four screens by four: waves can be all over the view, not all
        // over the map.
        let mut a = Arena::from_map(&Map::generate(1, (4, 4)));
        a.step(Input::default());
        let ((vx, vy), (vw, vh)) = view((a.width, a.height), (a.player.x, a.player.y));
        let (x0, y0, x1, y1) = a.medium.live();
        assert!(x0 <= vx && y0 <= vy && x1 >= vx + vw && y1 >= vy + vh);
        assert!(x0 > 0 && y0 > 0 && x1 < a.width && y1 < a.height);
    }

    #[test]
    fn waves_live_everywhere_on_a_one_screen_map() {
        let mut a = v1_arena();
        a.step(Input::default());
        assert_eq!(a.medium.live(), (0, 0, a.width, a.height));
    }

    #[test]
    fn the_game_map_is_valid() {
        let a = Arena::new();
        assert!(a.structures().iter().any(|s| !s.is_breakable()));
        assert!(a.structures().iter().any(|s| matches!(s.motion(), Motion::Patrol { .. })));
        let p = *a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn overlapping_skins_count_each_cell_once() {
        // Two breakable structures 2 cells apart: their skins overlap.
        let a_rect = (180, 85, 192, 115);
        let b_rect = (194, 85, 206, 115);
        let pair = [Structure::breakable(a_rect, TARGET_COLOR), Structure::breakable(b_rect, TARGET_COLOR)];
        let mut a = Arena::with_layout((60.0, 100.0), &pair);
        fire_with(&mut a, TARGET_COLOR, (1.0, 0.0));
        // What both take of a step is what each takes of the cells it damps most, and no more.
        let mut shared_ones = 0;
        for _ in 0..ticks(300) {
            a.step(Input::default());
            let skins = a.skins();
            let both: f32 = a.apply_skins(&skins).iter().map(|t| t.energy).sum();
            let (shared, own): (Vec<_>, Vec<_>) =
                skins.chunk_by(|a, b| a.at == b.at).map(<[SkinCell]>::to_vec).partition(|cell| cell.len() > 1);
            shared_ones +=
                shared.iter().filter(|cell| a.medium.own_wavelength(cell[0].at.0, cell[0].at.1).is_some()).count();
            let mut takes = |cells: &[SkinCell]| a.apply_skins(cells).iter().map(|t| t.energy).sum::<f32>();
            let most: f32 = shared.iter().map(|cell| cell.iter().map(|c| takes(&[*c])).fold(0.0, f32::max)).sum();
            let sum = most + takes(&own.concat());
            assert!((both - sum).abs() <= 1e-3 * sum.max(1e-6), "{both} by both, {sum} cell by cell");
        }
        assert!(shared_ones > 100, "waves went between them: {shared_ones}");
        // The waves gone, the ground is as it was.
        let under = a.skin_cells.clone();
        (0..ticks(3000)).for_each(|_| drop(a.step(Input::default())));
        assert!(
            under
                .iter()
                .all(|&(x, y)| a.medium.own_wavelength(x, y).is_some()
                    || a.field().damping(x + MARGIN, y + MARGIN) == 0.0)
        );
        assert!(under.iter().any(|&(x, y)| a.medium.own_wavelength(x, y).is_none()), "none is left");
    }

    /// Share of its own waves a tall wall of this color absorbs: the echo
    /// it sends back, against scenery of the same shape, minus what reaches
    /// that area anyway.
    fn absorbed_share(color: f32) -> f32 {
        // At the game's scale (its colors are 1.5 times the wavelengths
        // this was first measured with): 1.5 times the distances.
        let (start, scale) = ((90.0, 150.0), 1.5);
        let hit = |s: &Structure| hit_from(s, color, start, scale);
        let wall = (270, 30, 288, 270);
        // A tiny structure far off: what reaches that area with no wall.
        let (_, base) = hit(&Structure::breakable((450, 0, 451, 1), color));
        let (_, kept) = hit(&Structure::breakable(wall, color).with_strength(1e9));
        let (_, bounced) = hit(&Structure::scenery(wall));
        1.0 - (kept - base) / (bounced - base)
    }

    // One test per level, so that they run in parallel.
    #[test]
    fn high_level_absorbs_about_half_of_its_own_waves() {
        assert!((0.45..0.65).contains(&absorbed_share(SHOT_LEVELS[0])));
    }

    #[test]
    fn middle_level_absorbs_about_half_of_its_own_waves() {
        assert!((0.45..0.65).contains(&absorbed_share(SHOT_LEVELS[1])));
    }

    #[test]
    fn low_level_absorbs_about_half_of_its_own_waves() {
        let share = absorbed_share(SHOT_LEVELS[2]);
        assert!((0.45..0.65).contains(&share), "{share}");
    }

    #[test]
    fn one_blue_shot_does_a_third_of_a_blue_blocks_strength() {
        // The absolute damage of one shot, pinned (the finer grid once made
        // it 1.6 times as much unnoticed): 150 cells away, a block of 18 by
        // 45 cells at the strength its area gives.
        let target = Structure::breakable((210, 128, 228, 173), SHOT_LEVELS[0]);
        let mut a = Arena::with_layout((60.0, 150.0), &[target]);
        a.step(Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() });
        for _ in 0..1200 {
            a.step(Input::default());
        }
        let damage = a.structures()[0].damage();
        assert!((0.25..0.36).contains(&damage), "one shot did {damage} of its strength");
    }

    #[test]
    fn high_frequencies_hit_harder() {
        // The user's rule: one shot of a structure's own color, 200 cells
        // away in the open (300 at the game's scale), does less as the
        // wavelength grows.
        let damage = |color: f32| {
            let target = Structure::breakable((375, 127, 393, 172), color).with_strength(1000.0);
            let mut a = Arena::with_layout((72.0, 150.0), &[target]);
            fire_with(&mut a, color, (1.0, 0.0));
            for _ in 0..1000 {
                a.step(Input::default());
            }
            a.structures()[0].damage()
        };
        let (d24, d39, d66) = (damage(24.0), damage(39.0), damage(66.0));
        assert!(d24 > d39 && d39 > d66, "per shot: color 24 {d24}, 39 {d39}, 66 {d66}");
    }

    /// A map of rocks and targets at random, some of them moving.
    fn scattered(seed: u64, (width, height): (usize, usize)) -> Map {
        let mut rng = Rng::new(seed);
        let start = (width as f32 / 2.0, height as f32 / 2.0);
        let mut map = Map { width, height, start, structures: Vec::new(), ..Map::default() };
        for k in 0..width * height / 6000 {
            let (w, h) = (rng.range(4, 30), rng.range(4, 30));
            let (x, y) = (rng.below(width - w + 1), rng.below(height - h + 1));
            let rect = (x, y, x + w, y + h);
            let mut s = match k % 2 {
                0 => Structure::scenery(rect),
                _ => Structure::breakable(rect, [15.0, 36.0, 66.0][k % 3]),
            };
            if k % 4 == 1 && x + w + 30 <= width {
                s = s.patrolling((30, 0)).with_speed(0.6);
            }
            map.structures.push(s);
            if map.check().is_err() {
                map.structures.pop();
            }
        }
        map
    }

    #[test]
    fn keeping_only_the_waves_around_the_view_changes_nothing() {
        // The same game with the whole map's waves in memory or only the
        // part around the view: the same waves, bit for bit, and the same
        // game. The ship flies about, fires, and is now and then put
        // elsewhere. Maps long on one axis, the adventure's rock that
        // absorbs, then a game in waves of enemies on a large map.
        let path = path_gen::generate(4, 11, false);
        // Rows of exchangers, some of which the ship's fire sets off.
        let exchangers = (0..30).map(|k| {
            let (x, face) = (60 + 95 * k, if k % 2 == 0 { Side::Left } else { Side::Right });
            Structure::exchanger((x, 40, x + 12, 180), SHOT_LEVELS[0], VIOLET, face)
        });
        let exchangers =
            Map { width: 3000, height: 220, start: (30.0, 110.0), structures: exchangers.collect(), ..Map::default() };
        let mut exchanged = 0;
        let maps = [
            (scattered(1, (3000, 60)), 500),
            (scattered(2, (100, 2500)), 500),
            (path.map, 260),
            (Map::generate(3, (3, 3)), 260),
            (exchangers, 300),
        ];
        for (n, (map, ticks)) in maps.iter().enumerate() {
            let mut part = Arena::from_map(map);
            let mut whole = Arena::from_map(map);
            whole.medium = Medium::keeping((map.width, map.height), map.start, (usize::MAX, usize::MAX));
            whole.restore_walls();
            if n == 3 {
                part.start_waves_now(5);
                whole.start_waves_now(5);
            }
            assert!(part.field().values().len() < whole.field().values().len() / 2);
            let mut rng = Rng::new(n as u64);
            let (mut kept, mut moves, mut dir) = (part.medium.kept(), 0, (1.0, 0.7));
            for t in 0..*ticks {
                if t % 50 == 49 {
                    dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
                }
                // Corners of the map too, not only places inside it.
                if t % 80 == 79 {
                    let place = |r: f32, side: usize| 4.0 + (r * 1.5 - 0.25).clamp(0.0, 1.0) * (side as f32 - 8.0);
                    let mut at = (place(rng.unit(), map.width), place(rng.unit(), map.height));
                    if n == 2 {
                        at = path.rooms[rng.below(path.rooms.len())].center;
                    }
                    if part.fits(at.0, at.1) {
                        (part.player.x, part.player.y) = at;
                        (whole.player.x, whole.player.y) = at;
                    }
                }
                let aim = if n == 4 { (dir.0, 0.0) } else { (dir.1, dir.0) };
                let input = Input { move_dir: dir, fire: [t % 70 < 50, t % 50 < 30], aim, ..Input::default() };
                let events = part.step(input);
                assert_eq!(events, whole.step(input), "map {n}: different events at tick {t}");
                exchanged += events.exchanged.len();
                moves += (part.medium.kept() != kept) as usize;
                kept = part.medium.kept();
                if t % 20 != 19 {
                    continue;
                }
                for (x, y) in (0..map.height).flat_map(|y| (0..map.width).map(move |x| (x, y))) {
                    let same = part.value(x, y).to_bits() == whole.value(x, y).to_bits()
                        && part.local_wavelength(x, y) == whole.local_wavelength(x, y);
                    assert!(same, "map {n}: ({x}, {y}) differs at tick {t}");
                }
            }
            assert!(moves >= 3, "map {n}: the part kept moved only {moves} times");
            assert_eq!(part.player(), whole.player());
            let damage = |a: &Arena| a.structures().iter().map(|s| s.damage()).collect::<Vec<_>>();
            assert_eq!(damage(&part), damage(&whole));
        }
        assert!(exchanged > 0, "no exchanger was set off");
    }

    #[test]
    fn a_shot_dies_out_between_walls_of_the_adventures_rock() {
        // A closed room: what is left of a shot after two seconds, in the
        // rock of the adventure's path and between plain walls.
        let left = |rock: bool, cannon: usize| {
            let cells = (0..SCREEN_HEIGHT).flat_map(|y| (0..SCREEN_WIDTH).map(move |x| (x, y)));
            let around = cells.filter(|(x, y)| !(100..350).contains(x) || !(60..250).contains(y));
            let (shape, at) = Footprint::from_cells(around).unwrap();
            let walls = if rock { Structure::bedrock_shaped(at, shape) } else { Structure::scenery_shaped(at, shape) };
            let mut a = Arena::from_map(&Map::one_screen((200.0, 150.0), vec![walls]));
            a.step(Input { fire: [cannon == 0, cannon == 1], aim: (1.0, 0.3), ..Input::default() });
            // The shot's own energy, once it is all out.
            let mut most = 0.0f32;
            for _ in 0..360 {
                a.step(Input::default());
                most = most.max(a.field().energy());
            }
            a.field().energy() / most
        };
        for cannon in [0, 1] {
            assert!(left(true, cannon) < 0.01, "cannon {cannon}: the rock leaves {}", left(true, cannon));
            assert!(left(false, cannon) > 0.5, "cannon {cannon}: plain walls leave {}", left(false, cannon));
        }
    }

    #[test]
    fn a_shot_fired_as_the_ship_is_put_elsewhere_is_not_lost() {
        let mut a = Arena::from_map(&Map { width: 5000, height: 3000, start: (400.0, 400.0), ..Map::default() });
        a.step(Input::default());
        (a.player.x, a.player.y) = (4000.0, 2500.0);
        let events = a.step(Input { fire: [true, true], aim: (1.0, 0.0), ..Input::default() });
        assert_eq!((events.fired.len(), a.field().bursts().count()), (2, 2));
    }

    #[test]
    fn the_game_is_deterministic() {
        // A random map, in waves of enemies, the ship moving and firing.
        let play = || {
            let mut a = Arena::from_map(&Map::generate(3, (2, 2)));
            a.start_waves(5);
            for t in 0..1200u64 {
                let fire = [t % 100 < 50, t % 150 < 20];
                a.step(Input { move_dir: (1.0, 0.3), fire, aim: (1.0, (t as f32 * 0.01).sin()), ..Input::default() });
            }
            let damage: Vec<f32> = a.structures().iter().map(|s| s.damage()).collect();
            (a.field().values().to_vec(), damage, *a.player())
        };
        let (first, second) = (play(), play());
        assert!(first.0.iter().zip(&second.0).all(|(a, b)| a.to_bits() == b.to_bits()), "fields differ");
        assert_eq!((first.1, first.2), (second.1, second.2));
    }

    #[test]
    fn both_cannons_held_break_a_green_structure() {
        // The user's rule: the left cannon fires blue, the right one red,
        // and both together blend into green. Held, each fires again as
        // soon as it has reloaded.
        let target = Structure::breakable(TARGET, SHOT_LEVELS[1]).with_strength(1000.0);
        let hold = |fire: [bool; 2]| {
            let mut a = target_arena(&target);
            let mut shots = [0; 2];
            for _ in 0..900 {
                for shot in a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() }).fired {
                    shots[shot.cannon] += 1;
                }
            }
            (a.structures()[0].damage(), shots)
        };
        let (both, shots) = hold([true, true]);
        let ((left, _), (right, _)) = (hold([true, false]), hold([false, true]));
        // Reloads: 3 periods for λ 15 (90 steps, 30 ticks), 2 for λ 66 (264
        // steps, 88 ticks), so 30 and 11 shots in 900 ticks.
        assert_eq!(shots, [30, 11]);
        assert!(both > 5.0 * (left + right), "both {both}, left {left}, right {right}");
    }

    /// A green generator sending a ship every 60 ticks (tests need not wait
    /// for `GENERATOR_EVERY`).
    fn quick_generator() -> Structure {
        let g = enemy(EnemyKind::Generator, (200, 90));
        let max_alive = g.spawner().unwrap().max_alive;
        g.spawning(crate::structure::Spawner { every: 60, max_alive })
    }

    /// An enemy ship of `kind` at `at`, color green, first wave.
    fn enemy(kind: EnemyKind, at: (usize, usize)) -> Structure {
        waves::enemy(kind, at, SHOT_LEVELS[1], 1, 0)
    }

    #[test]
    fn an_enemy_ship_heads_for_the_ship_and_rams_it() {
        let mut a = Arena::with_layout((60.0, 100.0), &[enemy(EnemyKind::Ship, (200, 60))]);
        let mut hit = None;
        for t in 0..3000 {
            let events = a.step(Input::default());
            if events.hit {
                hit = Some(t);
                assert_eq!(events.broken, [0], "the rammer breaks");
                break;
            }
        }
        assert!(hit.is_some(), "never arrived: at {:?}", a.structures()[0].bounds());
        assert_eq!(a.player().hull(), PLAYER_HULL - 1);
        // Breaking, it sent out a wave all around.
        assert!(a.field().bursts().count() >= 1);
    }

    #[test]
    fn an_enemy_goes_round_a_wall_in_its_way() {
        // A wall between the enemy and the ship, open below.
        let wall = Structure::scenery((130, 40, 140, 150));
        let mut a = Arena::with_layout((60.0, 100.0), &[wall, enemy(EnemyKind::Ship, (200, 96))]);
        let arrived = (0..6000).any(|_| a.step(Input::default()).hit);
        assert!(arrived, "stuck at {:?}", a.structures()[1].bounds());
    }

    /// Whether an enemy starting at `at` among `scenery` reaches the ship
    /// at `ship` within `ticks`.
    fn reaches(ship: (f32, f32), scenery: Vec<Structure>, at: (usize, usize), ticks: usize) -> bool {
        let mut structures = scenery;
        structures.push(enemy(EnemyKind::Ship, at));
        let mut a = Arena::with_layout(ship, &structures);
        (0..ticks).any(|_| a.step(Input::default()).hit)
    }

    #[test]
    fn an_enemy_gets_past_a_diagonal_mirror() {
        // A long mirror across the way, at 45°, between the enemy and the
        // ship (the jitter the review found: |dx| ≈ |dy|).
        let cells = (0..80).flat_map(|k| [(k, k), (k + 1, k)]);
        let (plate, _) = Footprint::from_cells(cells).unwrap();
        let mirror = Structure::mirror_shaped((120, 40), plate);
        assert!(reaches((60.0, 160.0), vec![mirror], (240, 40), 6000));
    }

    #[test]
    fn an_enemy_gets_out_of_a_hollow() {
        // A U open away from the ship, the enemy inside it.
        let rows = ["##########", "#........#", "#........#", "#........#", "#........#", "#........."];
        let cells = rows.iter().enumerate().flat_map(|(y, r)| {
            r.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .flat_map(move |(x, _)| (0..4).flat_map(move |dy| (0..4).map(move |dx| (x * 4 + dx, y * 4 + dy))))
        });
        let (u, _) = Footprint::from_cells(cells).unwrap();
        // The U's mouth faces down and to the right of the ship's side; the
        // ship sits above it.
        let hollow = Structure::scenery_shaped((150, 90), u);
        assert!(reaches((170.0, 30.0), vec![hollow], (160, 100), 8000));
    }

    #[test]
    fn enemies_appear_far_from_the_ship_even_in_a_corner() {
        let mut map = Map::generate(2, (2, 2));
        map.structures.retain(|s| s.bounds().0 > 40 || s.bounds().1 > 40);
        map.start = (12.0, 12.0);
        for seed in 0..8 {
            let mut a = Arena::from_map(&map);
            a.start_waves_now(seed);
            while a.step(Input::default()).wave.is_none() {}
            for s in a.structures().iter().filter(|s| s.is_enemy()) {
                let (x, y) = s.center();
                let d = (x - 12.0).hypot(y - 12.0);
                assert!(d > 0.7 * crate::tuning::SPAWN_DISTANCE, "seed {seed}: an enemy at {d:.0} cells");
            }
        }
    }

    #[test]
    fn a_small_map_gets_its_enemies_too() {
        let mut a = Arena::with_layout((40.0, 40.0), &[]);
        a.start_waves_now(1);
        while a.step(Input::default()).wave.is_none() {}
        assert_eq!(a.enemies_left(), Waves::enemies(1).len());
    }

    #[test]
    fn a_breaking_enemy_sends_a_wave_of_its_color_and_a_target_none() {
        for (s, waves) in [(enemy(EnemyKind::Ship, (150, 96)), 1), (Structure::breakable(TARGET, 24.0), 0)] {
            let mut a = Arena::with_layout((40.0, 20.0), &[s]);
            let mut events = Events::default();
            a.structures[0].wreck();
            a.break_structure(0, &mut events);
            assert_eq!(a.field().bursts().count(), waves);
            if waves == 1 {
                // Its color: green, read where its wave passes.
                for _ in 0..60 {
                    a.step(Input::default());
                }
                let seen = a.local_wavelength(170, 100).expect("its wave");
                assert!((seen - SHOT_LEVELS[1]).abs() < 1.0, "read {seen}");
            }
        }
    }

    #[test]
    fn a_broken_generator_sends_no_more_ships() {
        let g = quick_generator();
        let every = g.spawner().unwrap().every;
        let mut a = Arena::with_layout((40.0, 20.0), &[g]);
        for _ in 0..every + 1 {
            a.step(Input::default());
        }
        let sent = a.structures().len();
        assert!(sent > 1, "it should have sent a ship");
        let mut events = Events::default();
        a.structures[0].wreck();
        a.break_structure(0, &mut events);
        for _ in 0..3 * every {
            a.step(Input::default());
        }
        assert_eq!(a.structures().len(), sent);
    }

    #[test]
    #[should_panic(expected = "only a breakable structure can be an enemy")]
    fn scenery_cannot_be_an_enemy() {
        let _ = Structure::scenery((0, 0, 8, 8)).seeking(0.3);
    }

    #[test]
    fn walls_follow_the_structures_through_a_game_in_waves() {
        let mut a = Arena::from_map(&Map::generate(11, (2, 2)));
        a.start_waves(3);
        let whole = (0, 0, a.width(), a.height());
        for t in 0..3000 {
            a.step(Input {
                fire: [t % 200 < 100, t % 300 < 50],
                aim: (1.0, (t as f32 * 0.01).sin()),
                ..Input::default()
            });
            if t % 250 == 0 {
                assert!(walls_match_structures(&a, whole), "at tick {t}");
            }
        }
    }

    #[test]
    fn a_shielded_enemy_only_takes_damage_while_it_moves() {
        let shielded = enemy(EnemyKind::Shielded, (150, 95));
        let Some(shield) = shielded.shield() else { panic!("no shield") };
        let mut a = Arena::with_layout((60.0, 100.0), &[shielded.with_strength(1e9)]);
        let (mut moving, mut resting) = (0.0, 0.0);
        let mut ticks = [0; 2];
        for _ in 0..2 * (shield.moving + shield.resting) {
            let before = a.structures()[0].damage();
            a.step(Input { fire: [true, true], ..Input::default() });
            // The shield as it was during the tick.
            let up = a.structures()[0].is_shielded();
            let taken = a.structures()[0].damage() - before;
            ticks[up as usize] += 1;
            if up { resting += taken } else { moving += taken }
        }
        assert!(ticks[0] > 0 && ticks[1] > 0, "both phases: {ticks:?}");
        assert!(moving > 0.0, "no damage while moving");
        assert_eq!(resting, 0.0, "damage while shielded");
    }

    #[test]
    fn a_generator_sends_out_ships_up_to_its_limit() {
        let g = quick_generator();
        let spawner = g.spawner().expect("a generator");
        let mut a = Arena::with_layout((40.0, 20.0), &[g]);
        let mut most_alive = 0;
        for _ in 0..(spawner.every * (spawner.max_alive as u64 + 2)) {
            a.step(Input::default());
            let alive = a.structures().iter().filter(|s| s.parent() == Some(0) && !s.is_broken()).count();
            most_alive = most_alive.max(alive);
        }
        let ships: Vec<_> = a.structures().iter().filter(|s| s.parent() == Some(0)).collect();
        assert!(ships.len() >= 2, "{} ships sent", ships.len());
        assert!(most_alive <= spawner.max_alive, "{most_alive} alive at once");
        assert!(ships.iter().all(|s| s.is_enemy() && s.color() == Some(SHOT_LEVELS[1])));
    }

    #[test]
    fn waves_come_one_after_the_other() {
        let mut a = Arena::from_map(&Map::generate(5, (2, 2)));
        a.start_waves_now(9);
        let first = (0..2 * WAVE_PAUSE).find_map(|_| a.step(Input::default()).wave);
        assert_eq!(first, Some(1));
        let enemies = a.structures().iter().filter(|s| s.is_enemy()).count();
        assert_eq!(enemies, Waves::enemies(1).len(), "every enemy found a place");
        // Break them all: the next wave comes after the pause.
        let mut events = Events::default();
        for i in 0..a.structures().len() {
            if a.structures()[i].is_enemy() {
                a.structures[i].wreck();
                a.break_structure(i, &mut events);
            }
        }
        let second = (0..3 * WAVE_PAUSE).find_map(|_| a.step(Input::default()).wave);
        assert_eq!(second, Some(2));
    }

    #[test]
    fn extra_hull_counts_until_the_game_is_over() {
        let mut a = v1_arena();
        a.add_hull(5);
        assert_eq!(a.player().hull(), PLAYER_HULL + 5);
        a.player.hull = 0;
        a.add_hull(5);
        assert_eq!(a.player().hull(), 0, "too late");
    }

    #[test]
    fn the_game_ends_when_the_hull_is_gone() {
        let mut a = v1_arena();
        a.player.hull = 1;
        a.add_structure(enemy(EnemyKind::Ship, (70, 97)));
        a.add_structure(enemy(EnemyKind::Ship, (200, 30)));
        let over = (0..500).any(|_| a.step(Input::default()).game_over);
        assert!(over && a.is_over());
        // Nothing moves any more, waves aside: neither the ship nor the
        // enemies left.
        let at = (a.player().x, a.player().y);
        let enemy_at = a.structures().last().unwrap().position();
        for _ in 0..100 {
            a.step(Input { move_dir: (1.0, 0.0), fire: [true, true], ..Input::default() });
        }
        assert_eq!((a.player().x, a.player().y), at);
        assert_eq!(a.structures().last().unwrap().position(), enemy_at);
    }

    #[test]
    fn overlapping_shots_act_as_their_blend() {
        // The user's rule (ROADMAP, open question 5): a short and a long
        // wave together hurt a structure of a color in between, which
        // neither hurts alone.
        // At the game's scale: 1.5 times the first distances.
        let (start, scale) = ((90.0, 150.0), 1.5);
        // A color between the blue and red cannons' (26 before the grid
        // got finer), where their blend falls.
        let target = Structure::breakable((270, 127, 288, 172), 39.0).with_strength(1000.0);
        let alone = |w: f32| hit_from(&target, w, start, scale).0;
        let both = {
            // One shot of each cannon, blue and red, at the same moment.
            let mut a = Arena::with_layout(start, std::slice::from_ref(&target));
            a.step(Input { fire: [true, true], aim: (1.0, 0.0), ..Input::default() });
            for _ in 0..ticks(2400) {
                a.step(Input::default());
            }
            a.structures()[0].damage()
        };
        let [blue, _, red] = SHOT_LEVELS;
        assert!(both > 5.0 * (alone(blue) + alone(red)), "blend {both} vs alone {} + {}", alone(blue), alone(red));
    }

    #[test]
    fn a_skin_cell_belongs_to_the_structure_that_absorbs_most_there() {
        // Two structures one above the other, colors 44 and 26, with a
        // one-cell corridor between them facing the shooter. Under a λ 26
        // shot, the corridor absorbs as the color-26 skin does, whichever
        // structure comes first in the list.
        let pair = [Structure::breakable((180, 70, 192, 99), 44.0), Structure::breakable((180, 100, 192, 130), 26.0)];
        let mut a = Arena::with_layout((60.0, 100.0), &pair);
        fire_with(&mut a, 26.0, (1.0, 0.0));
        // Until the wave is there (a wavelength is read at that cell).
        for _ in 0..800 {
            a.step(Input::default());
            if a.local_wavelength(182, 99).is_some() {
                a.step(Input::default()); // the skin is set from it next tick
                break;
            }
        }
        let near_26 = a.structures()[1].absorption(26.0);
        let between = a.field().damping(182 + MARGIN, 99 + MARGIN);
        assert!(between > 0.5 * near_26, "the cell between them absorbs {between}, not as the color-26 skin");
    }

    #[test]
    fn targets_left_counts_standing_breakable_structures() {
        let layout = [Structure::scenery((100, 10, 110, 20)), Structure::breakable(TARGET, TARGET_COLOR)];
        let mut a = Arena::with_layout((60.0, 100.0), &layout);
        assert_eq!(a.targets_left(), (1, 1));
        for _ in 0..6000 {
            if !fire_with(&mut a, TARGET_COLOR, (1.0, 0.0)).broken.is_empty() {
                break;
            }
        }
        assert_eq!(a.targets_left(), (0, 1));
    }

    #[test]
    fn non_finite_movement_is_ignored() {
        let mut a = v1_arena();
        let start = *a.player();
        a.step(moving((f32::INFINITY, 1.0)));
        a.step(moving((f32::NAN, 0.0)));
        assert_eq!(*a.player(), start);
    }

    #[test]
    fn player_moves_at_the_same_speed_in_every_direction() {
        for dir in [(1.0, 0.0), (0.0, -3.0), (1.0, 1.0)] {
            let mut a = Arena::with_layout((SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0), &[]);
            // Five inertia times: within 1% of top speed, short of the
            // map's edges.
            for _ in 0..(5.0 * UNIT_INERTIA) as usize {
                a.step(moving(dir));
            }
            let (vx, vy) = a.player().velocity();
            assert!((vx.hypot(vy) - UNIT_SPEED).abs() < 0.01 * UNIT_SPEED, "{dir:?}: top speed {}", vx.hypot(vy));
        }
    }

    #[test]
    fn the_ship_speeds_up_and_slows_down_gradually() {
        let mut a = v1_arena();
        let start = a.player().x;
        a.step(moving((1.0, 0.0)));
        let first = a.player().x - start;
        assert!(first > 0.0 && first < 0.1 * UNIT_SPEED, "first tick: {first}");
        for _ in 0..UNIT_INERTIA as usize {
            a.step(moving((1.0, 0.0)));
        }
        let speed = a.player().velocity().0;
        assert!(speed > 0.6 * UNIT_SPEED && speed < 0.7 * UNIT_SPEED, "after its inertia time: {speed}");
        // Let go: it glides on, slowing down, then stops.
        let released = a.player().x;
        for _ in 0..400 {
            a.step(Input::default());
        }
        let glide = a.player().x - released;
        assert!(glide > 10.0 * UNIT_SPEED, "glided {glide}");
        assert!(a.player().velocity().0 < 1e-3, "still moving at {}", a.player().velocity().0);
    }

    #[test]
    fn player_body_stops_at_walls_and_slides_along_them() {
        // A one-cell-thin wall, 8 cells to the right of the start.
        let wall_x = V1_START.0 as usize + 8;
        let mut a = Arena::with_layout(V1_START, &scenery(&[(wall_x, 0, wall_x + 1, SCREEN_HEIGHT)]));
        let p = *a.player();
        for _ in 0..300 {
            a.step(moving((1.0, 1.0)));
        }
        let end = *a.player();
        assert!(end.x + UNIT_RADIUS < wall_x as f32, "body overlaps the wall: {end:?}");
        assert!(end.y > p.y + 20.0, "did not slide: {end:?}");
    }

    #[test]
    fn player_stays_on_the_map_in_every_corner() {
        // Start a few cells from each corner and push into it.
        let (w, h) = (SCREEN_WIDTH as f32, SCREEN_HEIGHT as f32);
        for (start, dir) in [
            ((8.0, 8.0), (-1.0, -1.0)),
            ((w - 8.0, 8.0), (1.0, -1.0)),
            ((8.0, h - 8.0), (-1.0, 1.0)),
            ((w - 8.0, h - 8.0), (1.0, 1.0)),
        ] {
            let mut a = Arena::with_layout(start, &[]);
            for _ in 0..100 {
                a.step(moving(dir));
            }
            let p = *a.player();
            let r = UNIT_RADIUS;
            assert!(p.x - r >= 0.0 && p.y - r >= 0.0, "{dir:?}: {p:?}");
            assert!(p.x + r < SCREEN_WIDTH as f32 && p.y + r < SCREEN_HEIGHT as f32, "{dir:?}: {p:?}");
        }
    }

    #[test]
    fn map_has_structures_and_a_free_start() {
        let a = v1_arena();
        assert_eq!(a.structures().len(), 3);
        let walls = (0..SCREEN_HEIGHT).flat_map(|y| (0..SCREEN_WIDTH).map(move |x| (x, y)));
        let area: usize = V1_RECTS.iter().map(|&(x0, y0, x1, y1)| (x1 - x0) * (y1 - y0)).sum();
        assert_eq!(walls.filter(|&(x, y)| a.is_wall(x, y)).count(), area);
        for s in a.structures() {
            let (x0, y0, x1, y1) = s.bounds();
            assert!(a.is_wall(x0, y0) && a.is_wall(x1 - 1, y1 - 1) && !a.is_wall(x1, y1));
        }
        let p = *a.player();
        assert!(a.fits(p.x, p.y));
    }

    #[test]
    fn firing_waits_for_the_reload() {
        let mut a = v1_arena();
        let reload = fire_with(&mut a, 16.0, (0.0, 0.0)).fired[0].duration;
        assert_eq!(reload, ticks(96) as u64);
        let ready = |a: &Arena| a.player().cannons()[0].ready(a.tick());
        assert!(!ready(&a));
        for _ in 1..reload {
            fire_with(&mut a, 16.0, (0.0, 0.0)); // held trigger: waits for the reload
            assert!(a.field().bursts().count() <= 1);
        }
        assert!(ready(&a));
        fire_with(&mut a, 16.0, (0.0, 0.0));
        assert!(!ready(&a), "held, it fires again as soon as it can");
    }

    #[test]
    fn the_ship_never_overtakes_its_shots() {
        // At full speed to the right, firing forward: the wave front stays
        // ahead of the ship and draws away from it.
        let mut a = Arena::with_layout((20.0, 100.0), &[]);
        for _ in 0..200 {
            a.step(moving((1.0, 0.0)));
        }
        let mut ahead = Vec::new();
        a.step(Input { move_dir: (1.0, 0.0), fire: [true, false], aim: (1.0, 0.0), ..Input::default() });
        for t in 1..=100 {
            a.step(moving((1.0, 0.0)));
            if t % 20 == 0 {
                let x = a.player().x as usize;
                let front = (x..SCREEN_WIDTH).rev().find(|&c| a.value(c, 100).abs() > 0.01).unwrap_or(x);
                ahead.push(front as f32 - a.player().x);
            }
        }
        assert!(ahead[0] > 0.0 && ahead.windows(2).all(|w| w[1] > w[0]), "front ahead of the ship by {ahead:?}");
    }

    #[test]
    fn the_cannons_fire_the_outer_levels() {
        // Left blue, right red: green is their blend, not a cannon.
        assert_eq!(CANNON_WAVELENGTHS, [SHOT_LEVELS[0], SHOT_LEVELS[2]]);
        let ship = Unit::new((0.0, 0.0));
        let fired: Vec<f32> = ship.cannons().iter().map(Cannon::wavelength).collect();
        assert_eq!(fired, CANNON_WAVELENGTHS, "within the weapon's range, as set");
    }

    #[test]
    fn reload_lasts_the_shot_and_wavelength_is_clamped() {
        // Reload = BURST_CYCLES periods = 3 · (λ / speed) = 6λ solver
        // steps, 3λ ticks.
        for (asked, fired) in [(1.0, MIN_SHOT_WAVELENGTH), (16.0, 16.0), (1000.0, MAX_SHOT_WAVELENGTH)] {
            let shot = fire_with(&mut v1_arena(), asked, (0.0, 0.0)).fired[0];
            assert_eq!(shot.wavelength, fired, "asked {asked}");
            assert_eq!(shot.duration, ticks((6.0 * fired) as usize) as u64, "asked {asked}");
        }
    }

    /// Wave value in front of the middle structure, tick by tick, after
    /// one shot from the start position.
    fn probe_series(field: &mut WaveField, source: (usize, usize), probe: (usize, usize), wavelength: f32) -> Vec<f32> {
        field.fire(Burst { amplitude: BURST_AMPLITUDE, ..Burst::point(source.0, source.1, wavelength) });
        (0..800)
            .map(|_| {
                field.step();
                field.values()[probe.1 * field.width() + probe.0]
            })
            .collect()
    }

    #[test]
    fn map_edges_send_back_little_echo() {
        // The shot as received in front of the middle structure, compared
        // with the same shot on open ground (a field so large that its own
        // edges are out of reach during the test).
        for (wavelength, max_echo) in
            [(16.0, 0.06), (48.0, 0.15), (MAX_SHOT_WAVELENGTH, 0.15), (LONGEST_WAVELENGTH, 0.2)]
        {
            // The arena's field without structures: its edges only.
            let mut map = Arena::with_layout(V1_START, &[]).medium.into_field();
            let (src, probe) = ((48 + MARGIN, 100 + MARGIN), (255 + MARGIN, 100 + MARGIN));
            let on_map = probe_series(&mut map, src, probe, wavelength);
            let mut open = WaveField::new(900, 900);
            let open_ground = probe_series(&mut open, (300, 450), (507, 450), wavelength);

            let diff: f32 = on_map.iter().zip(&open_ground).map(|(a, b)| (a - b).powi(2)).sum();
            let reference: f32 = open_ground.iter().map(|b| b * b).sum();
            let echo = (diff / reference).sqrt();
            assert!(echo < max_echo, "λ {wavelength}: echo {echo}");
        }
    }

    #[test]
    fn a_shot_reaches_the_structures() {
        let mut a = v1_arena();
        fire_with(&mut a, 16.0, (0.0, 0.0));
        // In front of the middle structure, ~ 207 cells away: at 0.5 cells
        // per tick the front gets there in ~ 420 ticks.
        let mut peak: f32 = 0.0;
        for _ in 0..700 {
            a.step(Input::default());
            peak = peak.max(a.value(255, 100).abs());
        }
        assert!(peak > 0.05, "peak {peak}");
    }

    /// The bursts an exchanger 100 cells right of the ship sends in 5
    /// seconds of fire, turning `input` into violet on its side `face`.
    fn exchanges(input: f32, face: Side, fire: [bool; 2]) -> usize {
        let exchanger = Structure::exchanger((192, 130, 210, 170), input, VIOLET, face);
        let mut a = Arena::with_layout((92.0, 150.0), &[exchanger]);
        let input = Input { fire, aim: (1.0, 0.0), ..Input::default() };
        (0..900).map(|_| a.step(input).exchanged.len()).sum()
    }

    #[test]
    fn an_exchanger_answers_to_its_color() {
        // Each color's exchanger, and the bursts it sends when fired at with
        // the left cannon, both, the right one: at least and at most. Both
        // cannons hold blue too, so they set blue off as well as the left
        // cannon alone.
        let fires = [[true, false], [true, true], [false, true]];
        let expected = [[(3, 9), (3, 9), (0, 0)], [(0, 0), (3, 9), (0, 0)], [(0, 0), (0, 1), (3, 9)]];
        for (&input, expected) in SHOT_LEVELS.iter().zip(expected) {
            for (fire, (least, most)) in fires.into_iter().zip(expected) {
                let sent = exchanges(input, Side::Left, fire);
                assert!((least..=most).contains(&sent), "λ {input}, fired {fire:?}: {sent} bursts");
            }
        }
    }

    #[test]
    fn both_cannons_are_no_way_to_break_red() {
        // Matching the color pays: at the same block, both cannons take more
        // than twice as long as the red one alone. (A change in how colors
        // are read once made them nearly as good, unnoticed.)
        let time = |fire: [bool; 2]| {
            let red = Structure::breakable((190, 128, 208, 173), SHOT_LEVELS[2]);
            let mut a = Arena::with_layout((100.0, 150.0), &[red]);
            let input = Input { fire, aim: (1.0, 0.0), ..Input::default() };
            (0..4000).find(|_| !a.step(input).broken.is_empty()).expect("it breaks in the end")
        };
        let (red, both) = (time([false, true]), time([true, true]));
        assert!(both > 2 * red, "red alone {red} ticks, both {both}");
    }

    #[test]
    fn an_exchanger_works_on_its_face_only() {
        for face in [Side::Right, Side::Top, Side::Bottom] {
            assert_eq!(exchanges(SHOT_LEVELS[0], face, [true, false]), 0, "{face:?}");
        }
    }

    #[test]
    fn an_exchanger_reflects_like_a_mirror() {
        // Blue fired at each face from 30° on one side of its normal, then on
        // the other, then straight at it: the green that comes back is
        // strongest on the other side, at the same angle.
        for (face, out) in [
            (Side::Right, (1.0f32, 0.0f32)),
            (Side::Left, (-1.0, 0.0)),
            (Side::Bottom, (0.0, 1.0)),
            (Side::Top, (0.0, -1.0)),
        ] {
            let across = (-out.1, out.0);
            // A point 160 cells from the face's middle, `deg` off its normal.
            let at = |deg: f32| {
                let (sin, cos) = deg.to_radians().sin_cos();
                (300.0 + 160.0 * (cos * out.0 + sin * across.0), 300.0 + 160.0 * (cos * out.1 + sin * across.1))
            };
            let half = |v: f32| if v == 0.0 { 40.0 } else { 9.0 };
            let (cx, cy) = (300.0 - 9.0 * out.0, 300.0 - 9.0 * out.1);
            let (w, h) = (half(out.0), half(out.1));
            let rect = ((cx - w) as usize, (cy - h) as usize, (cx + w) as usize, (cy + h) as usize);
            for from in [30.0f32, -30.0, 0.0] {
                let exchanger = Structure::exchanger(rect, SHOT_LEVELS[0], SHOT_LEVELS[1], face);
                let map =
                    Map { width: 600, height: 600, start: at(from), structures: vec![exchanger], ..Map::default() };
                let mut a = Arena::from_map(&map);
                let aim = (300.0 - at(from).0, 300.0 - at(from).1);
                let probes: Vec<f32> = (-6..=6).map(|k| k as f32 * 10.0).collect();
                let mut energy = vec![0.0; probes.len()];
                let mut sent = false;
                for _ in 0..500 {
                    let input = Input { fire: [!sent, false], aim, ..Input::default() };
                    if !a.step(input).exchanged.is_empty() {
                        sent = true;
                        // The aim itself, off the normal.
                        let green = a.field().bursts().find(|b| (b.wavelength() - SHOT_LEVELS[1]).abs() < 0.1);
                        let Some(Shape::Beam { aim: (ax, ay), .. }) = green.map(|b| b.shape) else { panic!("no beam") };
                        let angle = (ax * across.0 + ay * across.1).atan2(ax * out.0 + ay * out.1).to_degrees();
                        assert!((angle + from).abs() < 4.0, "{face:?}: from {from}° aimed at {angle}°");
                    }
                    for (e, &deg) in energy.iter_mut().zip(&probes) {
                        let (x, y) = at(deg);
                        let green = a.local_wavelength(x as usize, y as usize).is_some_and(|w| (w - 36.0).abs() < 5.0);
                        *e += if green { a.value(x as usize, y as usize).powi(2) } else { 0.0 };
                    }
                }
                assert!(sent, "{face:?} from {from}°: no burst");
                let strongest = energy.iter().cloned().fold(0.0, f32::max);
                let to = probes[energy.iter().position(|&e| e == strongest).unwrap()];
                assert!((to + from).abs() <= 10.0, "{face:?}: from {from}° to {to}°");
            }
        }
    }

    #[test]
    fn an_exchanger_must_be_hit_from_the_right_direction() {
        // The user's rule. A violet block right of the face's normal: fired
        // from the left, it breaks; from the right, it hardly suffers.
        let damage = |x: f32| {
            let map = Map::one_screen(
                (x, 200.0),
                vec![
                    Structure::exchanger((200, 30, 280, 48), SHOT_LEVELS[0], VIOLET, Side::Bottom),
                    Structure::breakable((370, 165, 388, 205), VIOLET),
                ],
            );
            map.check().unwrap();
            let mut a = Arena::from_map(&map);
            let input = Input { fire: [true, false], aim: (240.0 - x, -152.0), ..Input::default() };
            (0..2700).for_each(|_| drop(a.step(input)));
            a.structures()[1].damage()
        };
        let (left, right) = (damage(130.0), damage(350.0));
        assert!(left == 1.0 && right < 0.3, "from the left {left}, from the right {right}");
    }

    #[test]
    fn an_exchanger_sends_nothing_through_a_wall() {
        // A corridor along a wide face, the ship far to one side: the beam is
        // as slanted as can be, and starts far ahead.
        for depth in [30, 45, 60] {
            let far_wall = 60 + depth;
            let map = Map {
                width: 700,
                height: 300,
                start: (270.0, 60.0 + depth as f32 / 2.0),
                structures: vec![
                    Structure::exchanger((302, 42, 398, 60), SHOT_LEVELS[0], VIOLET, Side::Bottom),
                    Structure::scenery((0, far_wall, 700, far_wall + 6)),
                ],
                ..Map::default()
            };
            map.check().unwrap();
            let mut a = Arena::from_map(&map);
            let input = Input { fire: [true, false], aim: (80.0, -(depth as f32) / 2.0), ..Input::default() };
            let (mut sent, mut inside, mut beyond) = (0, 0.0f32, 0.0f32);
            for _ in 0..600 {
                sent += a.step(input).exchanged.len();
                for x in (100..600).step_by(10) {
                    inside = inside.max(a.value(x, 60 + depth / 2).abs());
                    beyond = beyond.max(a.value(x, far_wall + 20).abs());
                }
            }
            assert!(sent > 0 && inside > 0.1, "{depth} deep: {sent} bursts, {inside} in the corridor");
            // (A trace goes round the wall by the margin around the map.)
            assert!(beyond < 0.02, "{depth} deep: {beyond} past the wall");
        }
    }

    #[test]
    fn a_trigger_answers_to_its_color_and_stays_on() {
        let fires = [[true, false], [true, true], [false, true]];
        for (i, &color) in SHOT_LEVELS.iter().enumerate() {
            for (k, &fire) in fires.iter().enumerate() {
                let trigger = Structure::trigger((190, 138, 214, 162), color, 0);
                let mut a = Arena::with_layout((92.0, 150.0), &[trigger]);
                let input = Input { fire, aim: (1.0, 0.0), ..Input::default() };
                let set_off: usize = (0..720).map(|_| a.step(input).triggered.len()).sum();
                // Both cannons hold blue too (see the exchangers).
                let expected = i == k || (i, k) == (0, 1);
                assert_eq!(set_off, expected as usize, "λ {color}, fired {fire:?}");
                (0..1000).for_each(|_| drop(a.step(Input::default())));
                assert_eq!(a.structures()[0].is_on(), expected, "it stays as it is");
            }
        }
    }

    #[test]
    fn a_door_opens_once_all_its_triggers_are_on() {
        // A wall across the map with a door in it; a blue trigger, a red one,
        // and one of another lock.
        let map = Map::one_screen(
            (100.0, 150.0),
            vec![
                Structure::scenery((300, 0, 312, 130)),
                Structure::scenery((300, 170, 312, 300)),
                Structure::door((300, 130, 312, 170), 4),
                Structure::trigger((190, 40, 214, 64), SHOT_LEVELS[0], 4),
                Structure::trigger((190, 236, 214, 260), SHOT_LEVELS[2], 4),
                Structure::trigger((20, 20, 44, 44), SHOT_LEVELS[1], 5),
            ],
        );
        map.check().unwrap();
        let mut a = Arena::from_map(&map);
        let fire = |a: &mut Arena, fire: [bool; 2], aim: (f32, f32)| {
            let (mut triggered, mut opened) = (Vec::new(), Vec::new());
            for _ in 0..720 {
                let e = a.step(Input { fire, aim, ..Input::default() });
                triggered.extend(e.triggered);
                opened.extend(e.opened);
            }
            (triggered, opened)
        };
        assert_eq!(fire(&mut a, [true, false], (102.0, -98.0)), (vec![3], vec![]));
        assert!(a.is_wall(305, 150) && !a.structures()[2].is_broken(), "it waits for the other one");
        assert_eq!(
            a.lock(4).collect::<Vec<_>>(),
            [(Sign::Wave(SHOT_LEVELS[0]), true), (Sign::Wave(SHOT_LEVELS[2]), false)]
        );
        assert_eq!(fire(&mut a, [false, true], (102.0, 98.0)), (vec![4], vec![2]));
        assert!(!a.is_wall(305, 150) && a.structures()[2].is_broken());
        // The ship flies through.
        (0..500).for_each(|_| drop(a.step(Input { move_dir: (1.0, 0.0), ..Input::default() })));
        assert!(a.player().x > 330.0, "stopped at {}", a.player().x);
    }

    #[test]
    fn the_cannons_cannot_imitate_violet() {
        // Not even together, their overlaps reading as the colors in
        // between: 5 seconds of any fire leave a violet block unharmed.
        for fire in [[true, false], [false, true], [true, true]] {
            let target = Structure::breakable((180, 130, 198, 170), VIOLET);
            let mut a = Arena::with_layout((92.0, 150.0), &[target]);
            for _ in 0..900 {
                a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() });
            }
            let damage = a.structures()[0].damage();
            assert!(damage < 0.01, "fired {fire:?}: {damage}");
        }
    }
}
