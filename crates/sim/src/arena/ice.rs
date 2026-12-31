// SPDX-License-Identifier: GPL-3.0-or-later
//! Water that freezes, block by block: blue passing over it turns it to ice, red turns ice
//! back to water, for as long as nobody changes it. Water stops ships as a ditch does; ice
//! lets them over, and waves go slower in it: it bends them, carries them round a corner and
//! gathers them behind a round pond. It holds the ship as long as she is there; not enemies, that
//! go down with it.

use super::blocks::{Plot, cells_of};
use super::{Arena, Events, Medium, UNIT_RADIUS};
use crate::path_gen::BLOCK;
use crate::structure::{Motion, Rect, Structure, middle, rects_overlap};
use crate::tuning::{
    FIELD_CRACKS, FIELD_FREEZES_AGAIN, ICE_CRACKS, ICE_FADES, ICE_FREEZES, ICE_HOLDS, ICE_MELTS, ICE_SPEED,
};

/// The water of a room.
#[derive(Clone, Debug, PartialEq)]
pub struct Water {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its blocks, counted in blocks on the map, and whether each is ice at first.
    pub blocks: Vec<((usize, usize), bool)>,
}

/// A block of water, or of ice, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IceLook {
    /// Its cells.
    pub bounds: Rect,
    pub frozen: bool,
    /// How near it is to change, from 0 to 1.
    pub turns: f32,
}

/// The water of a room, in the arena.
#[derive(Clone, Debug)]
pub(super) struct Sheet {
    room: Rect,
    blocks: Vec<Block>,
    plot: Plot,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    at: (usize, usize),
    frozen: bool,
    at_first: bool,
    /// The blue and the red it took in lately, as shares of what freezes it and melts it: one
    /// takes off the other.
    took: [f32; 2],
    /// The tick it changed last at.
    since: u64,
}

impl Block {
    /// How near it is to change, from 0 to 1.
    fn turns(&self) -> f32 {
        let [cold, hot] = self.took;
        (if self.frozen { hot - cold } else { cold - hot }).clamp(0.0, 1.0)
    }

    fn bounds(&self) -> Rect {
        cells_of(self.at)
    }

    fn look(&self) -> IceLook {
        IceLook { bounds: self.bounds(), frozen: self.frozen, turns: self.turns() }
    }

    /// Makes its cells ice, or not, for the waves.
    fn tell(&self, medium: &mut Medium) {
        medium.slow(self.bounds(), if self.frozen { ICE_SPEED } else { 1.0 });
    }
}

impl Sheet {
    pub(super) fn new(water: &Water) -> Self {
        let blocks = water
            .blocks
            .iter()
            .map(|&(at, frozen)| Block { at, frozen, at_first: frozen, took: [0.0; 2], since: 0 })
            .collect();
        Self { room: water.room, blocks, plot: Plot::new(water.blocks.iter().map(|b| b.0)) }
    }

    /// The blocks that some of these map cells are in.
    fn under(&self, cells: Rect) -> impl Iterator<Item = &Block> {
        self.plot.under(cells).map(|k| &self.blocks[k])
    }
}

/// How far round the feet of a machine, or of a mast, its ice counts, in cells.
pub(super) const ROUND_A_MACHINE: usize = 4;
pub(super) const ROUND_A_MAST: usize = 14;

/// The cell a mast stands on.
pub(super) fn foot_of((x, y): (f32, f32)) -> Rect {
    (x as usize, y as usize, x as usize + 1, y as usize + 1)
}

/// All at the feet of who has these bounds.
fn wider((x0, y0, x1, y1): Rect) -> Rect {
    let by = BLOCK / 2;
    (x0.saturating_sub(by), y0.saturating_sub(by), x1 + by, y1 + by)
}

/// These cells, and so many round them.
fn grown((x0, y0, x1, y1): Rect, round: usize) -> Rect {
    (x0.saturating_sub(round), y0.saturating_sub(round), x1 + round, y1 + round)
}

