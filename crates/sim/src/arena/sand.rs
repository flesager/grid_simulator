// SPDX-License-Identifier: GPL-3.0-or-later
//! Sand that red melts to glass, block by block, and glass that blue breaks while it is still hot.
//! A heap stops the ship and smothers waves; glass stops the ship and lets them by; what is left of
//! broken glass, litter, lets the ship by and smothers them: a way for one, or for the others, never
//! for both. A crack runs through all the glass that is hot. Litter heaps up again once nobody has
//! been near for a while, and soon if more sand, or glass, is behind it. Dyed sand makes a pane, and
//! so do the old windows of the city: one keeps the blue back, the other the red.

use super::blocks::{Plot, cells_of};
use super::{Arena, Events, Medium, UNIT_RADIUS};
use crate::path_gen::BLOCK;
use crate::structure::{Rect, Structure, middle, rects_overlap};
use crate::tuning::{
    CRACK_RUNS, GLASS_BREAKS, GLASS_GLOWS, HALF_A_BREACH, KICKED_HEAPS, KICKED_ROOM, LITTER_LASTS, PANE_TAKES,
    PANE_WARMS, SAND_FADES, SAND_MELTS, SAND_SMOTHERS,
};

/// What sand is dyed with: what the glass it makes keeps back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dust {
    /// Nothing: clear glass.
    Plain,
    /// Red glass lets the red by, and keeps the blue back.
    Red,
    /// Blue glass lets the blue by, and keeps all that is longer back, until red held on it warms it again.
    Blue,
}

/// What a block is now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SandState {
    /// Nothing yet: only where some may fall.
    Bare,
    Heap,
    Glass,
    Litter,
    /// A window of the city, set in lead: nothing changes it.
    Window,
    /// A heap that is not there: waves and ships go through, and nothing changes it.
    Mirage,
}

/// The sand of a room.
#[derive(Clone, Debug, PartialEq)]
pub struct Sand {
    /// Its room, without the walls.
    pub room: Rect,
    /// Its blocks, counted in blocks on the map, their dust and what each is at first.
    pub blocks: Vec<((usize, usize), Dust, SandState)>,
}

/// A block of sand, or of glass, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SandLook {
    /// Its cells.
    pub bounds: Rect,
    pub dust: Dust,
    pub state: SandState,
    /// How near it is to change, from 0 to 1: to melt, to break, or to heap up again.
    pub turns: f32,
    /// How hot glass still is, from 0 to 1: blue only breaks it then.
    pub glows: f32,
}

/// The sand of a room, in the arena.
#[derive(Clone, Debug)]
pub(super) struct Dune {
    room: Rect,
    blocks: Vec<Block>,
    plot: Plot,
    /// Whether a jerboa kicked it up: it is gone with its pack.
    kicked: bool,
}

#[derive(Clone, Copy, Debug)]
struct Block {
    at: (usize, usize),
    dust: Dust,
    state: SandState,
    at_first: SandState,
    /// The blue and the red it took in lately, as shares of what breaks it and melts it.
    took: [f32; 2],
    /// The ticks left until glass is cold, or until litter heaps up again.
    left: u32,
}

impl Block {
    fn bounds(&self) -> Rect {
        cells_of(self.at)
    }

    fn is_glass(&self) -> bool {
        matches!(self.state, SandState::Glass | SandState::Window)
    }

    fn stops_the_ship(&self) -> bool {
        !matches!(self.state, SandState::Litter | SandState::Bare | SandState::Mirage)
    }

    /// How much it damps waves.
    fn damping(&self) -> f32 {
        if matches!(self.state, SandState::Heap | SandState::Litter) { SAND_SMOTHERS } else { 0.0 }
    }

    fn look(&self) -> SandLook {
        let turns = match self.state {
            SandState::Heap => self.took[1],
            SandState::Glass if self.left > 0 => self.took[0],
            // Only the end of it shows.
            SandState::Litter => 1.0 - self.left as f32 / (LITTER_LASTS / 4) as f32,
            _ => 0.0,
        };
        let glows = if self.state == SandState::Glass { self.left as f32 / GLASS_GLOWS as f32 } else { 0.0 };
        SandLook { bounds: self.bounds(), dust: self.dust, state: self.state, turns: turns.clamp(0.0, 1.0), glows }
    }

    /// Has its cells smother waves, or not.
    fn tell(&self, medium: &mut Medium) {
        let (x0, y0, x1, y1) = self.bounds();
        let damping = self.damping();
        (y0..y1).for_each(|y| (x0..x1).for_each(|x| medium.set_damping(x, y, damping)));
    }

