// SPDX-License-Identifier: GPL-3.0-or-later
//! Structures: blocks on the map that waves bounce off.
//!
//! Two independent properties (see docs/ROADMAP.md, V2):
//! - **Breakable, exchanger or scenery.** Scenery only reflects, but for the rock
//!   around the adventure's path, which absorbs all waves alike. A breakable
//!   structure's surface absorbs part of each wave, the more so the closer
//!   the wave's wavelength is to the structure's color; what it absorbs
//!   damages it, and past its strength it breaks. An exchanger absorbs
//!   likewise, on one side, and reflects another color.
//! - **Fixed or mobile.** A mobile structure patrols back and forth; that
//!   changes nothing else.
//!
//! A structure has any shape (see `Footprint`); a rectangle is the
//! simplest. Positions in map cells. The structure only keeps its own
//! state; the arena applies it to the wave field (see `Arena::step`).

use std::sync::Arc;

use crate::footprint::{Footprint, Side};
use crate::tuning::{
    ABSORPTION_BAND, BEDROCK_ECHO, BURST_AMPLITUDE, BURST_CYCLES, DAMAGE_PER_ENERGY, EXCHANGER_APERTURE,
    EXCHANGER_CHARGE, EXCHANGER_GAIN, EXCHANGER_MEMORY, LEVEL_STRENGTH, SHOT_LEVELS, SKIN_ABSORPTION,
    SKIN_DEPTH_PER_WAVELENGTH, STRENGTH_AREA, STRUCTURE_SPEED, STRUCTURE_STRENGTH, WAVE_STEPS_PER_TICK,
};
use crate::wave::{SurfaceCell, surface_factor};
use crate::weapon::{LONGEST_WAVELENGTH, MIN_SHOT_WAVELENGTH, shot_strength};
use crate::{Burst, MIN_WAVELENGTH, SPEED};

/// A rectangle of map cells: (left, top, right, bottom), right and bottom
/// exclusive.
pub type Rect = (usize, usize, usize, usize);

/// How fast the stress gauge (recent absorption) fades, per tick.
const STRESS_DECAY: f32 = 0.95;
/// Recent damage per tick shown as full stress (in damage units, so that it
/// does not depend on the grid: `DAMAGE_PER_ENERGY` carries that).
const FULL_STRESS: f32 = 0.0018;
/// Fastest patrol, in cells per tick: one cell at a time, so that a
/// structure never jumps a wall.
pub const MAX_PATROL_SPEED: f32 = 1.0;
/// How far ahead of an exchanger its burst starts, in cells: clear of its
/// face, the source of a beam being two lines.
const EXCHANGER_MUZZLE: f32 = 4.0;
/// How much farther ahead it starts for a slanted beam, in half-widths of
/// its source times the slant's sine.
const EXCHANGER_CLEAR: f32 = 1.5;
/// The most slanted beam it sends, as the sine of its angle to the face's
/// normal (60°).
const EXCHANGER_MAX_SIN: f32 = 0.866;
/// Open ground a map must leave in front of its face, in cells.
const EXCHANGER_ROOM: usize = 12;
/// Ticks a blocked patrol waits before turning back (2 seconds).
const PATROL_PATIENCE: u32 = 360;

/// Whether a structure can break.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Reflects waves, never breaks.
    Scenery,
    /// Absorbs waves near its color and breaks past its strength.
    Breakable {
        /// The wavelength it absorbs best, in cells: its color on screen.
        color: f32,
        /// Damage it takes before breaking.
        strength: f32,
    },
    /// A mirror that changes the color of the waves on one of its sides.
    Exchanger(Exchanger),
}

/// What an exchanger does: hit long enough on its `face` by waves near its
/// `input` color, it sends a burst of its `output` color back, as a mirror
/// would: at the same angle as the waves came in, on the other side of the
/// face's normal. Never breaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exchanger {
    /// The wavelength it takes in, in cells.
    pub input: f32,
    /// The wavelength it sends out, in cells.
    pub output: f32,
    /// The side it works on; the others only reflect, like scenery.
    pub face: Side,
}

impl Exchanger {
    /// The axis along its face: a step of one cell, right or down.
    pub(crate) fn along(&self) -> (usize, usize) {
        match self.face {
            Side::Top | Side::Bottom => (1, 0),
            Side::Left | Side::Right => (0, 1),
        }
    }
}

/// What a structure's skin absorbs: its energy (see `absorbed`), and for an
/// exchanger that energy times the way the waves go along its face: the sine
/// of their angle to its normal (see `sideways`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Absorbed {
    pub(crate) energy: f32,
    pub(crate) sideways: f32,
}

/// The unit vector out of a shape through this side.
pub fn outward(side: Side) -> (f32, f32) {
    match side {
        Side::Top => (0.0, -1.0),
        Side::Bottom => (0.0, 1.0),
        Side::Left => (-1.0, 0.0),
        Side::Right => (1.0, 0.0),
    }
}

/// Whether a structure moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motion {
    /// Stays where it is.
    Fixed,
    /// Goes back and forth between its starting place and that place moved
    /// by `offset` cells, at `speed` cells per tick.
    Patrol {
        /// How far the far end of the patrol is, in cells.
        offset: (i32, i32),
        /// Cells per tick.
        speed: f32,
    },
    /// Heads for the player's ship, a cell at a time, going round what is
    /// in the way as it can, at `speed` cells per tick.
    Seek {
        /// Cells per tick.
        speed: f32,
    },
}

/// A shield that comes and goes: the structure moves for `moving` ticks,
/// then stops, shielded, for `resting` ticks. Shielded, it absorbs nothing
/// and so takes no damage: it can only be broken while it moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shield {
    /// Ticks it moves, unshielded.
    pub moving: u32,
    /// Ticks it then rests, shielded.
    pub resting: u32,
}