impl Arena {
    /// The water that can freeze and the ice, block by block.
    pub fn ice(&self) -> impl Iterator<Item = IceLook> + '_ {
        let all = self.sheets.iter().flat_map(|s| &s.blocks);
        all.map(|b| {
            let look = b.look();
            // In the last second before it is as it was again.
            let soon = if self.goes_back(b) {
                1.0 - self.goes_back_in(b) as f32 / crate::TICKS_PER_SECOND as f32
            } else {
                0.0
            };
            IceLook { turns: look.turns.max(soon), ..look }
        })
    }

    /// Whether there is open water under some of these map cells.
    pub(super) fn is_over_water(&self, cells: Rect) -> bool {
        self.sheets.iter().any(|s| s.under(cells).any(|b| !b.frozen))
    }

    /// The open water of the room one is in: enemies go round it.
    pub(super) fn open_water(&self) -> Vec<Rect> {
        let here = self.sheets.iter().filter(|s| self.is_in(s.room));
        here.flat_map(|s| &s.blocks).filter(|b| !b.frozen).map(Block::bounds).collect()
    }

    /// For each block of the waters of this room, whether it is frozen.
    pub(super) fn are_frozen_in(&self, room: Rect) -> impl Iterator<Item = bool> + '_ {
        self.sheets.iter().filter(move |s| s.room == room).flat_map(|s| &s.blocks).map(|b| b.frozen)
    }

    /// The open water of this room that is the nearest to the ship: only if there was some at
    /// first, unless `whatever`.
    pub(crate) fn water_to_freeze(&self, room: Rect, whatever: bool) -> Option<(f32, f32)> {
        let here = || self.sheets.iter().filter(|s| s.room == room).flat_map(|s| &s.blocks);
        let middles = here().filter(|b| !b.frozen).map(|b| middle(b.bounds()));
        let far = |p: &(f32, f32)| (p.0 - self.player.x).hypot(p.1 - self.player.y);
        middles.min_by(|a, b| far(a).total_cmp(&far(b))).filter(|_| whatever || here().any(|b| !b.at_first))
    }

    /// Whether an enemy that goes from these cells to those sets foot in water it is not in yet.
    pub(super) fn wades_in(&self, from: Rect, to: Rect) -> bool {
        let new = |b: &Block| !b.frozen && !rects_overlap(b.bounds(), from);
        self.sheets.iter().any(|s| s.under(to).any(new))
    }

    /// Those that walk: they weigh on the ice.
    fn on_foot(&self) -> impl Iterator<Item = usize> + '_ {
        let walks = |s: &Structure| !s.is_broken() && matches!(s.motion(), Motion::Seek { .. });
        (0..self.structures.len()).filter(move |&i| walks(&self.structures[i]))
    }

    /// Those that have ice melt at their feet go down with it. Waves do not get right under them:
    /// it is what is beside them that gives way.
    pub(super) fn drown(&mut self, melted: &[Rect], events: &mut Events) {
        let at_the_feet = |s: &Structure| melted.iter().any(|&m| rects_overlap(wider(s.bounds()), m));
        let gone: Vec<usize> = self.on_foot().filter(|&i| at_the_feet(&self.structures[i])).collect();
        for i in gone {
            events.drowned.push(self.structures[i].center());
            events.broken.push(i);
            self.sinks(i);
            self.structures[i].wreck();
            self.give_cells_back(i);
            self.lets_its_weasels_run(i);
        }
    }

    /// Whether there is enough ice, or glass, under these cells, or so many cells round them, to hold
    /// still a machine that stands there: what is caught in glass does not move either.
    pub(super) fn is_held_by_ice(&self, feet: Rect, round: usize) -> bool {
        let all = grown(feet, round);
        let frozen = self.sheets.iter().flat_map(|s| s.under(all)).filter(|b| b.frozen);
        frozen.count() + self.glass_under(all) >= ICE_HOLDS
    }

    /// The feet of the machines that ice holds still, or glass: whether it is glass.
    pub fn held_still(&self) -> Vec<(Rect, bool)> {
        let gauges = self.structures.iter().filter(|s| s.is_gauge()).map(|s| (s.bounds(), ROUND_A_MACHINE));
        let masts = self.vanes.iter().map(|v| (foot_of(v.vane.at), ROUND_A_MAST));
        let hulls = self.trains.iter().flat_map(|t| t.train.hulls());
        let hulls =
            hulls.filter(|&h| !self.structures[h].is_broken()).map(|h| (self.structures[h].bounds(), ROUND_A_MACHINE));
        let held = gauges.chain(masts).chain(hulls).filter(|&(feet, round)| self.is_held_by_ice(feet, round));
        held.map(|(feet, round)| (feet, self.glass_under(grown(feet, round)) > 0)).collect()
    }

    /// One more sheet of water in a room.
    pub(super) fn pour(&mut self, water: &Water) {
        self.sheets.push(Sheet::new(water));
        self.restore_ice();
    }

    /// The block of water or ice at this cell of the map.
    pub(super) fn water_block(&self, (x, y): (usize, usize)) -> Option<IceLook> {
        let block = self.sheets.iter().find_map(|s| s.under((x, y, x + 1, y + 1)).next())?;
        Some(block.look())
    }

    /// Whether the ship is over one with these bounds.
    fn bears_the_ship(&self, (x0, y0, x1, y1): Rect) -> bool {
        let (x, y, r) = (self.player.x, self.player.y, UNIT_RADIUS);
        x + r > x0 as f32 && x - r < x1 as f32 && y + r > y0 as f32 && y - r < y1 as f32
    }

    /// Freezes, or melts, the blocks of a room whose middle is there, but for what bears the
    /// ship: how many changed.
    pub(super) fn turn_blocks(&mut self, room: Rect, frozen: bool, there: impl Fn((f32, f32)) -> bool) -> usize {
        let turned = self.blocks_of(room).into_iter().filter(|&(s, k)| {
            let block = self.sheets[s].blocks[k];
            let turns = block.frozen != frozen && there(middle(block.bounds()));
            turns && (frozen || !self.bears_the_ship(block.bounds()))
        });
        let turned: Vec<_> = turned.collect();
        turned.iter().for_each(|&(s, k)| self.turn_block(s, k));
        turned.len()
    }

    /// The water of a room as it was at first: nobody is on it.
    pub(super) fn thaw_to_the_first(&mut self, room: Rect) {
        for (s, k) in self.blocks_of(room) {
            let block = &mut self.sheets[s].blocks[k];
            block.took = [0.0; 2];
            if block.frozen != block.at_first {
                self.turn_block(s, k);
            }
        }
    }

    /// The blocks of the water of a room: which sheet, and which of it.
    fn blocks_of(&self, room: Rect) -> Vec<(usize, usize)> {
        let sheets = self.sheets.iter().enumerate().filter(|(_, s)| s.room == room);
        sheets.flat_map(|(s, sheet)| (0..sheet.blocks.len()).map(move |k| (s, k))).collect()
    }

    /// From water to ice, or back. The way of the enemies follows a little later, as it is grown
    /// again: until then, `wades_in` keeps them out of the water.
    fn turn_block(&mut self, sheet: usize, k: usize) {
        let b = &mut self.sheets[sheet].blocks[k];
        (b.frozen, b.took, b.since) = (!b.frozen, [0.0; 2], self.tick);
        b.tell(&mut self.medium);
    }

    /// Puts the ice back for the waves, once the part of the map kept moved.
    pub(super) fn restore_ice(&mut self) {
        for block in self.sheets.iter().flat_map(|s| &s.blocks).filter(|b| b.frozen) {
            block.tell(&mut self.medium);
        }
    }

    /// What the waves of this tick do to the water of the room one is in.
    pub(super) fn run_ice(&mut self, events: &mut Events) {
        let heavy: Vec<Rect> = self.on_foot().map(|i| wider(self.structures[i].bounds())).collect();
        let mut melted = Vec::new();
        for s in 0..self.sheets.len() {
            if !self.is_in(self.sheets[s].room) {
                continue;
            }
            for k in 0..self.sheets[s].blocks.len() {
                let block = self.sheets[s].blocks[k];
                let (cold, mut hot) = self.cold_and_heat_over(block.bounds());
                if heavy.iter().any(|&h| rects_overlap(h, block.bounds())) {
                    hot *= if self.is_a_field() { FIELD_CRACKS } else { ICE_CRACKS };
                }
                let [was_cold, was_hot] = block.took.map(|v| v * ICE_FADES);
                let took = [was_cold + cold / ICE_FREEZES, was_hot + hot / ICE_MELTS];
                self.sheets[s].blocks[k].took = took;
                let block = self.sheets[s].blocks[k];
                if block.turns() < 1.0 || (block.frozen && self.bears_the_ship(block.bounds())) {
                    continue;
                }
                self.turn_block(s, k);
                if block.frozen {
                    melted.push(block.bounds());
                } else {
                    events.froze += 1;
                }
            }
        }
        events.melted = melted.len();
        self.drown(&melted, events);
        self.freeze_again(false);
    }

    /// Whether this block goes back by itself to what it was at first: only in a field.
    fn goes_back(&self, b: &Block) -> bool {
        self.is_a_field() && b.frozen != b.at_first
    }

    /// In how many ticks at the soonest.
    fn goes_back_in(&self, b: &Block) -> u64 {
        (b.since + FIELD_FREEZES_AGAIN).saturating_sub(self.tick)
    }

    /// The blocks of a field that changed long ago are as they were again, or `all` of them, unless
    /// somebody stands on ice that would melt.
    pub(super) fn freeze_again(&mut self, all: bool) {
        if !self.is_a_field() {
            return;
        }
        for s in 0..self.sheets.len() {
            for k in 0..self.sheets[s].blocks.len() {
                let b = self.sheets[s].blocks[k];
                let goes = self.goes_back(&b) && (all || self.goes_back_in(&b) == 0);
                if goes && (!b.frozen || !self.bears_someone(b.bounds())) {
                    self.turn_block(s, k);
                }
            }
        }
    }

    /// Whether the ship, or an enemy, is over these cells.
    fn bears_someone(&self, cells: Rect) -> bool {
        self.bears_the_ship(cells) || self.on_foot().any(|i| rects_overlap(self.structures[i].bounds(), cells))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;

    const NOTHING: Input =
        Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (1.0, 0.0), bomb: false, action: false };
    const BLUE: Input = Input { fire: [true, false], ..NOTHING };
    const RED: Input = Input { fire: [false, true], ..NOTHING };
    const BOTH: Input = Input { fire: [true, true], ..NOTHING };

    /// The ship on the bank of a lake, 24 blocks wide and as many high.
    fn lake(frozen: bool) -> Arena {
        let mut map = Map::one_screen((186.0, 150.0), vec![]);
        let blocks = (13..37).flat_map(|y| (33..57).map(move |x| ((x, y), frozen))).collect();
        map.waters = vec![Water { room: (0, 0, 480, 300), blocks }];
        Arena::from_map(&map)
    }

    /// How many blocks of ice, or of water, there are in each column of the lake.
    fn wide(a: &Arena, frozen: bool) -> [usize; 24] {
        let mut all = [0; 24];
        a.ice().filter(|b| b.frozen == frozen).for_each(|b| all[b.bounds.0 / BLOCK - 33] += 1);
        all
    }

    fn hold(a: &mut Arena, input: Input, ticks: u32) {
        (0..ticks).for_each(|_| drop(a.step(input)));
    }

    #[test]
    fn a_second_of_blue_lays_a_bridge() {
        let mut a = lake(false);
        assert!(!a.fits(210.0, 150.0), "water stops ships");
        hold(&mut a, BLUE, 180);
        hold(&mut a, NOTHING, 90);
        let ice = wide(&a, true);
        assert!(ice[..14].iter().all(|&n| (2..=7).contains(&n)), "as wide as a ship or two: {ice:?}");
        hold(&mut a, Input { move_dir: (1.0, 0.0), ..NOTHING }, 100);
        assert!(a.player().x > 230.0, "on it, at {}", a.player().x);
    }

    #[test]
    fn red_melts_ice_and_both_do_next_to_nothing() {
        let mut a = lake(true);
        hold(&mut a, RED, 180);
        let water: usize = wide(&a, false).iter().sum();
        assert!(water > 20, "{water} blocks melted");
        for frozen in [false, true] {
            let mut a = lake(frozen);
            hold(&mut a, BOTH, 180);
            let changed: usize = wide(&a, !frozen).iter().sum();
            assert!(changed < 8, "{changed} blocks changed, frozen {frozen}");
        }
    }

    #[test]
    fn ice_that_was_there_at_first_slows_waves_too() {
        // The same shot, over water that nobody freezes and over ice: later behind the second.
        let arrives = |frozen| {
            let mut a = lake(frozen);
            // Out of the room of the lake, where nothing changes it.
            a.sheets[0].room = (470, 290, 480, 300);
            let mut best = (0, 0.0);
            for t in 0..400 {
                a.step(if t < 4 { BLUE } else { NOTHING });
                let v = a.value(360, 147).abs();
                best = if v > best.1 { (t, v) } else { best };
            }
            best.0
        };
        let (water, ice) = (arrives(false), arrives(true));
        assert!(ice > water + 40, "at {ice} over ice, {water} over water");
    }

    #[test]
    fn ice_holds_who_is_on_it() {
        let mut a = lake(true);
        a.move_player_to((260.0, 150.0));
        hold(&mut a, RED, 540);
        assert!(wide(&a, false).iter().sum::<usize>() > 20, "it melts all around");
        assert!(a.fits(a.player().x, a.player().y), "but not under the ship");
    }

    #[test]
    fn waves_die_out_whatever_froze_under_them() {
        let mut a = lake(false);
        hold(&mut a, BLUE, 360);
        hold(&mut a, RED, 360);
        hold(&mut a, NOTHING, 900);
        let most = (0..300 * 480).map(|i| a.value(i % 480, i / 480).abs()).fold(0.0, f32::max);
        assert!(most < 0.02, "{most} left");
    }

    /// A lake across the room between the ship and a weasel, that heads for her.
    fn weasel_beyond(frozen: bool) -> (Arena, usize) {
        let mut a = lake(frozen);
        a.move_player_to((150.0, 150.0));
        let at = |x: usize| crate::waves::enemy(crate::waves::EnemyKind::Weasel, (x, 146), 66.0, 1, 0);
        a.add_structure(at(360));
        let i = a.structures().len() - 1;
        (a, i)
    }

    #[test]
    fn enemies_go_round_water_and_over_ice() {
        for frozen in [false, true] {
            let (mut a, i) = weasel_beyond(frozen);
            a.still_the_waves();
            let (mut wet, mut ticks) = (0, 0);
            while !a.structures()[i].is_broken() && ticks < 180 * 30 {
                a.step(NOTHING);
                ticks += 1;
                let (x0, y0, x1, y1) = a.structures()[i].bounds();
                wet += (x0 < 342 && x1 > 198 && y0 < 222 && y1 > 78) as u32;
            }
            assert!(a.player().hull() < crate::tuning::PLAYER_HULL, "it comes, frozen {frozen}");
            assert_eq!(wet > 0, frozen, "{wet} ticks over the lake");
        }
    }

    #[test]
    fn who_is_on_ice_that_melts_goes_down_with_it() {
        let (mut a, i) = weasel_beyond(true);
        // One that nothing red can wear out before.
        a.structures[i] = a.structures[i].clone().with_strength(1000.0);
        let mut drowned = None;
        for t in 0..180 * 12 {
            let c = a.structures()[i].center();
            let aim = (c.0 - a.player().x, c.1 - a.player().y);
            let events = a.step(Input { aim, ..RED });
            if !events.drowned.is_empty() {
                drowned = Some(t);
                break;
            }
        }
        assert!(
            drowned.is_some_and(|t| t < 400) && a.structures()[i].is_broken(),
            "at {:?}",
            a.structures()[i].center()
        );
        assert_eq!(a.player().hull(), crate::tuning::PLAYER_HULL);
    }
}
