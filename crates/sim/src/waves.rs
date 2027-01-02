// SPDX-License-Identifier: GPL-3.0-or-later
//! Waves of enemies (user's decision: the game is played wave after wave,
//! the goal being to reach the highest wave).
//!
//! A wave sends small enemy ships that head for the player's ship, some
//! of them shielded (they can only be broken while they move), and, from
//! the second wave on, generators: fixed blocks that send out more small
//! ships. Once every enemy of a wave is broken, the next comes after a
//! short pause. The enemies' kinds, places and colors come from a seed:
//! the same seed gives the same waves.

use crate::footprint::Footprint;
use crate::rng::Rng;
use crate::structure::{Marks, Shield, Spawner, Structure};
use crate::tuning::{
    BEAST_SPEED, BEAST_STRENGTH, CHILD_STRENGTH, EGG_SPEED, EGG_STRENGTH, ENEMY_SPEED, ENEMY_SPEED_PER_WAVE,
    ENEMY_STRENGTH_PER_WAVE, ERMINE_STRENGTH, GENERATOR_EVERY, GENERATOR_MAX_ALIVE, JERBOA_STRENGTH, MAX_ENEMY_SPEED,
    SHIELD_MOVING, SHIELD_RESTING, SHOT_LEVELS, SPAWN_DISTANCE, TOAD_STRENGTH, WAVE_PAUSE, WEASEL_STRENGTH,
};

/// The wave counter and when the next wave comes.
#[derive(Clone, Debug, PartialEq)]
pub struct Waves {
    rng: Rng,
    /// The wave under way (0 before the first).
    number: u32,
    /// The tick the next wave comes at, while waiting for it.
    next_at: Option<u64>,
}

/// What the enemies of a wave are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    /// A small ship heading for the player.
    Ship,
    /// A larger ship heading for the player, shielded while it stops.
    Shielded,
    /// A fixed block sending out small ships.
    Generator,
    /// Kama-itachi, that lives in a room: as fast as a small ship, and tougher.
    Weasel,
    /// Koschei's egg, that lives in a room too, by its layer: as one breaks, the next one
    /// comes out, smaller and faster (see `Arena::run_dens`).
    Egg(usize),
    /// An ahuizotl, that lives in a room, and the hand at the end of its tail (see
    /// `arena::hands`).
    Beast,
    Hand,
    /// A child of snow, that carries a part back to the Snowman (see `arena::bosses::porters`).
    Child,
    /// A toad with a bell on its back, that rings its color as it breaks (see `arena::hunt`).
    Toad,
    /// An ermine, that changes its coat (see `arena::hunt`).
    Ermine,
    /// A jerboa, that hops, and hides behind the sand it kicks up (see `arena::dens::jerboa`).
    Jerboa,
}

impl Waves {
    /// Waves from `seed`, the first coming `WAVE_PAUSE` ticks after `tick`.
    pub fn new(seed: u64, tick: u64) -> Self {
        Self { rng: Rng::new(seed), number: 0, next_at: Some(tick + WAVE_PAUSE) }
    }

    /// Waves from `seed`, the first coming at `tick` (tests).
    #[cfg(test)]
    pub(crate) fn due_at(seed: u64, tick: u64) -> Self {
        Self { rng: Rng::new(seed), number: 0, next_at: Some(tick) }
    }

    /// The wave under way, from 1 (0 before the first).
    pub fn number(&self) -> u32 {
        self.number
    }

    /// The tick the next wave comes at, while waiting for it.
    pub fn next_at(&self) -> Option<u64> {
        self.next_at
    }

    /// Whether the next wave is due at `tick`; if so, it is now under way.
    pub(crate) fn start_due(&mut self, tick: u64) -> bool {
        if self.next_at.is_some_and(|at| tick >= at) {
            self.next_at = None;
            self.number += 1;
            true
        } else {
            false
        }
    }