/// A generator of small ships: every `every` ticks it sends out one, as
/// long as fewer than `max_alive` of its ships are still standing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spawner {
    /// Ticks between two ships.
    pub every: u64,
    /// Most of its ships standing at once.
    pub max_alive: usize,
}

/// What makes a breakable structure an enemy of a wave, and its state as
/// one.
#[derive(Clone, Debug, Default, PartialEq)]
struct Enemy {
    /// Its shield, if it has one, the tick of its cycle, and whether it is
    /// up now.
    shield: Option<Shield>,
    shield_tick: u32,
    shielded: bool,
    /// What it generates, if it is a generator, and the ticks since its
    /// last ship.
    spawner: Option<Spawner>,
    since_spawn: u64,
    /// The generator that sent it out, if any (an index in the arena).
    parent: Option<usize>,
    /// For a seeker going round something in its way: the way it slides
    /// (one cell), kept until its way ahead is clear.
    detour: Option<(i64, i64)>,
}

/// What scenery is made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Material {
    /// Rocks and walls: they reflect waves.
    Plain,
    /// Reflects like any wall, but shown as a mirror.
    Mirror,
    /// Swallows most of the waves (see `Structure::bedrock_shaped`).
    Bedrock,
}

/// A structure on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    /// Its shape, shared between copies.
    shape: Arc<Footprint>,
    /// Its skin's cells relative to its shape's box, with their share of
    /// the skin's absorption (see `skin`): worked out once.
    skin: Arc<[(i64, i64, f32)]>,
    /// Where its shape's box starts, at first.
    home: (usize, usize),
    /// Where it is now.
    at: (usize, usize),
    kind: Kind,
    motion: Motion,
    damage: f32,
    broken: bool,
    /// Recent absorption, fading: how hard it is being hit right now.
    recent: f32,
    /// Patrol progress, in cells along the way, and direction (+1 or -1).
    travel: f32,
    heading: f32,
    /// A patrol step to other cells, waiting for the arena to allow it:
    /// where it goes, and the travel and heading it leads to.
    pending: Option<((usize, usize), f32, f32)>,
    /// Ticks its patrol has been blocked in a row.
    blocked_for: u32,
    /// What it is made of, if scenery.
    material: Material,
    /// Its cells that absorb waves (empty: it reflects them). In map cells,
    /// unlike `skin`: only scenery has some, and it never moves.
    surface: Arc<[SurfaceCell]>,
    /// If it is an enemy of a wave (always breakable): its state as one.
    enemy: Option<Enemy>,
    /// For an exchanger: what it took in, as a share of what makes it send
    /// a burst, and the ticks its last burst still lasts.
    charge: f32,
    busy: u32,
    /// The share of that charge times the way its waves came (see
    /// `Absorbed::sideways`): divided by the charge, their mean angle's sine.
    lean: f32,
}

/// Splits a rectangle into where it starts and its shape.
fn placed(rect: Rect) -> ((usize, usize), Footprint) {
    let (x0, y0, x1, y1) = rect;
    assert!(x0 < x1 && y0 < y1, "rectangle {rect:?} has no cells");
    ((x0, y0), Footprint::rect(x1 - x0, y1 - y0))
}

impl Structure {
    /// Rectangular scenery: reflects, never breaks.
    pub fn scenery(rect: Rect) -> Self {
        let (at, shape) = placed(rect);
        Self::scenery_shaped(at, shape)
    }

    /// Scenery of any shape, its box starting at `at`.
    pub fn scenery_shaped(at: (usize, usize), shape: Footprint) -> Self {
        Self::new(at, shape, Kind::Scenery)
    }

    /// A rectangular breakable structure of this color (the wavelength it
    /// absorbs best, in cells, a shot's or violet), as strong as
    /// its area makes it (see `STRUCTURE_STRENGTH`).
    pub fn breakable(rect: Rect, color: f32) -> Self {
        let (at, shape) = placed(rect);
        Self::breakable_shaped(at, shape, color)
    }

    /// A breakable structure of any shape, its box starting at `at` (see
    /// `breakable`).
    pub fn breakable_shaped(at: (usize, usize), shape: Footprint, color: f32) -> Self {
        assert!(
            (MIN_SHOT_WAVELENGTH..=LONGEST_WAVELENGTH).contains(&color),
            "color {color} is not a wave's: nothing could break it"
        );
        let level = SHOT_LEVELS.iter().position(|&l| l == color).map_or(1.0, |k| LEVEL_STRENGTH[k]);
        let strength = STRUCTURE_STRENGTH * shape.area() as f32 / STRENGTH_AREA * level;
        Self::new(at, shape, Kind::Breakable { color, strength })
    }

    fn new(at: (usize, usize), shape: Footprint, kind: Kind) -> Self {
        let motion = Motion::Fixed;
        let (damage, recent, travel, heading) = (0.0, 0.0, 0.0, 1.0);
        let (pending, blocked_for) = (None, 0);
        let depth = skin_depth(kind);
        let skin = shape.rings(depth).into_iter().map(|(x, y, ring)| (x, y, (depth + 1 - ring) as f32 / depth as f32));
        // An exchanger only takes waves in through one side.
        let (w, h) = (shape.size().0 as i64, shape.size().1 as i64);
        let takes_in = |x: i64, y: i64| match kind {
            Kind::Exchanger(Exchanger { face, .. }) => match face {
                Side::Left => x < 0 && (0..h).contains(&y),
                Side::Right => x >= w && (0..h).contains(&y),
                Side::Top => y < 0 && (0..w).contains(&x),
                Side::Bottom => y >= h && (0..w).contains(&x),
            },
            Kind::Breakable { .. } | Kind::Scenery => true,
        };
        let skin = skin.filter(|&(x, y, _)| takes_in(x, y));
        let (shape, skin) = (Arc::new(shape), skin.collect());
        Self {
            shape,
            skin,
            home: at,
            at,
            kind,
            motion,
            damage,
            broken: false,
            recent,
            travel,
            heading,
            pending,
            blocked_for,
            material: Material::Plain,
            surface: Arc::new([]),
            enemy: None,
            charge: 0.0,
            busy: 0,
            lean: 0.0,
        }
    }