    /// It is that from now on.
    fn turn(&mut self, state: SandState) {
        (self.state, self.took) = (state, [0.0; 2]);
        self.left = match state {
            SandState::Glass => GLASS_GLOWS,
            SandState::Litter => LITTER_LASTS,
            _ => 0,
        };
    }
}

/// What glass took in, in shares of what breaks it, once a crack got to it: it goes at the next step.
const CRACKED: f32 = 2.0;

impl Dune {
    pub(super) fn new(sand: &Sand) -> Self {
        let block = |&(at, dust, state)| Block { at, dust, state, at_first: state, took: [0.0; 2], left: 0 };
        let plot = Plot::new(sand.blocks.iter().map(|b| b.0));
        let mut blocks: Vec<Block> = sand.blocks.iter().map(block).collect();
        blocks.iter_mut().filter(|b| b.state == SandState::Litter).for_each(|b| b.left = LITTER_LASTS);
        Self { room: sand.room, blocks, plot, kicked: false }
    }

    /// The hot glass that touches a block with these bounds breaks next: the litter keeps the blue
    /// that broke it from going further.
    fn crack_round(&mut self, (x0, y0, x1, y1): Rect) {
        for beside in [(x0.saturating_sub(1), y0, x1 + 1, y1), (x0, y0.saturating_sub(1), x1, y1 + 1)] {
            for k in self.plot.under(beside).collect::<Vec<_>>() {
                let block = &mut self.blocks[k];
                if block.state == SandState::Glass && block.left > 0 {
                    block.took[0] = CRACKED;
                }
            }
        }
    }

    /// Whether one can go through a block of litter, straight on, from open ground to open ground.
    fn opens_a_way(&self, at: (usize, usize), is_rock: impl Fn(usize, usize) -> bool) -> bool {
        let is_open = |(dx, dy): (i64, i64)| {
            let (mut x, mut y) = at;
            loop {
                let (Some(on), Some(down)) = (x.checked_add_signed(dx as isize), y.checked_add_signed(dy as isize))
                else {
                    return false;
                };
                (x, y) = (on, down);
                let (left, top, ..) = cells_of((x, y));
                match self.under((left, top, left + 1, top + 1)).next().map(|b| b.state) {
                    Some(SandState::Litter) => {}
                    Some(SandState::Bare | SandState::Mirage) => return true,
                    Some(_) => return false,
                    None => return !is_rock(left + BLOCK / 2, top + BLOCK / 2),
                }
            }
        };
        [[(1, 0), (-1, 0)], [(0, 1), (0, -1)]].iter().any(|both| both.iter().all(|&way| is_open(way)))
    }

    fn under(&self, cells: Rect) -> impl Iterator<Item = &Block> {
        self.plot.under(cells).map(|k| &self.blocks[k])
    }
}