    /// The wave under way is over (its enemies are broken): the next comes
    /// after a pause.
    pub(crate) fn cleared(&mut self, tick: u64) {
        if self.next_at.is_none() {
            self.next_at = Some(tick + WAVE_PAUSE);
        }
    }

    /// The enemies of wave `n`, in the order they are placed.
    pub fn enemies(n: u32) -> Vec<EnemyKind> {
        let ships = 2 + n as usize;
        let shielded = n as usize / 2;
        let generators = if n >= 2 { (n as usize + 1) / 3 } else { 0 };
        let mut kinds = vec![EnemyKind::Generator; generators];
        kinds.extend(vec![EnemyKind::Shielded; shielded]);
        kinds.extend(vec![EnemyKind::Ship; ships]);
        kinds
    }

    /// The random numbers waves are drawn from.
    pub(crate) fn rng(&mut self) -> &mut Rng {
        &mut self.rng
    }
}

/// A small ship's shape: a diamond, 11 cells across.
fn ship_shape() -> Footprint {
    let r = 5i64;
    let cells = (-r..=r).flat_map(|y| (-r..=r).map(move |x| (x, y))).filter(|&(x, y)| x.abs() + y.abs() <= r);
    Footprint::from_cells(cells.map(|(x, y)| ((x + r) as usize, (y + r) as usize))).expect("a ship has cells").0
}

/// A shielded ship's shape: an octagon, 15 cells across.
fn shielded_shape() -> Footprint {
    let (n, cut) = (15i64, 4i64);
    let cells = (0..n).flat_map(|y| (0..n).map(move |x| (x, y))).filter(|&(x, y)| {
        // Each corner cut by a diagonal `cut` cells in.
        let (dx, dy) = (x.min(n - 1 - x), y.min(n - 1 - y));
        dx + dy >= cut
    });
    Footprint::from_cells(cells.map(|(x, y)| (x as usize, y as usize))).expect("a ship has cells").0
}

/// An enemy drawn in art/monsters: all of it, and what is drawn on it (`#` and `o`).
pub(crate) fn drawn<'a>(rows: impl Iterator<Item = &'a str> + Clone) -> (Footprint, Marks) {
    let cells = |of: fn(char) -> bool| {
        rows.clone()
            .enumerate()
            .flat_map(move |(y, row)| row.chars().enumerate().filter(move |&(_, c)| of(c)).map(move |(x, _)| (x, y)))
    };
    let (shape, corner) = Footprint::from_cells(cells(|c| c != '.')).expect("an enemy has cells");
    let (marks, (x, y)) = Footprint::from_cells(cells(|c| matches!(c, '#' | 'o'))).expect("it has marks");
    (shape, (marks, (x - corner.0, y - corner.1)))
}

/// The same, of a whole text: its notes left out.
fn drawn_in(text: &str) -> (Footprint, Marks) {
    drawn(text.lines().filter(|l| !l.starts_with(';') && !l.is_empty()))
}

/// The sickle weasel, looking left: its blade, its eye and its teeth.
fn weasel_shape() -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-kama-itachi/shape.txt");
    drawn_in(DRAWN)
}

/// The chest, the hare and the egg, one in the other, by the letter of their color.
fn egg_shape(layer: usize) -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-oeuf-de-kochtchei/layers.txt");
    let of_the_layer = move |l: &&str| !l.starts_with(';') && l.contains(['r', 'g', 'b'][layer]);
    drawn(DRAWN.lines().filter(of_the_layer))
}

/// The ahuizotl, its spikes and its eyes; or its hand.
fn beast_shape(hand: bool) -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-ahuizotl/parts.txt");
    let mut parts = DRAWN.split("\n\n");
    let part = if hand { parts.nth(1) } else { parts.next() };
    drawn(part.expect("a body, then a hand").lines().filter(|l| !l.starts_with(';') && !l.is_empty()))
}