    /// A mirror of any shape, its box starting at `at`: scenery that the
    /// game shows as a reflecting element.
    pub fn mirror_shaped(at: (usize, usize), shape: Footprint) -> Self {
        Self { material: Material::Mirror, ..Self::scenery_shaped(at, shape) }
    }

    /// The rock around the adventure's path, its box starting at `at`:
    /// scenery that swallows most of the waves along its outline (see
    /// `tuning::BEDROCK_ECHO`).
    pub fn bedrock_shaped(at: (usize, usize), shape: Footprint) -> Self {
        let mut cells = Vec::new();
        for edge in shape.outline() {
            let ((x0, y0), (x1, y1)) = (edge.from, edge.to);
            let (x0, y0, x1, y1) = (x0 + at.0, y0 + at.1, x1 + at.0, y1 + at.1);
            match edge.side {
                // No open cell off the map.
                Side::Top if y0 == 0 => {}
                Side::Left if x0 == 0 => {}
                Side::Top => cells.extend((x0..x1).map(|x| ((x, y0), (x, y0 - 1)))),
                Side::Bottom => cells.extend((x0..x1).map(|x| ((x, y0 - 1), (x, y0)))),
                Side::Left => cells.extend((y0..y1).map(|y| ((x0, y), (x0 - 1, y)))),
                Side::Right => cells.extend((y0..y1).map(|y| ((x0 - 1, y), (x0, y)))),
            }
        }
        let factor = surface_factor(BEDROCK_ECHO);
        // A cell's open neighbors in a row, as the solver asks.
        cells.sort_by_key(|&((x, y), open)| (y, x, open));
        let surface = cells
            .chunk_by(|a, b| a.0 == b.0)
            .flat_map(|sides| {
                sides.iter().map(|&(at, open)| SurfaceCell { at, open, share: 1.0 / sides.len() as f32, factor })
            })
            .collect();
        Self { material: Material::Bedrock, surface, ..Self::scenery_shaped(at, shape) }
    }

    /// A rectangular exchanger (see `Exchanger`), turning `input` into
    /// `output` on its side `face`.
    pub fn exchanger(rect: Rect, input: f32, output: f32, face: Side) -> Self {
        for color in [input, output] {
            assert!((MIN_SHOT_WAVELENGTH..=LONGEST_WAVELENGTH).contains(&color), "no wave has the color {color}");
        }
        assert!((input - output).abs() > ABSORPTION_BAND, "an exchanger from {input} to {output} would feed itself");
        let (at, shape) = placed(rect);
        Self::new(at, shape, Kind::Exchanger(Exchanger { input, output, face }))
    }

    /// What it exchanges, if it is an exchanger.
    pub fn exchange(&self) -> Option<Exchanger> {
        match self.kind {
            Kind::Exchanger(e) => Some(e),
            Kind::Breakable { .. } | Kind::Scenery => None,
        }
    }

    /// For an exchanger: the cells in front of its face that must be open
    /// for waves to come and go, or `None` if they are not all on the map.
    pub(crate) fn face_room(&self) -> Option<Rect> {
        let (x0, y0, x1, y1) = self.bounds();
        match self.exchange()?.face {
            Side::Right => Some((x1, y0, x1 + EXCHANGER_ROOM, y1)),
            Side::Left => Some((x0.checked_sub(EXCHANGER_ROOM)?, y0, x0, y1)),
            Side::Bottom => Some((x0, y1, x1, y1 + EXCHANGER_ROOM)),
            Side::Top => Some((x0, y0.checked_sub(EXCHANGER_ROOM)?, x1, y0)),
        }
    }

    /// For an exchanger: how close it is to sending its next burst, 0 to 1.
    pub fn charge(&self) -> f32 {
        self.charge.min(1.0)
    }

    /// For an exchanger: sends its burst if it took in enough and the last
    /// one is over. A strong wave held on it makes it fire again and again.
    /// The burst leaves from its whole face; its source is in map cells.
    pub(crate) fn discharge(&mut self) -> Option<Burst> {
        let Kind::Exchanger(Exchanger { output, face, .. }) = self.kind else { return None };
        self.busy = self.busy.saturating_sub(1);
        if self.charge < 1.0 || self.busy > 0 {
            return None;
        }
        // Mirror's law: as much along the face as the waves that came, and
        // back out along its normal.
        let sin = (self.lean / self.charge).clamp(-EXCHANGER_MAX_SIN, EXCHANGER_MAX_SIN);
        let cos = (1.0 - sin * sin).sqrt();
        (self.charge, self.lean) = (0.0, 0.0);
        let (out_x, out_y) = outward(face);
        let (along_x, along_y) = if out_x != 0.0 { (0.0, 1.0) } else { (1.0, 0.0) };
        let aim = (cos * out_x + sin * along_x, cos * out_y + sin * along_y);
        let (w, h) = self.shape.size();
        let (thick, wide) = if out_x != 0.0 { (w, h) } else { (h, w) };
        let aperture = EXCHANGER_APERTURE * wide as f32 / 2.0;
        // The source is a line across the aim: far enough ahead for its end
        // not to meet the face.
        let ahead = thick as f32 / 2.0 + EXCHANGER_MUZZLE + EXCHANGER_CLEAR * aperture * sin.abs();
        let (cx, cy) = self.center();
        let (x, y) = ((cx + out_x * ahead).max(0.0) as usize, (cy + out_y * ahead).max(0.0) as usize);
        let burst = Burst {
            amplitude: BURST_AMPLITUDE * EXCHANGER_GAIN * shot_strength(output),
            cycles: BURST_CYCLES,
            ..Burst::beam(x, y, output, aim, aperture)
        };
        self.busy = burst.duration().div_ceil(WAVE_STEPS_PER_TICK) as u32;
        Some(burst)
    }