impl Arena {
    /// The sand and the glass, block by block.
    pub fn sand(&self) -> impl Iterator<Item = SandLook> + '_ {
        self.dunes.iter().flat_map(|d| &d.blocks).map(Block::look)
    }

    /// The sand of a room.
    pub(super) fn sand_in(&self, room: Rect) -> impl Iterator<Item = SandLook> + '_ {
        self.dunes.iter().filter(move |d| d.room == room).flat_map(|d| &d.blocks).map(Block::look)
    }

    /// The heap of this room that is the nearest to a point.
    pub(crate) fn sand_to_melt(&self, room: Rect, (x, y): (f32, f32)) -> Option<(f32, f32)> {
        let heaps = self.sand_in(room).filter(|s| s.state == SandState::Heap).map(|s| middle(s.bounds));
        let far = |p: &(f32, f32)| (p.0 - x).hypot(p.1 - y);
        heaps.min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Whether some of these map cells are in a heap, or in glass: nobody goes through.
    pub(super) fn is_in_sand(&self, cells: Rect) -> bool {
        self.dunes.iter().any(|d| d.under(cells).any(Block::stops_the_ship))
    }

    /// The heaps and the glass of the room one is in: enemies go round them.
    pub(super) fn heaps_of_sand(&self) -> impl Iterator<Item = Rect> + '_ {
        let here = self.dunes.iter().filter(|d| self.is_in(d.room));
        here.flat_map(|d| &d.blocks).filter(|b| b.stops_the_ship()).map(Block::bounds)
    }

    /// How many blocks of glass there are under these cells, windows of the city left out.
    pub(super) fn glass_under(&self, cells: Rect) -> usize {
        let all = self.dunes.iter().flat_map(|d| d.under(cells));
        all.filter(|b| b.state == SandState::Glass).count()
    }

    /// Whether there is glass there, a window of the city too.
    pub(super) fn is_glass_at(&self, (x, y): (f32, f32)) -> bool {
        let (x, y) = (x.max(0.0) as usize, y.max(0.0) as usize);
        self.dunes.iter().flat_map(|d| d.under((x, y, x + 1, y + 1))).any(Block::is_glass)
    }

    /// How much this map cell damps waves, with nothing on it.
    pub(super) fn ground_damping(&self, (x, y): (usize, usize)) -> f32 {
        let here = |d: &&Dune| (d.room.0..d.room.2).contains(&x) && (d.room.1..d.room.3).contains(&y);
        let block = self.dunes.iter().filter(here).find_map(|d| d.under((x, y, x + 1, y + 1)).next());
        block.map_or(0.0, Block::damping).max(self.hush_damping((x, y)))
    }

    /// Puts the sand back for the waves, once the part of the map kept moved.
    pub(super) fn restore_sand(&mut self) {
        self.dunes.iter().flat_map(|d| &d.blocks).for_each(|b| b.tell(&mut self.medium));
        self.restore_the_hushes();
    }

    /// Panes take their color out of the waves that go through them, once they are cold: hot, glass is
    /// clear, or blue dust would keep the red from what is left of its own heap.
    pub(super) fn tint_the_waves(&mut self) {
        let live = self.medium.live();
        let panes =
            self.dunes.iter().flat_map(|d| &d.blocks).filter(|b| b.is_glass() && b.left == 0 && b.dust != Dust::Plain);
        for pane in panes.filter(|b| rects_overlap(b.bounds(), live)) {
            self.medium.tint(pane.bounds(), pane.dust == Dust::Red, PANE_TAKES);
        }
    }

    /// More sand in a room.
    pub(super) fn pour_sand(&mut self, sand: &Sand) {
        self.dunes.push(Dune::new(sand));
        self.restore_sand();
    }

    /// Turns the sand of a room whose middle is there into that, but for the windows, and for what
    /// would shut someone in: how many blocks changed.
    pub(super) fn turn_sand(&mut self, room: Rect, into: SandState, there: impl Fn((f32, f32)) -> bool) -> usize {
        let mut turned = 0;
        for d in 0..self.dunes.len() {
            for k in 0..self.dunes[d].blocks.len() {
                let block = self.dunes[d].blocks[k];
                let turns = self.dunes[d].room == room
                    && block.state != into
                    && block.state != SandState::Window
                    && there(middle(block.bounds()))
                    && (matches!(into, SandState::Litter | SandState::Bare)
                        || block.stops_the_ship()
                        || !self.is_walked_on(block.bounds(), BLOCK / 2));
                if turns {
                    self.dunes[d].blocks[k].turn(into);
                    self.dunes[d].blocks[k].tell(&mut self.medium);
                    turned += 1;
                }
            }
        }
        turned
    }

    /// A heap comes up between who kicks it, there, and the ship, two blocks by four across that way: not
    /// where it would shut a way, nor on anybody.
    pub(super) fn kick_up_a_heap(&mut self, (x, y): (f32, f32)) {
        const AWAY: f32 = 15.0;
        let Some(room) = self.dens.iter().map(|d| d.den.room).find(|&r| self.is_in(r)) else { return };
        let (dx, dy) = (self.player.x - x, self.player.y - y);
        let (at, (wide, high)) = if dx.abs() > dy.abs() {
            ((x + AWAY.copysign(dx), y), (2, 4))
        } else {
            ((x, y + AWAY.copysign(dy)), (4, 2))
        };
        let first = |v: f32, blocks: usize| ((v / BLOCK as f32).round() as usize).saturating_sub(blocks / 2);
        let (left, top) = (first(at.0, wide), first(at.1, high));
        let all = (BLOCK * left, BLOCK * top, BLOCK * (left + wide), BLOCK * (top + high));
        let free = KICKED_ROOM * BLOCK;
        let round = (all.0.saturating_sub(free), all.1.saturating_sub(free), all.2 + free, all.3 + free);
        let is_inside = round.0 >= room.0 && round.1 >= room.1 && round.2 <= room.2 && round.3 <= room.3;
        let is_taken =
            |s: &Structure| !s.is_enemy() && !s.is_broken() && rects_overlap(s.bounds(), round) && s.covers_any(round);
        if !is_inside
            || self.is_in_sand(round)
            || self.is_over_water(round)
            || self.is_walked_on(all, 1)
            || (self.player.x - at.0).hypot(self.player.y - at.1) < 2.5 * AWAY
            || self.structures.iter().any(is_taken)
        {
            return;
        }
        let blocks = (top..top + high).flat_map(|y| (left..left + wide).map(move |x| (x, y)));
        // A heap nothing is left of makes room for another.
        self.dunes.retain(|d| !d.kicked || d.blocks.iter().any(|b| b.state != SandState::Bare));
        // Where other sand is, whatever it is now, it is left alone.
        if self.dunes.iter().any(|d| d.under(all).next().is_some()) {
            return;
        }
        let blocks = blocks.map(|at| (at, Dust::Plain, SandState::Heap)).collect();
        let dune = Dune { kicked: true, ..Dune::new(&Sand { room, blocks }) };
        dune.blocks.iter().for_each(|b| b.tell(&mut self.medium));
        self.dunes.push(dune);
        self.obstacle_changes += 1;
        let kicked = |d: &Dune| d.kicked && d.room == room;
        if self.dunes.iter().filter(|d| kicked(d)).count() > KICKED_HEAPS {
            let oldest = self.dunes.iter().position(kicked).expect("there are some");
            self.take_away(oldest);
        }
    }

    /// The heaps jerboas kicked up in this room are gone.
    pub(super) fn blow_the_heaps_away(&mut self, room: Rect) {
        while let Some(d) = self.dunes.iter().position(|d| d.kicked && d.room == room) {
            self.take_away(d);
        }
    }

    fn take_away(&mut self, d: usize) {
        let mut dune = self.dunes.remove(d);
        self.obstacle_changes += 1;
        for block in &mut dune.blocks {
            block.turn(SandState::Bare);
            block.tell(&mut self.medium);
        }
    }

    /// The heat of what comes up to a block with these bounds, from whichever side the most comes.
    fn heat_beside(&self, (x0, y0, x1, y1): Rect) -> f32 {
        let beside = [(-1, 0), (1, 0), (0, -1), (0, 1)].map(|(dx, dy)| {
            let by = |v: usize, d: i32| v.saturating_add_signed((d * BLOCK as i32) as isize);
            (by(x0, dx), by(y0, dy), by(x1, dx), by(y1, dy))
        });
        beside.map(|b| self.cold_and_heat_over(b).1).into_iter().fold(0.0, f32::max)
    }

    /// The sand of a room as it was at first: nobody is there.
    pub(super) fn sand_as_at_first(&mut self, room: Rect) {
        for block in self.dunes.iter_mut().filter(|d| d.room == room).flat_map(|d| &mut d.blocks) {
            block.turn(block.at_first);
        }
        self.restore_sand();
    }

    /// What the waves of this tick do to the sand of the room one is in, and time to its glass.
    pub(super) fn run_sand(&mut self, events: &mut Events) {
        for d in 0..self.dunes.len() {
            if !self.is_in(self.dunes[d].room) {
                continue;
            }
            let mut broken = Vec::new();
            for k in 0..self.dunes[d].blocks.len() {
                let mut block = self.dunes[d].blocks[k];
                if matches!(block.state, SandState::Window | SandState::Bare | SandState::Mirage) {
                    continue;
                }
                let (cold, mut hot) = self.cold_and_heat_over(block.bounds());
                if block.state == SandState::Glass && block.left == 0 && block.dust == Dust::Blue {
                    // It keeps the red back, all of it: what comes up to it warms it, or a heap turned to
                    // cold glass on all its sides would shut what is under it in for good.
                    hot = self.heat_beside(block.bounds()) / PANE_WARMS;
                }
                let [was_cold, was_hot] = block.took.map(|v| v * SAND_FADES);
                block.took = [was_cold + cold / GLASS_BREAKS, (was_hot + hot / SAND_MELTS).min(1.0)];
                block.left = block.left.saturating_sub(1);
                let [cold, hot] = block.took;
                match block.state {
                    SandState::Heap if hot >= 1.0 => {
                        block.turn(SandState::Glass);
                        events.melted_sand += 1;
                    }
                    SandState::Glass if hot >= 1.0 => block.left = GLASS_GLOWS,
                    // A crack takes a while from one block to the next.
                    SandState::Glass if block.left > 0 && cold >= 1.0 && self.tick.is_multiple_of(CRACK_RUNS) => {
                        block.turn(SandState::Litter);
                        broken.push(block.bounds());
                    }
                    // Cold glass takes no harm.
                    SandState::Glass if block.left == 0 => block.took[0] = 0.0,
                    // Half a breach is no way for anyone, and keeps the red off the sand behind.
                    SandState::Litter
                        if !self.dunes[d].kicked && !self.dunes[d].opens_a_way(block.at, |x, y| self.is_wall(x, y)) =>
                    {
                        block.left = block.left.saturating_sub(HALF_A_BREACH);
                        if block.left == 0 && self.is_walked_on(block.bounds(), 1) {
                            block.left = 1;
                        } else if block.left == 0 {
                            block.turn(SandState::Heap);
                        }
                    }
                    SandState::Litter if self.is_walked_on(block.bounds(), BLOCK / 2) => block.left = LITTER_LASTS,
                    SandState::Litter if block.left == 0 => {
                        block.turn(if self.dunes[d].kicked { SandState::Bare } else { SandState::Heap });
                    }
                    _ => {}
                }
                let has_turned = block.state != self.dunes[d].blocks[k].state;
                self.dunes[d].blocks[k] = block;
                if has_turned {
                    block.tell(&mut self.medium);
                }
            }
            events.shattered += broken.len();
            broken.into_iter().for_each(|b| self.dunes[d].crack_round(b));
        }
    }

    /// Whether the ship, or an enemy, is on a block with these bounds, or no farther from it than
    /// that.
    fn is_walked_on(&self, (x0, y0, x1, y1): Rect, by: usize) -> bool {
        let (x, y, r) = (self.player.x, self.player.y, UNIT_RADIUS + by as f32);
        let ship = x + r > x0 as f32 && x - r < x1 as f32 && y + r > y0 as f32 && y - r < y1 as f32;
        let wide = (x0.saturating_sub(by), y0.saturating_sub(by), x1 + by, y1 + by);
        ship || self.structures.iter().any(|s| s.is_enemy() && !s.is_broken() && rects_overlap(s.bounds(), wide))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::path_gen::BLOCK;
    use crate::tuning::SHOT_LEVELS;

    const NOTHING: Input =
        Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (1.0, 0.0), bomb: false, action: false };
    const BLUE: Input = Input { fire: [true, false], ..NOTHING };
    const RED: Input = Input { fire: [false, true], ..NOTHING };
    const BOTH: Input = Input { fire: [true, true], ..NOTHING };
    const EAST: Input = Input { move_dir: (1.0, 0.0), ..NOTHING };

    /// Where the ship is, in blocks, and a wall of sand or glass from top to bottom of the room, so
    /// many columns thick, its first column at 40.
    fn wall(ship: f32, thick: usize, dust: Dust, state: SandState) -> Arena {
        walls(ship, |_| Some(dust), thick, state, &[])
    }

    /// The same, the dust of each row given, and buttons beyond: their block, their color.
    fn walls(
        ship: f32,
        dust: impl Fn(usize) -> Option<Dust>,
        thick: usize,
        state: SandState,
        buttons: &[((usize, usize), f32)],
    ) -> Arena {
        let button = |&((x, y), color): &((usize, usize), f32)| {
            Structure::trigger((BLOCK * x, BLOCK * y, BLOCK * x + 24, BLOCK * y + 24), color, 1)
        };
        let mut map = Map::one_screen((ship * 6.0, 150.0), buttons.iter().map(button).collect());
        let rows = (0..50).filter_map(|y| Some((y, dust(y)?)));
        let blocks = rows.flat_map(|(y, d)| (40..40 + thick).map(move |x| ((x, y), d, state))).collect();
        map.sands = vec![Sand { room: (0, 0, 480, 300), blocks }];
        Arena::from_map(&map)
    }

    /// The seconds until that is so, that input held.
    fn until(a: &mut Arena, input: Input, seconds: u32, done: impl Fn(&Arena) -> bool) -> Option<f32> {
        (0..180 * seconds).find(|_| (a.step(input), done(a)).1).map(|t| t as f32 / 180.0)
    }

    /// What is at that block.
    fn at(a: &Arena, x: usize, y: usize) -> SandState {
        a.sand().find(|b| b.bounds == cells_of((x, y))).expect("a block there").state
    }

    /// Red opens a window in a heap, from close by sooner than from afar; neither blue nor green.
    #[test]
    fn red_melts_a_window_in_a_heap() {
        let through = |a: &Arena| (24..26).all(|y| (40..42).all(|x| at(a, x, y) == SandState::Glass));
        let took = |ship, input| until(&mut wall(ship, 2, Dust::Plain, SandState::Heap), input, 5, through);
        let (near, far) = (took(32.0, RED), took(26.0, RED));
        println!("{near:?} from 8 blocks, {far:?} from 14");
        assert!(near.is_some_and(|t| t < 1.6) && far.is_some_and(|t| t < 3.6) && near < far, "{near:?} {far:?}");
        assert_eq!((took(32.0, BLUE), took(32.0, BOTH)), (None, None));
    }

    /// Nobody goes through a heap, nor through glass; blue breaks it while it is hot, not once it is
    /// cold; and the way is shut again a while after they are gone.
    #[test]
    fn glass_only_breaks_while_it_is_hot() {
        let through = |a: &Arena| a.player().x > 6.0 * 44.0;
        let opened = |a: &Arena| (24..26).all(|y| (40..42).all(|x| at(a, x, y) == SandState::Litter));
        for state in [SandState::Heap, SandState::Glass] {
            assert!(until(&mut wall(34.0, 2, Dust::Plain, state), EAST, 3, through).is_none(), "{state:?}");
        }
        for waits in [0, 5] {
            let mut a = wall(32.0, 2, Dust::Plain, SandState::Heap);
            (0..360).for_each(|_| drop(a.step(RED)));
            (0..180 * waits).for_each(|_| drop(a.step(NOTHING)));
            let broke = until(&mut a, BLUE, 4, opened);
            println!("after {waits} s: {broke:?}");
            assert_eq!(broke.is_some(), waits == 0, "after {waits} s: {broke:?}");
            if waits == 0 {
                assert!(broke.is_some_and(|t| t < 1.5), "{broke:?}");
                assert!(until(&mut a, EAST, 3, through).is_some(), "the way is open");
                let again = until(&mut a, NOTHING, 40, |a| at(a, 40, 25) == SandState::Heap);
                assert!(again.is_some_and(|t| t > 15.0), "{again:?}");
            }
        }
    }

    /// How long a button takes behind such a wall, if it goes on.
    fn sets_off(state: SandState, dust: Dust, color: f32, input: Input) -> Option<f32> {
        let mut a = walls(32.0, |_| Some(dust), 2, state, &[((48, 23), color)]);
        until(&mut a, input, 6, |a| a.structures()[0].is_on())
    }

    /// Clear glass is a window for every color, sand and litter for none.
    #[test]
    fn waves_go_through_glass_and_die_in_sand() {
        let [blue, green, red] = SHOT_LEVELS;
        for (color, input) in [(blue, BLUE), (green, BOTH), (red, RED)] {
            let window = sets_off(SandState::Window, Dust::Plain, color, input);
            let litter = sets_off(SandState::Litter, Dust::Plain, color, input);
            println!("{color}: {window:?} through glass, {litter:?} through litter");
            assert!(window.is_some_and(|t| t < 3.0) && litter.is_none(), "{color}: {window:?}, {litter:?}");
        }
    }

    /// A pane keeps a color back: both keys held, only one voice comes out of it.
    #[test]
    fn a_pane_parts_the_two_voices() {
        let [blue, green, red] = SHOT_LEVELS;
        let through = |dust, color, input| sets_off(SandState::Window, dust, color, input);
        assert!(sets_off(SandState::Window, Dust::Plain, red, BOTH).is_none(), "green is no red");
        assert!(through(Dust::Red, red, BOTH).is_some_and(|t| t < 3.0));
        assert!(through(Dust::Blue, blue, BOTH).is_some_and(|t| t < 2.0));
        for (dust, color, input) in [
            (Dust::Red, blue, BLUE),
            (Dust::Red, blue, BOTH),
            (Dust::Red, green, BOTH),
            (Dust::Blue, red, RED),
            (Dust::Blue, red, BOTH),
            (Dust::Blue, green, BOTH),
        ] {
            assert_eq!(through(dust, color, input), None, "{dust:?}, {color}, {input:?}");
        }
    }

    /// Two panes side by side, a button behind the seam: the two voices meet again, and are green.
    #[test]
    fn green_is_made_again_behind_two_panes() {
        let dust = |y| Some(if y < 25 { Dust::Red } else { Dust::Blue });
        let took = |from: f32, button: usize| {
            let mut a = walls(from, dust, 1, SandState::Window, &[((button, 23), SHOT_LEVELS[1])]);
            until(&mut a, BOTH, 6, |a| a.structures()[0].is_on())
        };
        let (close, there) = (took(30.0, 43), took(30.0, 47));
        println!("{close:?} right behind, {there:?} further");
        assert!(there.is_some_and(|t| t < 3.0), "{there:?}");
    }

    /// Behind a red pane, what is hot is not broken: no blue comes. Behind a blue one nothing melts.
    #[test]
    fn a_pane_shields_what_is_behind_it() {
        let behind = |dust, input| {
            let mut a = wall(30.0, 1, dust, SandState::Window);
            let room = (0, 0, 480, 300);
            let blocks = (0..50).map(|y| ((44, y), Dust::Plain, SandState::Heap)).collect();
            a.dunes.push(Dune::new(&Sand { room, blocks }));
            a.restore_sand();
            until(&mut a, input, 6, |a| at(a, 44, 25) == SandState::Glass)
        };
        assert!(behind(Dust::Red, RED).is_some() && behind(Dust::Red, BOTH).is_some());
        assert_eq!((behind(Dust::Blue, RED), behind(Dust::Blue, BOTH)), (None, None));
    }

    /// Hot, glass has no color yet: or the first layer of blue dust would keep the red from the next.
    #[test]
    fn blue_dust_melts_all_the_way_through() {
        let mut a = wall(32.0, 2, Dust::Blue, SandState::Heap);
        let through = |a: &Arena| (24..26).all(|y| (40..42).all(|x| at(a, x, y) == SandState::Glass));
        assert!(until(&mut a, RED, 5, through).is_some());
    }

    /// Two panes side by side never make a wave of their own, however long the water has been still:
    /// what each channel of the colors leaves uncomputed is left alone.
    #[test]
    fn panes_never_make_waves() {
        let dust = |y| Some(if y % 12 < 6 { Dust::Red } else { Dust::Blue });
        let mut a = walls(30.0, dust, 1, SandState::Window, &[((47, 23), SHOT_LEVELS[1])]);
        (0..180 * 2).for_each(|t| drop(a.step(if t % 120 < 60 { BOTH } else { BLUE })));
        let highest = |a: &Arena| {
            let all = (0..300).flat_map(|y| (0..480).map(move |x| (x, y)));
            all.map(|(x, y)| a.value(x, y).abs()).fold(0.0, f32::max)
        };
        let mut was = f32::MAX;
        for _ in 0..6 {
            (0..180 * 8).for_each(|_| drop(a.step(NOTHING)));
            let now = highest(&a);
            assert!(now < 0.02 && now <= was.max(1e-6), "{was}, then {now}");
            was = now;
        }
    }

    /// Violet, that no cannon makes, is longer than red: blue glass keeps it back, red glass does not,
    /// whether there are other waves about or not.
    #[test]
    fn blue_glass_keeps_violet_back_too() {
        let through = |dust, with: bool| {
            let mut a = wall(30.0, 1, dust, SandState::Window);
            let mut most = 0.0f32;
            for t in 0..180 * 3 {
                if t < 60 && t % 20 == 0 {
                    a.medium.emit(crate::Burst::beam(200, 150, crate::tuning::VIOLET, (1.0, 0.0), 14.0));
                }
                a.step(if with { RED } else { NOTHING });
                let wave = a.medium.own_wavelength(290, 150).filter(|w| *w > 80.0);
                most = most.max(if wave.is_some() { a.value(290, 150).abs() } else { 0.0 });
            }
            most
        };
        for with in [false, true] {
            let (red, blue) = (through(Dust::Red, with), through(Dust::Blue, with));
            println!("with red {with}: {red} through red glass, {blue} through blue glass");
            assert!(blue < 0.2 * red, "with red {with}: {red}, {blue}");
        }
    }

    /// A heap that is not there stops nobody, and no wave.
    #[test]
    fn ships_and_waves_go_through_a_mirage() {
        let mut a = wall(34.0, 3, Dust::Plain, SandState::Mirage);
        assert!(until(&mut a, EAST, 3, |a| a.player().x > 6.0 * 46.0).is_some());
        assert!(sets_off(SandState::Mirage, Dust::Plain, SHOT_LEVELS[0], BLUE).is_some());
    }

    /// Behind glass one is out of the wind, near enough; a heap does not shelter.
    #[test]
    fn glass_keeps_the_wind_off() {
        for (state, blocks, is_out) in
            [(SandState::Glass, 4, true), (SandState::Glass, 14, false), (SandState::Heap, 4, false)]
        {
            let a = wall(20.0, 1, Dust::Plain, state);
            let zone = crate::arena::Zone::Disc { at: (240.0, 150.0), radius: 200.0 };
            let wind = crate::arena::Wind { zone, push: (0.7, 0.0), from: 0, until: 60, room: (0, 0, 480, 300) };
            let at = (6.0 * (41 + blocks) as f32, 150.0);
            assert_eq!(a.is_out_of_the_wind(&wind, at), is_out, "{state:?}, {blocks} blocks behind");
        }
    }

    /// A gate two blocks thick, its first layer broken: it heaps up soon, and may be melted again.
    /// Broken through, it stays open a while.
    #[test]
    fn half_a_breach_does_not_last() {
        let after = |broken: usize, seconds: u32| {
            let mut a = wall(32.0, 2, Dust::Plain, SandState::Heap);
            let there = |p: (f32, f32)| p.0 < 6.0 * (40 + broken) as f32 && (p.1 - 150.0).abs() < 12.0;
            let room = a.dunes[0].room;
            a.turn_sand(room, SandState::Litter, there);
            (0..180 * seconds).for_each(|_| drop(a.step(NOTHING)));
            a.sand().filter(|s| s.state == SandState::Litter).count()
        };
        assert!(after(1, 1) > 0);
        assert_eq!(after(1, 3), 0);
        assert!(after(2, 10) > 0);
    }

    /// Whatever turns under a wave, and whatever a pane takes, it dies out.
    #[test]
    fn waves_die_out_whatever_melted_under_them() {
        for dust in [Dust::Plain, Dust::Red, Dust::Blue] {
            let mut a = wall(32.0, 2, dust, SandState::Heap);
            (0..180 * 6).for_each(|t| drop(a.step(if t % 360 < 180 { RED } else { BLUE })));
            (0..180 * 12).for_each(|_| drop(a.step(NOTHING)));
            let left = (0..300).flat_map(|y| (0..480).map(move |x| (x, y))).map(|(x, y)| a.value(x, y).abs());
            let left = left.fold(0.0, f32::max);
            assert!(left < 0.01, "{dust:?}: {left}");
        }
    }

    /// A tool: how long sand holds a button back, by how thick it is and from where one fires.
    #[test]
    #[ignore = "a tool: what sand lets through, in the end"]
    fn how_long_sand_holds() {
        let [blue, green, red] = SHOT_LEVELS;
        for ship in [37.0, 34.0, 30.0, 24.0] {
            for thick in [2, 3, 4] {
                for (color, input) in [(blue, BLUE), (green, BOTH), (red, RED)] {
                    for state in [SandState::Litter, SandState::Heap] {
                        if state == SandState::Heap && color == red {
                            continue;
                        }
                        let mut a = walls(ship, |_| Some(Dust::Plain), thick, state, &[((46, 23), color)]);
                        a.add_hull(1);
                        let took = until(&mut a, input, 18, |a| a.structures()[0].is_on());
                        println!(
                            "SAND {} blocks off, {thick} thick, {color} {state:?}: {took:?}, {:.2}, melted {}",
                            40.0 - ship,
                            a.structures()[0].charge(),
                            a.sand().filter(|b| b.state == SandState::Glass).count()
                        );
                    }
                }
            }
        }
    }

    /// A tool: whether blue gets to a button before the hot glass it goes through breaks.
    #[test]
    #[ignore = "a tool: a race between a button and a crack"]
    fn blue_against_hot_glass() {
        for ship in [35.0, 32.0, 28.0, 24.0] {
            for thick in [2, 3] {
                for button in [44, 50, 58] {
                    let mut a =
                        walls(ship, |_| Some(Dust::Plain), thick, SandState::Heap, &[((button, 23), SHOT_LEVELS[0])]);
                    let opened = until(&mut a, RED, 8, |a| {
                        (23..27).all(|y| (40..40 + thick).all(|x| at(a, x, y) == SandState::Glass))
                    });
                    (0..60).for_each(|_| drop(a.step(RED)));
                    let (mut on, mut broke) = (None, None);
                    for t in 0..180 * 6 {
                        a.step(BLUE);
                        if on.is_none() && a.structures()[0].is_on() {
                            on = Some(t as f32 / 180.0);
                        }
                        if broke.is_none() && at(&a, 40, 25) == SandState::Litter {
                            broke = Some(t as f32 / 180.0);
                        }
                    }
                    println!(
                        "RACE {} off, {thick} thick, button {} behind: window {opened:?}, on {on:?}, broke {broke:?}",
                        40.0 - ship,
                        button - 40
                    );
                }
            }
        }
    }
}