/// The child of snow: all of it, but for the ball in its arms, is drawn on it.
fn child_shape() -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/boss-snowman/shape-child.txt");
    drawn_in(DRAWN)
}

/// The toad, its bell and its eyes.
fn toad_shape() -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-bell-toad/shape.txt");
    drawn_in(DRAWN)
}

/// The ermine, its eye and the tip of its tail.
fn ermine_shape() -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-ermine/shape.txt");
    drawn_in(DRAWN)
}

/// The jerboa, looking left: its eye and the tuft of its tail.
fn jerboa_shape() -> (Footprint, Marks) {
    const DRAWN: &str = include_str!("../../../art/monsters/enemy-jerboa/shape.txt");
    drawn_in(DRAWN)
}

/// A generator's shape: a square with notched corners, 24 cells across.
fn generator_shape() -> Footprint {
    let cells = (0..24).flat_map(|y| (0..24).map(move |x| (x, y))).filter(|&(x, y): &(usize, usize)| {
        let corner = |v: usize| !(5..19).contains(&v);
        !(corner(x) && corner(y))
    });
    Footprint::from_cells(cells).expect("a generator has cells").0
}

/// The shape of an enemy of this kind.
pub fn shape(kind: EnemyKind) -> Footprint {
    match kind {
        EnemyKind::Ship => ship_shape(),
        EnemyKind::Shielded => shielded_shape(),
        EnemyKind::Generator => generator_shape(),
        EnemyKind::Weasel => weasel_shape().0,
        EnemyKind::Egg(layer) => egg_shape(layer).0,
        EnemyKind::Beast => beast_shape(false).0,
        EnemyKind::Hand => beast_shape(true).0,
        EnemyKind::Child => child_shape().0,
        EnemyKind::Toad => toad_shape().0,
        EnemyKind::Ermine => ermine_shape().0,
        EnemyKind::Jerboa => jerboa_shape().0,
    }
}

/// An enemy of `kind` and `color`, for wave `n`, its box at `at`. Tougher
/// and faster as the waves go on. `phase` starts a shield's cycle.
pub fn enemy(kind: EnemyKind, at: (usize, usize), color: f32, n: u32, phase: u32) -> Structure {
    let s = Structure::breakable_shaped(at, shape(kind), color).as_enemy();
    let strength = s.strength().expect("an enemy is breakable");
    let s = s.with_strength(strength * (1.0 + ENEMY_STRENGTH_PER_WAVE * (n.max(1) - 1) as f32));
    let speed = (ENEMY_SPEED + ENEMY_SPEED_PER_WAVE * (n.max(1) - 1) as f32).min(MAX_ENEMY_SPEED);
    let s = match kind {
        EnemyKind::Ship => s.seeking(speed),
        EnemyKind::Weasel => {
            let (_, blade) = weasel_shape();
            s.with_strength(WEASEL_STRENGTH * strength).seeking(speed).with_marks(blade).with_two_sides()
        }
        EnemyKind::Egg(layer) => {
            let (_, marks) = egg_shape(layer);
            s.with_strength(EGG_STRENGTH[layer] * strength).seeking(EGG_SPEED[layer]).with_marks(marks)
        }
        EnemyKind::Beast => {
            let (_, marks) = beast_shape(false);
            s.with_strength(BEAST_STRENGTH * strength).seeking(BEAST_SPEED).with_marks(marks)
        }
        EnemyKind::Hand => s.with_marks(beast_shape(true).1),
        EnemyKind::Child => s.with_strength(CHILD_STRENGTH * strength).with_marks(child_shape().1),
        EnemyKind::Toad => s.with_strength(TOAD_STRENGTH * strength).seeking(speed).with_marks(toad_shape().1),
        EnemyKind::Ermine => s.with_strength(ERMINE_STRENGTH * strength).seeking(speed).with_marks(ermine_shape().1),
        EnemyKind::Jerboa => {
            s.with_strength(JERBOA_STRENGTH * strength).seeking(speed).with_marks(jerboa_shape().1).with_two_sides()
        }
        EnemyKind::Shielded => {
            s.seeking(speed).with_shield(Shield { moving: SHIELD_MOVING, resting: SHIELD_RESTING }, phase)
        }
        EnemyKind::Generator => s.spawning(Spawner { every: GENERATOR_EVERY, max_alive: GENERATOR_MAX_ALIVE }),
    };
    // Those drawn for it live in rooms; the ships do if they come out of a burrow.
    if s.marks().is_some() { s.of_a_room() } else { s }
}