    /// The same breakable structure, heading for the player's ship at
    /// `speed` cells per tick (at most 1).
    pub fn seeking(self, speed: f32) -> Self {
        assert!(self.is_breakable(), "only a breakable structure can be an enemy");
        assert!(speed > 0.0 && speed <= MAX_PATROL_SPEED, "speed {speed} must be above 0 and at most 1 cell per tick");
        Self { motion: Motion::Seek { speed }, ..self }
    }

    /// The same breakable structure, as an enemy of a wave.
    pub fn as_enemy(self) -> Self {
        assert!(self.is_breakable(), "only a breakable structure can be an enemy");
        let enemy = Some(self.enemy.clone().unwrap_or_default());
        Self { enemy, ..self }
    }

    /// The same enemy, with a shield that comes and goes (see `Shield`),
    /// starting its cycle `phase` ticks in.
    pub fn with_shield(self, shield: Shield, phase: u32) -> Self {
        assert!(shield.moving > 0 && shield.resting > 0, "a shield cycle needs both phases");
        let mut s = self.as_enemy();
        let e = s.enemy.as_mut().expect("an enemy");
        e.shield = Some(shield);
        e.shield_tick = phase % (shield.moving + shield.resting);
        e.shielded = e.shield_tick >= shield.moving;
        s
    }

    /// The same enemy, generating small ships (see `Spawner`).
    pub fn spawning(self, spawner: Spawner) -> Self {
        assert!(spawner.every > 0, "a generator needs time between ships");
        let mut s = self.as_enemy();
        s.enemy.as_mut().expect("an enemy").spawner = Some(spawner);
        s
    }

    /// The same enemy, sent out by generator `parent`.
    pub(crate) fn sent_by(self, parent: usize) -> Self {
        let mut s = self.as_enemy();
        s.enemy.as_mut().expect("an enemy").parent = Some(parent);
        s
    }

    /// Whether it is a mirror.
    pub fn is_mirror(&self) -> bool {
        self.material == Material::Mirror
    }

    /// Whether it is the rock around the adventure's path.
    pub fn is_bedrock(&self) -> bool {
        self.material == Material::Bedrock
    }

    /// Its cells that absorb waves, if any.
    pub(crate) fn surface(&self) -> &[SurfaceCell] {
        &self.surface
    }

    /// Whether it is an enemy of a wave.
    pub fn is_enemy(&self) -> bool {
        self.enemy.is_some()
    }

    /// Its shield, if it has one.
    pub fn shield(&self) -> Option<Shield> {
        self.enemy.as_ref().and_then(|e| e.shield)
    }

    /// Whether its shield is up now: it neither moves nor absorbs.
    pub fn is_shielded(&self) -> bool {
        self.enemy.as_ref().is_some_and(|e| e.shielded)
    }

    /// What it generates, if it is a generator.
    pub fn spawner(&self) -> Option<Spawner> {
        self.enemy.as_ref().and_then(|e| e.spawner)
    }

    /// The generator that sent it out, if any.
    pub fn parent(&self) -> Option<usize> {
        self.enemy.as_ref().and_then(|e| e.parent)
    }

    /// The way a seeker slides round what is in its way, if it does.
    pub(crate) fn detour(&self) -> Option<(i64, i64)> {
        self.enemy.as_ref().and_then(|e| e.detour)
    }

    pub(crate) fn set_detour(&mut self, detour: Option<(i64, i64)>) {
        if let Some(e) = self.enemy.as_mut() {
            e.detour = detour;
        }
    }

    /// Advances its shield's cycle by one tick.
    pub(crate) fn update_shield(&mut self) {
        let Some(e) = self.enemy.as_mut() else { return };
        if let Some(shield) = e.shield {
            e.shield_tick = (e.shield_tick + 1) % (shield.moving + shield.resting);
            e.shielded = e.shield_tick >= shield.moving;
        }
    }

    /// For a standing generator: counts a tick, and says whether a ship is
    /// due now (every `Spawner::every` ticks, its own clock).
    pub(crate) fn spawn_due(&mut self) -> bool {
        let broken = self.broken;
        let Some(e) = self.enemy.as_mut() else { return false };
        let Some(spawner) = e.spawner else { return false };
        if broken {
            return false;
        }
        e.since_spawn += 1;
        if e.since_spawn < spawner.every {
            return false;
        }
        e.since_spawn = 0;
        true
    }

    /// Its strength, if it is breakable: the damage it takes before
    /// breaking.
    pub fn strength(&self) -> Option<f32> {
        match self.kind {
            Kind::Breakable { strength, .. } => Some(strength),
            Kind::Exchanger(_) | Kind::Scenery => None,
        }
    }

    /// For a seeking structure that may move this tick: whether a step of
    /// one cell is due now (its speed builds up over the ticks).
    pub(crate) fn seek_step_due(&mut self) -> bool {
        let Motion::Seek { speed } = self.motion else { return false };
        if self.broken || self.is_shielded() {
            return false;
        }
        self.travel += speed;
        if self.travel < 1.0 {
            return false;
        }
        self.travel -= 1.0;
        true
    }

    /// The middle of its box, in map cells.
    pub fn center(&self) -> (f32, f32) {
        let (x0, y0, x1, y1) = self.bounds();
        ((x0 + x1) as f32 / 2.0, (y0 + y1) as f32 / 2.0)
    }

    /// Goes there (its box's top-left corner, in map cells): the arena
    /// checked the way is clear.
    pub(crate) fn move_to(&mut self, at: (usize, usize)) {
        self.at = at;
    }

    /// Breaks it at once (it rammed the player's ship).
    pub(crate) fn wreck(&mut self) {
        if let Kind::Breakable { strength, .. } = self.kind {
            self.damage = strength;
            self.broken = true;
        }
    }

    /// The same structure with this strength (positive), if it is breakable.
    pub fn with_strength(self, strength: f32) -> Self {
        assert!(strength > 0.0 && strength.is_finite(), "strength {strength} must be a positive number");
        match self.kind {
            Kind::Breakable { color, .. } => Self { kind: Kind::Breakable { color, strength }, ..self },
            Kind::Exchanger(_) | Kind::Scenery => self,
        }
    }

    /// The same structure, patrolling up to `offset` cells away and back at
    /// the default speed.
    pub fn patrolling(self, offset: (i32, i32)) -> Self {
        Self { motion: Motion::Patrol { offset, speed: STRUCTURE_SPEED }, ..self }
    }

    /// The same patrolling structure at this speed, in cells per tick: at
    /// most 1, so that it moves one cell at a time and never jumps a wall.
    /// Call it after `patrolling`.
    pub fn with_speed(self, speed: f32) -> Self {
        assert!(speed > 0.0 && speed <= MAX_PATROL_SPEED, "speed {speed} must be above 0 and at most 1 cell per tick");
        match self.motion {
            Motion::Patrol { offset, .. } => Self { motion: Motion::Patrol { offset, speed }, ..self },
            Motion::Seek { .. } => Self { motion: Motion::Seek { speed }, ..self },
            Motion::Fixed => panic!("only a patrolling structure has a speed: call `patrolling` first"),
        }
    }

    /// Whether it has a skin that absorbs waves (the adventure's rock
    /// absorbs by its surface instead).
    pub(crate) fn absorbs(&self) -> bool {
        self.kind != Kind::Scenery && !self.broken
    }

    /// Breakable, exchanger or scenery.
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// Fixed or patrolling.
    pub fn motion(&self) -> Motion {
        self.motion
    }

    /// Whether it can break (not scenery).
    pub fn is_breakable(&self) -> bool {
        matches!(self.kind, Kind::Breakable { .. })
    }

    /// The wavelength it absorbs best, for a breakable structure.
    pub fn color(&self) -> Option<f32> {
        match self.kind {
            Kind::Breakable { color, .. } => Some(color),
            Kind::Exchanger(_) | Kind::Scenery => None,
        }
    }

    /// Its shape.
    pub fn shape(&self) -> &Footprint {
        &self.shape
    }

    /// Where its shape's box starts now, in map cells.
    pub fn position(&self) -> (usize, usize) {
        self.at
    }

    /// The box around the cells it covers now.
    pub fn bounds(&self) -> Rect {
        let (w, h) = self.shape.size();
        (self.at.0, self.at.1, self.at.0 + w, self.at.1 + h)
    }

    /// The map cells it covers now.
    pub fn cells(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.cells_at(self.at)
    }