/// A random place anywhere on a `map`-sized map for a box of `size`, at
/// least `min_distance` cells from `from`: for maps too small to draw at
/// `SPAWN_DISTANCE`. `None` if the place drawn is too close.
pub(crate) fn any_place(
    rng: &mut Rng,
    from: (f32, f32),
    size: (usize, usize),
    map: (usize, usize),
    min_distance: f32,
) -> Option<(usize, usize)> {
    if size.0 + 2 >= map.0 || size.1 + 2 >= map.1 {
        return None;
    }
    let (x, y) = (rng.range(1, map.0 - size.0 - 1), rng.range(1, map.1 - size.1 - 1));
    let center = (x as f32 + size.0 as f32 / 2.0, y as f32 + size.1 as f32 / 2.0);
    ((center.0 - from.0).hypot(center.1 - from.1) >= min_distance).then_some((x, y))
}

/// A random color among the three levels.
pub(crate) fn random_color(rng: &mut Rng) -> f32 {
    SHOT_LEVELS[rng.below(SHOT_LEVELS.len())]
}

/// A random place for an enemy's box of `size`, about `SPAWN_DISTANCE`
/// from `from` (the player), on a `map`-sized map: its top-left corner, or
/// `None` if the place drawn is off the map (draw again: an enemy never
/// appears closer than three quarters of that distance).
pub(crate) fn random_place(
    rng: &mut Rng,
    from: (f32, f32),
    size: (usize, usize),
    map: (usize, usize),
) -> Option<(usize, usize)> {
    let angle = rng.unit() * std::f32::consts::TAU;
    let distance = SPAWN_DISTANCE * (0.75 + 0.5 * rng.unit());
    let x = from.0 + distance * angle.cos() - size.0 as f32 / 2.0;
    let y = from.1 + distance * angle.sin() - size.1 as f32 / 2.0;
    let on_map = |v: f32, size: usize, side: usize| v >= 1.0 && v + size as f32 + 1.0 <= side as f32;
    (on_map(x, size.0, map.0) && on_map(y, size.1, map.1)).then_some((x as usize, y as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_grow() {
        let count = |n, kind| Waves::enemies(n).into_iter().filter(|&k| k == kind).count();
        assert_eq!(Waves::enemies(1), vec![EnemyKind::Ship; 3]);
        assert!(count(5, EnemyKind::Ship) > count(1, EnemyKind::Ship));
        assert!(count(4, EnemyKind::Shielded) >= 1 && count(4, EnemyKind::Generator) >= 1);
    }

    #[test]
    fn a_wave_comes_after_a_pause_and_the_next_once_it_is_cleared() {
        let mut w = Waves::new(1, 100);
        assert!(!w.start_due(100 + WAVE_PAUSE - 1));
        assert!(w.start_due(100 + WAVE_PAUSE));
        assert_eq!((w.number(), w.next_at()), (1, None));
        w.cleared(2000);
        assert_eq!(w.next_at(), Some(2000 + WAVE_PAUSE));
        assert!(w.start_due(2000 + WAVE_PAUSE));
        assert_eq!(w.number(), 2);
    }

    #[test]
    fn enemies_get_tougher() {
        let strength = |n| enemy(EnemyKind::Ship, (0, 0), SHOT_LEVELS[0], n, 0).strength();
        assert!(strength(5) > strength(1));
    }
}