    /// The map cells it would cover with its box at `at`.
    pub(crate) fn cells_at(&self, at: (usize, usize)) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.shape.cells().map(move |(x, y)| (x + at.0, y + at.1))
    }

    /// Whether, with its box at `at`, it would share a cell with `other`
    /// where that one is now.
    pub(crate) fn overlaps_at(&self, at: (usize, usize), other: &Structure) -> bool {
        let (w, h) = self.shape.size();
        if !rects_overlap((at.0, at.1, at.0 + w, at.1 + h), other.bounds()) {
            return false;
        }
        let (ox, oy) = other.at;
        // Only where the boxes meet: a corridor's walls are large.
        self.spans_at(at, other.bounds())
            .any(|(y, x0, x1)| (x0..x1).any(|x| other.shape.covers(x as i64 - ox as i64, y as i64 - oy as i64)))
    }

    /// Whether it shares a cell with `other`.
    pub fn overlaps(&self, other: &Structure) -> bool {
        self.overlaps_at(self.at, other)
    }

    /// Whether, with its box at `at`, it would cover a cell of `rect`.
    pub(crate) fn covers_any_at(&self, at: (usize, usize), rect: Rect) -> bool {
        self.spans_at(at, rect).next().is_some()
    }

    /// The map cells of `rect` it covers now, as runs along rows: (row,
    /// left, right), right exclusive. Costs what falls in `rect`, not the
    /// structure's size.
    pub fn spans_in(&self, rect: Rect) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        self.spans_at(self.at, rect)
    }

    /// `spans_in`, with its box at `at`.
    fn spans_at(&self, at: (usize, usize), rect: Rect) -> impl Iterator<Item = (usize, usize, usize)> + '_ {
        let (left, top, right, bottom) = rect;
        // Runs are sorted by row.
        let spans = self.shape.spans();
        let from = spans.partition_point(|&(y, _, _)| y + at.1 < top);
        let to = spans.partition_point(|&(y, _, _)| y + at.1 < bottom).max(from);
        spans[from..to].iter().filter_map(move |&(y, x0, x1)| {
            let (x0, x1) = ((x0 + at.0).max(left), (x1 + at.0).min(right));
            (x0 < x1).then_some((y + at.1, x0, x1))
        })
    }

    /// Whether it covers a cell of `rect`.
    pub fn covers_any(&self, rect: Rect) -> bool {
        self.covers_any_at(self.at, rect)
    }

    /// Whether it broke (it then covers no cell and absorbs nothing).
    pub fn is_broken(&self) -> bool {
        self.broken
    }

    /// Damage taken, from 0 (intact) to 1 (about to break). Always 0 for
    /// scenery.
    pub fn damage(&self) -> f32 {
        match self.kind {
            Kind::Breakable { strength, .. } => (self.damage / strength).min(1.0),
            Kind::Exchanger(_) | Kind::Scenery => 0.0,
        }
    }

    /// How hard it is being hit right now, from 0 to 1: recent absorption.
    /// Always 0 for scenery, which absorbs nothing.
    pub fn stress(&self) -> f32 {
        (self.recent * DAMAGE_PER_ENERGY / FULL_STRESS).min(1.0)
    }

    /// Velocity damping of its skin, at its edge, for a wave of this
    /// wavelength: how much it absorbs. Zero for scenery, broken
    /// structures and shielded ones.
    pub(crate) fn absorption(&self, wavelength: f32) -> f32 {
        match self.kind {
            Kind::Breakable { color, .. } if !self.broken && !self.is_shielded() => {
                SKIN_ABSORPTION * sensitivity(color, wavelength)
            }
            Kind::Exchanger(e) => SKIN_ABSORPTION * sensitivity(e.input, wavelength),
            Kind::Breakable { .. } | Kind::Scenery => 0.0,
        }
    }

    /// Thickness of its skin, in cells: proportional to its color, so that
    /// a structure absorbs about the same share of a wave of its own color
    /// whatever that color is (a skin thin next to the wavelength reflects
    /// much of the wave, a thick one swallows it).
    pub(crate) fn skin_depth(&self) -> usize {
        skin_depth(self.kind)
    }

    /// Cells of its skin within `area` (left, top, right, bottom,
    /// exclusive; map cells): the rings around it, each with its share of
    /// the skin's absorption: 1 against the structure, fading outward.
    pub(crate) fn skin(&self, area: (usize, usize, usize, usize)) -> impl Iterator<Item = (usize, usize, f32)> + '_ {
        let (left, top, right, bottom) = area;
        let (x0, y0) = (self.at.0 as i64, self.at.1 as i64);
        let (w, h) = self.shape.size();
        let d = self.skin_depth();
        // Nothing to walk when the skin's box misses the area.
        let near = rects_overlap(
            (self.at.0.saturating_sub(d), self.at.1.saturating_sub(d), self.at.0 + w + d, self.at.1 + h + d),
            area,
        );
        let skin: &[_] = if near { &self.skin } else { &[] };
        skin.iter().filter_map(move |&(dx, dy, share)| {
            let (x, y) = (x0 + dx, y0 + dy);
            let inside = x >= left as i64 && y >= top as i64 && x < right as i64 && y < bottom as i64;
            inside.then_some((x as usize, y as usize, share))
        })
    }

    /// Takes in what its skin absorbed this tick (see `absorbed`). Returns
    /// true if it breaks now.
    pub(crate) fn absorb(&mut self, Absorbed { energy, sideways }: Absorbed) -> bool {
        if let Kind::Exchanger(_) = self.kind {
            // It forgets little by little: faint echoes never add up.
            let share = DAMAGE_PER_ENERGY / EXCHANGER_CHARGE;
            self.charge = self.charge * EXCHANGER_MEMORY + energy * share;
            self.lean = self.lean * EXCHANGER_MEMORY + sideways * share;
            return false;
        }
        let Kind::Breakable { strength, .. } = self.kind else { return false };
        if self.broken {
            return false;
        }
        self.recent = self.recent * STRESS_DECAY + energy;
        self.damage += energy * DAMAGE_PER_ENERGY;
        if self.damage >= strength {
            self.broken = true;
        }
        self.broken
    }

    /// Advances its patrol by one tick. If that takes it to other cells,
    /// returns them without going there: the arena then calls `move_on` if
    /// the way is clear, or `blocked` if it is not.
    pub(crate) fn advance_patrol(&mut self) -> Option<(usize, usize)> {
        let Motion::Patrol { offset, speed } = self.motion else { return None };
        let length = offset.0.abs().max(offset.1.abs()) as f32;
        if self.broken || self.is_shielded() || length == 0.0 {
            return None;
        }
        let travel = (self.travel + self.heading * speed).clamp(0.0, length);
        // Turn around at both ends.
        let heading = if travel == 0.0 || travel == length { -self.heading } else { self.heading };
        let t = travel / length;
        let shift = |home: usize, by: i32| (home as f32 + by as f32 * t).round().max(0.0) as usize;
        let next = (shift(self.home.0, offset.0), shift(self.home.1, offset.1));
        if next == self.at {
            (self.travel, self.heading) = (travel, heading);
            None
        } else {
            self.pending = Some((next, travel, heading));
            Some(next)
        }
    }

    /// Goes to the cells `advance_patrol` proposed.
    pub(crate) fn move_on(&mut self) {
        if let Some((at, travel, heading)) = self.pending.take() {
            (self.at, self.travel, self.heading) = (at, travel, heading);
            self.blocked_for = 0;
        }
    }

    /// The way `advance_patrol` proposed is blocked: stay and wait for it to
    /// clear; blocked for too long, go back the other way. Waiting rather
    /// than turning at once keeps a structure from shuttling back and forth
    /// a cell at a time next to whatever blocks it.
    pub(crate) fn blocked(&mut self) {
        self.pending = None;
        self.blocked_for += 1;
        if self.blocked_for >= PATROL_PATIENCE {
            self.heading = -self.heading;
            self.blocked_for = 0;
        }
    }
}

/// Thickness of a structure's skin, in cells (see `Structure::skin_depth`).
fn skin_depth(kind: Kind) -> usize {
    let color = match kind {
        Kind::Breakable { color, .. } => color,
        Kind::Exchanger(e) => e.input,
        Kind::Scenery => MIN_WAVELENGTH,
    };
    ((color * SKIN_DEPTH_PER_WAVELENGTH).round() as usize).max(1)
}

/// Whether two rectangles share a cell.
pub(crate) fn rects_overlap((x0, y0, x1, y1): Rect, (a0, b0, a1, b1): Rect) -> bool {
    x0 < a1 && a0 < x1 && y0 < b1 && b0 < y1
}

/// How strongly a structure of this color absorbs this wavelength, from 1
/// (its own color) down toward 0 far from it.
pub(crate) fn sensitivity(color: f32, wavelength: f32) -> f32 {
    (-((wavelength - color) / ABSORPTION_BAND).powi(2)).exp()
}

/// What a skin cell absorbs in one solver step, from its velocity, the
/// wavelength passing there and its damping. The damping takes that share of the
/// cell's motion away. What it takes is counted so that a shot of a given
/// height does the same damage whatever its wavelength: wave height
/// squared (velocity over angular frequency, squared), divided by the
/// wavelength, because a shot lasts 3 periods and a long wave keeps
/// working on a structure for proportionally longer. The frequency then
/// only matters through the structure's color and the shot's strength, as
/// the game intends. It is summed over cells and steps, so a finer grid
/// makes it larger: `DAMAGE_PER_ENERGY` must then be tuned again (a test
/// pins one shot's damage).
pub(crate) fn absorbed(velocity: f32, wavelength: f32, damping: f32) -> f32 {
    let height = velocity * wavelength / (std::f32::consts::TAU * SPEED);
    damping * (2.0 - damping) * height * height * MIN_WAVELENGTH / wavelength
}

/// What a skin cell absorbs (see `absorbed`) times the sine of the angle at
/// which the waves arrive on the face it is in front of, from how much the
/// wave rises along that face there: a wave that runs along it at `SPEED` /
/// sine moves by -`slope` · `SPEED` / sine. Exact for a plane wave, its echo
/// off the face included: both run along the face at the same speed.
pub(crate) fn sideways(velocity: f32, slope: f32, wavelength: f32, damping: f32) -> f32 {
    // `absorbed` grows as velocity²: one of the two is replaced.
    let per_square = absorbed(1.0, wavelength, damping);
    -per_square * velocity * SPEED * slope
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;
    use crate::tuning::VIOLET;

    fn energy(energy: f32) -> Absorbed {
        Absorbed { energy, sideways: 0.0 }
    }

    #[test]
    fn what_falls_in_a_rectangle_is_found_without_walking_every_cell() {
        // Against a plain walk over every cell, on ragged shapes, some with
        // whole rows empty.
        let mut rng = Rng::new(99);
        let ragged = |rng: &mut Rng| {
            let (w, h, gap) = (rng.range(1, 14), rng.range(1, 14), rng.below(14));
            let mut cells = vec![(rng.below(w), rng.below(h))];
            cells.extend((0..h).flat_map(|y| (0..w).map(move |x| (x, y))).filter(|c| c.1 != gap && rng.chance(0.45)));
            let (shape, _) = Footprint::from_cells(cells).unwrap();
            Structure::scenery_shaped((rng.below(20), rng.below(20)), shape)
        };
        for _ in 0..3000 {
            let (a, b) = (ragged(&mut rng), ragged(&mut rng));
            let (x0, y0) = (rng.below(36), rng.below(36));
            let rect = (x0, y0, x0 + rng.below(16), y0 + rng.below(16));
            let found: Vec<_> = a.spans_in(rect).flat_map(|(y, x0, x1)| (x0..x1).map(move |x| (x, y))).collect();
            let inside = |&(x, y): &(usize, usize)| (rect.0..rect.2).contains(&x) && (rect.1..rect.3).contains(&y);
            assert_eq!(found, a.cells().filter(inside).collect::<Vec<_>>(), "{rect:?}");
            assert_eq!(a.covers_any(rect), !found.is_empty());
            let at = (rng.below(30), rng.below(30));
            let shared = a.cells_at(at).any(|c| b.cells().any(|d| c == d));
            assert_eq!(a.overlaps_at(at, &b), shared);
        }
    }

    #[test]
    fn absorbs_its_own_color_best() {
        let s = Structure::breakable((10, 10, 20, 20), 24.0);
        assert_eq!(s.absorption(24.0), SKIN_ABSORPTION);
        assert!(s.absorption(16.0) < s.absorption(22.0));
        assert!(s.absorption(48.0) < 0.05 * SKIN_ABSORPTION);
        assert_eq!(Structure::scenery((10, 10, 20, 20)).absorption(24.0), 0.0);
    }

    #[test]
    fn absorption_counts_a_shot_the_same_whatever_its_wavelength() {
        // The same wave height moves a cell faster at a shorter wavelength
        // (velocity ∝ height / wavelength), and a shot of a longer
        // wavelength lasts longer (ticks ∝ wavelength): per shot, what is
        // absorbed stays the same.
        let per_shot = |wavelength: f32| absorbed(1.0 / wavelength, wavelength, 0.3) * wavelength;
        assert!((per_shot(8.0) - per_shot(48.0)).abs() < 1e-5 * per_shot(8.0));
        assert_eq!(absorbed(0.5, 16.0, 0.0), 0.0, "no damping, nothing absorbed");
        assert!(absorbed(0.5, 16.0, 0.6) > absorbed(0.5, 16.0, 0.3));
    }

    #[test]
    fn skin_is_rings_around_it_as_deep_as_its_color_asks() {
        let s = Structure::breakable((10, 10, 13, 12), 26.0);
        let d = s.skin_depth();
        let skin: Vec<_> = s.skin((0, 0, 100, 100)).collect();
        assert_eq!(skin.len(), (3 + 2 * d) * (2 + 2 * d) - 3 * 2);
        // Full share against the structure, fading outward.
        let at = |x, y| skin.iter().find(|c| (c.0, c.1) == (x, y)).unwrap().2;
        assert_eq!(at(9, 10), 1.0);
        assert!(at(10 - d, 10) < at(9, 10) && at(10 - d, 10) > 0.0);
        // Long waves get a thicker skin.
        assert!(
            Structure::breakable((10, 10, 13, 12), 44.0).skin_depth()
                > Structure::breakable((10, 10, 13, 12), 12.0).skin_depth()
        );
        // In a corner, the rings are cut by the map's edges.
        let corner = Structure::breakable((0, 0, 2, 2), 26.0);
        assert_eq!(corner.skin((0, 0, 100, 100)).count(), (2 + d) * (2 + d) - 4);
    }

    #[test]
    fn strength_grows_with_area() {
        let strength = |s: Structure| match s.kind() {
            Kind::Breakable { strength, .. } => strength,
            _ => 0.0,
        };
        // 432 cells: the reference strength; twice the area, twice as strong.
        assert_eq!(strength(Structure::breakable((0, 0, 12, 36), 24.0)), STRUCTURE_STRENGTH);
        assert_eq!(strength(Structure::breakable((0, 0, 24, 36), 24.0)), 2.0 * STRUCTURE_STRENGTH);
        // Red blocks are weaker (user's decision).
        let red = strength(Structure::breakable((0, 0, 12, 36), SHOT_LEVELS[2]));
        assert_eq!(red, LEVEL_STRENGTH[2] * STRUCTURE_STRENGTH);
        let l = Footprint::from_rows(&["#.", "##"]).unwrap();
        assert_eq!(strength(Structure::breakable_shaped((0, 0), l, 24.0)), 3.0 * STRUCTURE_STRENGTH / STRENGTH_AREA);
    }

    #[test]
    fn breaks_past_its_strength_and_only_once() {
        let mut s = Structure::breakable((0, 0, 4, 4), 16.0).with_strength(2.0);
        let per_unit = 1.0 / DAMAGE_PER_ENERGY; // absorbed amount that does 1 damage
        assert!(!s.absorb(energy(0.6 * 2.0 * per_unit)));
        assert!((s.damage() - 0.6).abs() < 1e-5);
        assert!(s.absorb(energy(0.5 * 2.0 * per_unit)), "breaks now");
        assert!(s.is_broken() && s.damage() == 1.0);
        assert!(!s.absorb(energy(1.0)), "already broken");
        assert_eq!(s.absorption(16.0), 0.0, "a broken structure absorbs nothing");
    }

    #[test]
    fn scenery_takes_no_damage() {
        let mut s = Structure::scenery((0, 0, 4, 4));
        assert!(!s.absorb(energy(100.0)));
        assert_eq!((s.damage(), s.stress()), (0.0, 0.0));
    }

    #[test]
    #[should_panic(expected = "nothing could break it")]
    fn colors_outside_the_weapon_range_are_refused() {
        Structure::breakable((0, 0, 4, 4), f32::NAN);
    }

    #[test]
    #[should_panic(expected = "must be a positive number")]
    fn strength_must_be_positive() {
        let _ = Structure::breakable((0, 0, 4, 4), 16.0).with_strength(0.0);
    }

    #[test]
    fn patrols_back_and_forth() {
        let mut s = Structure::breakable((10, 10, 14, 14), 16.0).patrolling((6, 0));
        let mut xs = vec![];
        for _ in 0..1000 {
            if s.advance_patrol().is_some() {
                s.move_on();
            }
            xs.push(s.bounds().0);
        }
        assert!(xs.windows(2).all(|w| w[0].abs_diff(w[1]) <= 1), "one cell at a time");
        let far = xs.iter().position(|&x| x == 16).expect("reaches the far end");
        assert!(xs[far..].contains(&10), "and comes back");
    }

    #[test]
    fn a_blocked_patrol_waits_then_turns_back() {
        // Blocked beyond x = 12: it waits there, then heads back home.
        let mut s = Structure::breakable((10, 10, 14, 14), 16.0).patrolling((6, 0));
        let mut xs = vec![];
        for _ in 0..3000 {
            if let Some((x, ..)) = s.advance_patrol() {
                if x > 12 { s.blocked() } else { s.move_on() }
            }
            xs.push(s.bounds().0);
        }
        assert!(xs.contains(&12) && !xs.contains(&13), "it stops at the obstacle");
        // Once there, it stays put while it waits: no shuttling.
        let arrived = xs.iter().position(|&x| x == 12).unwrap();
        let wait = (PATROL_PATIENCE as usize).min(300);
        assert!(xs[arrived..arrived + wait].iter().all(|&x| x == 12), "it shuttles while waiting");
        assert!(xs[arrived..].contains(&10), "it turns back after waiting");
    }

    #[test]
    #[should_panic(expected = "call `patrolling` first")]
    fn only_patrols_have_a_speed() {
        let _ = Structure::breakable((0, 0, 4, 4), 16.0).with_speed(0.1);
    }

    #[test]
    fn an_exchanger_forgets_faint_waves_and_waits_for_its_burst_to_end() {
        let mut e = Structure::exchanger((20, 20, 38, 60), 15.0, VIOLET, Side::Right);
        let whole = EXCHANGER_CHARGE / DAMAGE_PER_ENERGY;
        // Fed for ever, but a little less than it forgets.
        for _ in 0..5000 {
            e.absorb(energy(whole * (1.0 - EXCHANGER_MEMORY) * 0.9));
            assert!(e.discharge().is_none());
        }
        assert!(e.charge() > 0.8);
        // Left alone, it loses its charge.
        for _ in 0..2000 {
            e.absorb(Absorbed::default());
        }
        assert!(e.charge() < 0.01);
        // Fed all it wants, it sends bursts end to end, never two at once.
        let mut sent = Vec::new();
        for t in 0..3000u64 {
            e.absorb(energy(whole));
            sent.extend(e.discharge().map(|burst| (t, burst.duration())));
        }
        assert!(sent.len() > 3);
        for pair in sent.windows(2) {
            let ((from, steps), (to, _)) = (pair[0], pair[1]);
            assert!((to - from) * WAVE_STEPS_PER_TICK >= steps, "{pair:?}");
        }
    }
}
