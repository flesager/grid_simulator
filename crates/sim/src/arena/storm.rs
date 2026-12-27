// SPDX-License-Identifier: GPL-3.0-or-later
//! Lightning, and what it runs through. Hollow ground gets wet under blue and dries under red, block
//! by block, and stays as it is; wet, it conducts, as wires do. Both keys at once on a rod call the
//! lightning there, after a moment; it also falls by itself now and then. It goes at once through all
//! that conducts and touches, side by side; but if an earth does, it takes the shortest ways there,
//! and all the rest is dead. What it touches is set off, whoever stands in it is hurt, and the ground
//! boils dry under them. Neither ships nor waves mind this ground.

use super::blocks::Plot;
use super::{Arena, Events, VaneKind};
use crate::Burst;
use crate::path_gen::BLOCK;
use crate::structure::{Rect, middle, rects_overlap};
use crate::tuning::{
    BOLT_LINGERS, BOLT_WARNS, DRIES, HORN_CYCLES, HORN_SINGS, RAIN_FADES, ROD_EVERY, SHOT_LEVELS, WETS,
};
use std::collections::{HashSet, VecDeque};

/// A block, counted in blocks on the map.
type Block = (usize, usize);

/// What a block of ground is, that lightning may run through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lead {
    /// Hollow ground: it only conducts while it is wet.
    Gutter {
        wet: bool,
    },
    Wire,
    /// It drinks the lightning.
    Earth,
}

/// The circuit of a room.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Storm {
    /// Its room, without the walls.
    pub room: Rect,
    pub leads: Vec<(Block, Lead)>,
    /// Its rods, by the numbers of the triggers that call the lightning.
    pub rods: Vec<usize>,
    /// Its horns: their body, by number, and the color each sings.
    pub horns: Vec<(usize, f32)>,
    /// Its jars: the well of each, by number, empty until it is struck.
    pub jars: Vec<usize>,
}

/// A block of a circuit, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeadLook {
    /// Its cells.
    pub bounds: Rect,
    pub lead: Lead,
    /// How near hollow ground is to change, from 0 to 1.
    pub turns: f32,
    /// How many blocks it is from the nearest rod it is joined to, if it is to one.
    pub far: Option<u32>,
    /// It is about to be struck: how near that is, from 0 to 1.
    pub crackles: Option<f32>,
    /// The ticks since it was struck, for a little while.
    pub struck: Option<u64>,
    /// Whether what is on each side of it conducts too, or could: left, right, above, below.
    pub links: [bool; 4],
}

/// The lightning about to fall on a rod.
#[derive(Clone, Copy, Debug)]
struct Rod {
    /// The trigger that calls it, by number.
    body: usize,
    /// The tick it falls at, if it is under way.
    falls_at: Option<u64>,
    /// The tick it falls by itself after: none while nobody is there.
    by_itself: Option<u64>,
}

/// What a block of the ground is now.
#[derive(Clone, Copy, Debug)]
struct Ground {
    at: Block,
    lead: Lead,
    at_first: Lead,
    /// The blue and the red it took in lately, as shares of what wets it and dries it.
    took: [f32; 2],
}

impl Ground {
    /// How near it is to change, from 0 to 1.
    fn turns(&self) -> f32 {
        let [cold, hot] = self.took;
        match self.lead {
            Lead::Gutter { wet } => (if wet { hot - cold } else { cold - hot }).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }
}

/// The circuit of a room, in the arena.
#[derive(Clone, Debug)]
pub(super) struct Circuit {
    room: Rect,
    ground: Vec<Ground>,
    plot: Plot,
    rods: Vec<Rod>,
    horns: Vec<(usize, f32)>,
    jars: Vec<usize>,
    /// The blocks of the machines that stand there: wires show that they go to them.
    machines: HashSet<Block>,
    /// How far each block of the room is from a rod, looked for again now and then.
    joined: Way,
    /// What is about to be struck, and what was: the blocks, and the tick it is.
    soon: Vec<(Block, u64)>,
    struck: Vec<(Block, u64)>,
    /// The last block that red dried, and when.
    steams: Option<(Block, u64)>,
}

/// How far each block of a room is, going from side to side through what conducts.
#[derive(Clone, Debug, Default)]
struct Way {
    /// The first block of the room, and how many across.
    from: Block,
    across: usize,
    far: Vec<Option<u32>>,
}

impl Way {
    fn far(&self, (x, y): Block) -> Option<u32> {
        let (x, y) = (x.checked_sub(self.from.0)?, y.checked_sub(self.from.1)?);
        if x < self.across { *self.far.get(y * self.across + x)? } else { None }
    }
}

/// The four blocks beside one.
fn beside((x, y): Block) -> impl Iterator<Item = Block> {
    [(x.checked_sub(1), Some(y)), (Some(x + 1), Some(y)), (Some(x), y.checked_sub(1)), (Some(x), Some(y + 1))]
        .into_iter()
        .filter_map(|(x, y)| Some((x?, y?)))
}

/// The blocks that some map cells are in.
fn blocks_of((x0, y0, x1, y1): Rect) -> impl Iterator<Item = Block> {
    (y0 / BLOCK..=(y1 - 1) / BLOCK).flat_map(move |y| (x0 / BLOCK..=(x1 - 1) / BLOCK).map(move |x| (x, y)))
}

/// What conducts in a room now, block by block.
struct Net {
    from: Block,
    across: usize,
    conducts: Vec<bool>,
    earths: Vec<Block>,
}

impl Net {
    fn place(&self, (x, y): Block) -> Option<usize> {
        let (x, y) = (x.checked_sub(self.from.0)?, y.checked_sub(self.from.1)?);
        let k = y * self.across + x;
        (x < self.across && k < self.conducts.len()).then_some(k)
    }

    /// How far each block is from the nearest of these, no farther than that.
    fn spreads_from(&self, starts: &[Block], most: u32) -> Way {
        let mut far = vec![None; self.conducts.len()];
        let mut todo: VecDeque<Block> = VecDeque::new();
        for &b in starts {
            if let Some(k) = self.place(b).filter(|&k| self.conducts[k]) {
                far[k] = Some(0);
                todo.push_back(b);
            }
        }
        while let Some(b) = todo.pop_front() {
            let next = self.place(b).and_then(|k| far[k]).expect("reached") + 1;
            if next > most {
                break;
            }
            for n in beside(b) {
                if let Some(k) = self.place(n).filter(|&k| self.conducts[k] && far[k].is_none()) {
                    far[k] = Some(next);
                    todo.push_back(n);
                }
            }
        }
        Way { from: self.from, across: self.across, far }
    }

    /// What is live if lightning falls there: all that is joined to it, or, if an earth is, only the
    /// shortest ways to the nearest one.
    fn live_from(&self, starts: &[Block]) -> Vec<Block> {
        let out = self.spreads_from(starts, u32::MAX);
        let nearest = self.earths.iter().filter_map(|&e| out.far(e)).min();
        let all = (0..self.conducts.len()).map(|k| (self.from.0 + k % self.across, self.from.1 + k / self.across));
        let Some(nearest) = nearest else { return all.filter(|&b| out.far(b).is_some()).collect() };
        let ends: Vec<Block> = self.earths.iter().copied().filter(|&e| out.far(e) == Some(nearest)).collect();
        let back = self.spreads_from(&ends, nearest);
        let on_the_way = |b: &Block| out.far(*b).zip(back.far(*b)).is_some_and(|(a, b)| a + b == nearest);
        all.filter(on_the_way).collect()
    }
}

impl Circuit {
    pub(super) fn new(storm: &Storm) -> Self {
        let ground =
            storm.leads.iter().map(|&(at, lead)| Ground { at, lead, at_first: lead, took: [0.0; 2] }).collect();
        let rod = |&body: &usize| Rod { body, falls_at: None, by_itself: None };
        Self {
            room: storm.room,
            ground,
            plot: Plot::new(storm.leads.iter().map(|l| l.0)),
            rods: storm.rods.iter().map(rod).collect(),
            horns: storm.horns.clone(),
            jars: storm.jars.clone(),
            machines: HashSet::new(),
            joined: Way::default(),
            soon: Vec::new(),
            struck: Vec::new(),
            steams: None,
        }
    }

    /// The block of its ground that is there.
    fn at(&self, (x, y): Block) -> Option<&Ground> {
        let (x, y) = (x * BLOCK, y * BLOCK);
        self.plot.under((x, y, x + 1, y + 1)).next().map(|k| &self.ground[k])
    }

    /// Whether what is on each side of a block of it is of it too, a rod or a machine as well.
    fn links_of(&self, (x, y): Block) -> [bool; 4] {
        let is_of_it = |b: Block| self.at(b).is_some() || self.machines.contains(&b);
        [
            x > 0 && is_of_it((x.saturating_sub(1), y)),
            is_of_it((x + 1, y)),
            y > 0 && is_of_it((x, y.saturating_sub(1))),
            is_of_it((x, y + 1)),
        ]
    }
}

/// So many ticks between two times one looks at what is joined to a rod.
const LOOKS_EVERY: u64 = 6;
/// How far apart, in cells, the points of the arrow of a vane that touch what is under it.
const ALONG: f32 = 2.0;

impl Arena {
    /// The ground lightning may run through, block by block.
    pub fn leads(&self) -> impl Iterator<Item = LeadLook> + '_ {
        self.circuits.iter().flat_map(move |c| {
            let when = |all: &[(Block, u64)], at| all.iter().find(|(b, _)| *b == at).map(|(_, tick)| *tick);
            c.ground.iter().map(move |g| LeadLook {
                bounds: super::blocks::cells_of(g.at),
                lead: g.lead,
                turns: g.turns(),
                far: c.joined.far(g.at),
                crackles: when(&c.soon, g.at).map(|at| self.nears(at)),
                struck: when(&c.struck, g.at).map(|at| self.tick.saturating_sub(at)),
                links: c.links_of(g.at),
            })
        })
    }

    fn nears(&self, at: u64) -> f32 {
        1.0 - (at.saturating_sub(self.tick) as f32 / BOLT_WARNS as f32).min(1.0)
    }

    /// Finds the machines of each circuit, once all that stands on the map does.
    pub(super) fn link_the_circuits(&mut self) {
        for k in 0..self.circuits.len() {
            let c = &self.circuits[k];
            let machines = self.takes_lightning(c).flat_map(|i| blocks_of(self.structures[i].bounds())).collect();
            self.circuits[k].machines = machines;
        }
    }

    /// All in the room of a circuit that lightning does something to: rods, horns, triggers, lamps.
    fn takes_lightning<'a>(&'a self, c: &'a Circuit) -> impl Iterator<Item = usize> + 'a {
        let is_here = |i: &usize| {
            let (x, y) = self.structures[*i].center();
            let (x, y) = (x as usize, y as usize);
            (c.room.0..c.room.2).contains(&x) && (c.room.1..c.room.3).contains(&y)
        };
        let triggers = (0..self.structures.len()).filter(|&i| self.structures[i].as_trigger().is_some());
        triggers.filter(is_here).chain(c.horns.iter().map(|h| h.0)).chain(self.embers_in(c.room))
    }

    /// The rods: the trigger of each, by number; how near the lightning is to fall there, if it is
    /// about to; and the ticks since it fell, for a little while.
    pub fn rods(&self) -> impl Iterator<Item = (usize, Option<f32>, Option<u64>)> + '_ {
        self.circuits.iter().flat_map(move |c| {
            c.rods.iter().map(move |r| {
                let foot = blocks_of(self.structures[r.body].bounds()).next();
                let struck = c.struck.iter().find(|(b, _)| Some(*b) == foot);
                (r.body, r.falls_at.map(|at| self.nears(at)), struck.map(|(_, at)| self.tick.saturating_sub(*at)))
            })
        })
    }

    /// The horns, and the color each sings.
    pub fn horns(&self) -> impl Iterator<Item = (usize, f32)> + '_ {
        self.circuits.iter().flat_map(|c| c.horns.iter().copied())
    }

    /// Whether a structure is a rod, by its number.
    pub fn is_a_rod(&self, i: usize) -> bool {
        self.circuits.iter().any(|c| c.rods.iter().any(|r| r.body == i))
    }

    /// Whether a well is a jar, by its number: only lightning fills it.
    pub fn is_a_jar(&self, well: usize) -> bool {
        self.circuits.iter().any(|c| c.jars.contains(&well))
    }

    /// What conducts in a room now.
    fn net_of(&self, c: &Circuit) -> Net {
        let (x0, y0, x1, y1) = c.room;
        let (from, to) = ((x0 / BLOCK, y0 / BLOCK), (x1.div_ceil(BLOCK), y1.div_ceil(BLOCK)));
        let (across, down) = (to.0 - from.0, to.1 - from.1);
        let mut net = Net { from, across, conducts: vec![false; across * down], earths: Vec::new() };
        for g in &c.ground {
            if g.lead == Lead::Earth {
                net.earths.push(g.at);
            }
        }
        let ground = c.ground.iter().filter(|g| g.lead != Lead::Gutter { wet: false }).map(|g| g.at);
        let rods = c.rods.iter().flat_map(|r| blocks_of(self.structures[r.body].bounds()));
        for b in ground.chain(rods).chain(self.iron_that_moves(c.room)) {
            if let Some(k) = net.place(b) {
                net.conducts[k] = true;
            }
        }
        net
    }

    /// What conducts of the machines of a room: the arrows of its vanes, the bodies of its trains.
    fn iron_that_moves(&self, room: Rect) -> Vec<Block> {
        let arrows = self.vanes.iter().map(|t| t.vane).filter(|v| v.room == room && v.kind == VaneKind::Arrow);
        let along = |(x, y): (f32, f32), angle: f32| {
            let (sin, cos) = angle.sin_cos();
            // Two lines side by side: from a block to the next one by their sides, even aslant.
            (0..=(super::vanes::ARROW / ALONG) as usize).flat_map(move |k| {
                let far = k as f32 * ALONG;
                [-1.5, 1.5].map(|aside| {
                    ((x + far * cos - aside * sin) as usize / BLOCK, (y + far * sin + aside * cos) as usize / BLOCK)
                })
            })
        };
        let mut all: Vec<Block> = arrows.flat_map(|v| along(v.at, v.angle)).collect();
        let hulls = self.trains.iter().filter(|t| t.train.room == room).flat_map(|t| t.train.hulls());
        let hulls = hulls.filter(|&h| !self.structures[h].is_broken());
        // Those whose middle it is over.
        for (x0, y0, x1, y1) in hulls.map(|h| self.structures[h].bounds()) {
            let half = BLOCK / 2;
            all.extend(blocks_of((x0, y0, x1, y1)).filter(|&(x, y)| {
                let (x, y) = (x * BLOCK + half, y * BLOCK + half);
                (x0..x1).contains(&x) && (y0..y1).contains(&y)
            }));
        }
        all
    }

    /// The blocks that would be live if lightning fell on that rod now.
    fn live_from(&self, c: &Circuit, rod: usize) -> Vec<Block> {
        let feet: Vec<Block> = blocks_of(self.structures[c.rods[rod].body].bounds()).collect();
        self.net_of(c).live_from(&feet)
    }

    /// The cells that lightning would go through if it fell on that rod, by the number of its trigger.
    #[cfg(test)]
    pub(crate) fn would_be_live(&self, body: usize) -> Vec<Rect> {
        let of = |c: &Circuit| c.rods.iter().position(|r| r.body == body).map(|r| self.live_from(c, r));
        let live = self.circuits.iter().find_map(of).unwrap_or_default();
        live.into_iter().map(super::blocks::cells_of).collect()
    }

    /// More of such ground in a room.
    pub(super) fn pour_a_storm(&mut self, storm: &Storm) {
        self.circuits.push(Circuit::new(storm));
        self.link_the_circuits();
    }

    /// The ground that was struck this very tick, or the last one: for who may stand on it.
    pub(super) fn struck_ground(&self) -> impl Iterator<Item = Rect> + '_ {
        let now = self.circuits.iter().flat_map(|c| &c.struck).filter(|(_, at)| *at + 1 >= self.tick);
        now.map(|(b, _)| super::blocks::cells_of(*b))
    }

    /// Wets, or dries, the hollow ground of a room whose middle is there: how many blocks changed.
    pub(super) fn turn_gutters(&mut self, room: Rect, wet: bool, there: impl Fn((f32, f32)) -> bool) -> usize {
        let grounds = self.circuits.iter_mut().filter(|c| c.room == room).flat_map(|c| &mut c.ground);
        let turns =
            |g: &&mut Ground| g.lead == Lead::Gutter { wet: !wet } && there(middle(super::blocks::cells_of(g.at)));
        grounds.filter(turns).map(|g| (g.lead, g.took) = (Lead::Gutter { wet }, [0.0; 2])).count()
    }

    /// The hollow ground of a room as it was at first, and nothing about to fall there.
    pub(super) fn gutters_as_at_first(&mut self, room: Rect) {
        for c in self.circuits.iter_mut().filter(|c| c.room == room) {
            c.ground.iter_mut().for_each(|g| (g.lead, g.took) = (g.at_first, [0.0; 2]));
            c.steams = None;
        }
        self.calm_the_storms();
    }

    /// The hollow ground of a room, block by block: its middle, and whether it is wet.
    pub(super) fn gutters_in(&self, room: Rect) -> impl Iterator<Item = ((f32, f32), bool)> + '_ {
        self.circuits.iter().filter(move |c| c.room == room).flat_map(|c| &c.ground).filter_map(|g| match g.lead {
            Lead::Gutter { wet } => Some((middle(super::blocks::cells_of(g.at)), wet)),
            _ => None,
        })
    }

    /// The blocks on the shortest ways between two points through what conducts: none if there is no
    /// way, or if one of them is on dry ground.
    pub(super) fn water_between(&self, a: (f32, f32), b: (f32, f32)) -> Vec<Rect> {
        let block = |p: (f32, f32)| ((p.0.max(0.0) as usize) / BLOCK, (p.1.max(0.0) as usize) / BLOCK);
        let Some(c) = self.circuits.iter().find(|c| c.at(block(a)).is_some()) else { return Vec::new() };
        let is_wet = |p| c.at(block(p)).is_some_and(|g| g.lead == Lead::Gutter { wet: true });
        if !is_wet(a) || !is_wet(b) {
            return Vec::new();
        }
        let mut net = self.net_of(c);
        net.earths = vec![block(b)];
        if net.spreads_from(&[block(a)], u32::MAX).far(block(b)).is_none() {
            return Vec::new();
        }
        net.live_from(&[block(a)]).into_iter().map(super::blocks::cells_of).collect()
    }

    /// Where red dried the ground of a room last, if that is so many ticks ago or less.
    pub(super) fn steam_in(&self, room: Rect, ago: u64) -> Option<(f32, f32)> {
        let here = self.circuits.iter().filter(|c| c.room == room).filter_map(|c| c.steams);
        let last = here.max_by_key(|s| s.1).filter(|(_, at)| self.tick <= at + ago)?;
        Some(middle(super::blocks::cells_of(last.0)))
    }

    /// Shows lightning on these blocks.
    pub(super) fn shows_struck(&mut self, cells: Vec<Rect>) {
        let tick = self.tick;
        for c in &mut self.circuits {
            let of_it = cells.iter().map(|b| (b.0 / BLOCK, b.1 / BLOCK)).filter(|&b| c.at(b).is_some());
            let of_it: Vec<(Block, u64)> = of_it.map(|b| (b, tick)).collect();
            c.struck.extend(of_it);
        }
    }

    /// Nothing falls any more, but what is wet stays so.
    pub(super) fn calm_the_storms(&mut self) {
        for c in &mut self.circuits {
            c.rods.iter_mut().for_each(|r| (r.falls_at, r.by_itself) = (None, None));
            c.soon.clear();
            c.struck.clear();
        }
        let rods: Vec<usize> = self.rods().map(|r| r.0).collect();
        rods.into_iter().for_each(|i| self.structures[i].switch_off());
    }

    /// What the waves of this tick do to the hollow ground of the room one is in; then the lightning.
    pub(super) fn run_storms(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.circuits.len() {
            self.circuits[k].struck.retain(|(_, at)| tick < at + BOLT_LINGERS);
            if !self.is_in(self.circuits[k].room) {
                self.circuits[k].soon.clear();
                for r in 0..self.circuits[k].rods.len() {
                    let rod = &mut self.circuits[k].rods[r];
                    (rod.falls_at, rod.by_itself) = (None, None);
                    let body = rod.body;
                    self.structures[body].switch_off();
                }
                continue;
            }
            self.rain_and_dry(k, events);
            self.call_the_lightning(k, tick, events);
        }
    }

    fn rain_and_dry(&mut self, k: usize, events: &mut Events) {
        for g in 0..self.circuits[k].ground.len() {
            let mut ground = self.circuits[k].ground[g];
            let Lead::Gutter { wet } = ground.lead else { continue };
            let (cold, hot) = self.cold_and_heat_over(super::blocks::cells_of(ground.at));
            let [was_cold, was_hot] = ground.took.map(|v| v * RAIN_FADES);
            ground.took = [was_cold + cold / WETS, was_hot + hot / DRIES];
            if ground.turns() >= 1.0 {
                (ground.lead, ground.took) = (Lead::Gutter { wet: !wet }, [0.0; 2]);
                if wet {
                    events.dried += 1;
                    self.circuits[k].steams = Some((ground.at, self.tick));
                } else {
                    events.rained += 1;
                }
            }
            self.circuits[k].ground[g] = ground;
        }
    }

    fn call_the_lightning(&mut self, k: usize, tick: u64, events: &mut Events) {
        let count = self.circuits[k].rods.len() as u64;
        let mut falls = Vec::new();
        for r in 0..self.circuits[k].rods.len() {
            let mut rod = self.circuits[k].rods[r];
            // One at a time, each in its turn.
            let by_itself = *rod.by_itself.get_or_insert(tick + ROD_EVERY * (r as u64 + 1));
            if rod.falls_at.is_none() && (self.structures[rod.body].is_on() || tick >= by_itself) {
                rod.falls_at = Some(tick + BOLT_WARNS);
                events.called += 1;
            }
            if rod.falls_at == Some(tick) {
                rod.falls_at = None;
                if tick >= by_itself {
                    rod.by_itself = Some(by_itself + ROD_EVERY * count);
                }
                self.structures[rod.body].switch_off();
                falls.push(r);
            }
            self.circuits[k].rods[r] = rod;
        }
        for &r in &falls {
            let live = self.live_from(&self.circuits[k], r);
            self.strike_all_on(k, &live, tick, events);
        }
        if tick.is_multiple_of(LOOKS_EVERY) || !falls.is_empty() {
            let c = &self.circuits[k];
            let (net, feet) = (self.net_of(c), |r: &Rod| blocks_of(self.structures[r.body].bounds()));
            let joined = net.spreads_from(&c.rods.iter().flat_map(feet).collect::<Vec<_>>(), u32::MAX);
            let mut soon: Vec<(Block, u64)> = Vec::new();
            for rod in &c.rods {
                let Some(at) = rod.falls_at else { continue };
                for b in net.live_from(&feet(rod).collect::<Vec<_>>()) {
                    match soon.iter_mut().find(|(s, _)| *s == b) {
                        Some(seen) => seen.1 = seen.1.min(at),
                        None => soon.push((b, at)),
                    }
                }
            }
            (self.circuits[k].joined, self.circuits[k].soon) = (joined, soon);
        }
    }

    /// All that lightning does as it goes through these blocks.
    fn strike_all_on(&mut self, k: usize, live: &[Block], tick: u64, events: &mut Events) {
        events.bolts += 1;
        self.circuits[k].struck.retain(|(b, _)| !live.contains(b));
        self.circuits[k].struck.extend(live.iter().map(|&b| (b, tick)));
        let cells: Vec<Rect> = live.iter().map(|&b| super::blocks::cells_of(b)).collect();
        let is_on = |bounds: Rect| cells.iter().any(|&c| rects_overlap(c, bounds));
        // By their sides, not by their corners.
        let touches = |(x0, y0, x1, y1): Rect| {
            is_on((x0.saturating_sub(1), y0, x1 + 1, y1)) || is_on((x0, y0.saturating_sub(1), x1, y1 + 1))
        };
        let machines: Vec<usize> = self.takes_lightning(&self.circuits[k]).collect();
        for i in machines {
            let s = &self.structures[i];
            if self.is_a_rod(i) || s.is_broken() || !touches(s.bounds()) {
                continue;
            }
            if let Some(&(_, color)) = self.circuits[k].horns.iter().find(|h| h.0 == i) {
                self.sound_the_horn(i, color);
                events.horns.push(color);
            } else if !self.light_the_lamp(i, tick, events) {
                self.structures[i].shock(1.0);
                if self.structures[i].switch_on(tick) {
                    events.triggered.push(i);
                    self.peel(i);
                }
            }
        }
        for n in 0..self.circuits[k].jars.len() {
            let well = self.circuits[k].jars[n];
            let (x, y) = self.wells[well].0.at;
            let (x, y) = (x as usize, y as usize);
            if is_on((x - BLOCK - 1, y - BLOCK + 1, x + BLOCK + 1, y + BLOCK - 1))
                || is_on((x - BLOCK + 1, y - BLOCK - 1, x + BLOCK - 1, y + BLOCK + 1))
            {
                self.wells[well].1 = self.wells[well].1.min(tick);
            }
        }
        // Who stands in it, and the ground that boils dry under them.
        let mut boils = Vec::new();
        for i in 0..self.structures.len() {
            let s = &self.structures[i];
            if s.is_enemy() && !s.is_broken() && is_on(s.bounds()) {
                boils.push(s.bounds());
                if self.structures[i].shock(1.0) {
                    self.break_structure(i, events);
                }
            }
        }
        let ship = self.player_cells();
        if let Some(under) = cells.iter().find(|&&c| rects_overlap(c, ship)) {
            boils.push(ship);
            let (x, y) = middle(*under);
            let away = super::unit((self.player.x - x, self.player.y - y)).unwrap_or((0.0, 1.0));
            self.hit_player(away, events);
        }
        let room = self.circuits[k].room;
        for (x0, y0, x1, y1) in boils {
            let half = (BLOCK / 2) as f32;
            let (x0, y0, x1, y1) = (x0 as f32 - half, y0 as f32 - half, x1 as f32 + half, y1 as f32 + half);
            self.turn_gutters(room, false, |(x, y)| x > x0 && x < x1 && y > y0 && y < y1);
        }
    }

    /// One ring of its color, all round: a blue one rains, a red one dries.
    fn sound_the_horn(&mut self, i: usize, color: f32) {
        let (x, y) = self.structures[i].center();
        // Yellow is long too.
        let level = usize::from(color != SHOT_LEVELS[0]);
        let ring = Burst::point(x as usize, y as usize, color);
        self.medium.emit(Burst { amplitude: HORN_SINGS[level], cycles: HORN_CYCLES, ..ring });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::vanes::Turning;
    use crate::arena::{Ember, EmberHeat, Input, Temper, Vane, Well};
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::{PLAYER_HULL, VIOLET};
    use crate::waves::{EnemyKind, enemy};

    const NOTHING: Input =
        Input { move_dir: (0.0, 0.0), fire: [false; 2], aim: (1.0, 0.0), bomb: false, action: false };
    const BLUE: [bool; 2] = [true, false];
    const BOTH: [bool; 2] = [true, true];
    const RED: [bool; 2] = [false, true];

    /// A screen drawn with some boxes of letters (column, row, wide, high, letter), as rooms are: `M`
    /// is a violet button, `L` a lamp that does not burn, `B` and `C` a blue horn and a red one.
    fn drawn(ship: Block, boxes: &[(usize, usize, usize, usize, char)]) -> Arena {
        let (mut map, mut storm) = (Map::one_screen(place(ship), vec![]), Storm::default());
        storm.room = (0, 0, 480, 300);
        for &(x, y, w, h, letter) in boxes {
            let (rect, body) = ((BLOCK * x, BLOCK * y, BLOCK * (x + w), BLOCK * (y + h)), map.structures.len());
            let mut lead = |lead| storm.leads.extend((y..y + h).flat_map(|y| (x..x + w).map(move |x| ((x, y), lead))));
            match letter {
                '-' => lead(Lead::Gutter { wet: false }),
                '=' => lead(Lead::Gutter { wet: true }),
                ':' => lead(Lead::Wire),
                '_' => lead(Lead::Earth),
                '^' => {
                    storm.rods.push(body);
                    map.structures.push(Structure::trigger(rect, SHOT_LEVELS[1], 8));
                }
                'M' => map.structures.push(Structure::trigger(rect, VIOLET, 1)),
                'L' => {
                    let temper = Temper::Lamp { lit: false, wanted: true };
                    map.embers.push(Ember { room: storm.room, body, lock: 1, temper });
                    map.structures.push(Structure::vat(rect));
                }
                'B' | 'C' => {
                    storm.horns.push((body, SHOT_LEVELS[if letter == 'B' { 0 } else { 2 }]));
                    let shape = crate::footprint::Footprint::rect(BLOCK * w, BLOCK * h);
                    map.structures.push(Structure::ditch_shaped((rect.0, rect.1), shape));
                }
                'J' => {
                    storm.jars.push(map.wells.len());
                    map.wells.push(Well { at: middle(rect), color: VIOLET });
                }
                '#' => map.structures.push(Structure::scenery(rect)),
                _ => panic!("{letter}"),
            }
        }
        map.storms = vec![storm];
        Arena::from_map(&map)
    }

    fn place((x, y): Block) -> (f32, f32) {
        ((BLOCK * x) as f32, (BLOCK * y) as f32)
    }

    fn is_wet(a: &Arena, at: Block) -> bool {
        a.leads().any(|l| l.bounds == super::super::blocks::cells_of(at) && l.lead == Lead::Gutter { wet: true })
    }

    /// Fires these keys there until it is so: the seconds it took, or none after so many.
    fn fire(a: &mut Arena, keys: [bool; 2], at: Block, most: u32, done: impl Fn(&Arena) -> bool) -> Option<f32> {
        let ticks = (0..180 * most).find(|_| {
            let (x, y) = place(at);
            a.step(Input { fire: keys, aim: (x - a.player().x, y - a.player().y), ..NOTHING });
            done(a)
        });
        ticks.map(|t| t as f32 / 180.0)
    }

    fn wait(a: &mut Arena, ticks: u64) -> usize {
        (0..ticks).map(|_| a.step(NOTHING).bolts).sum()
    }

    /// The ship goes there at once, and calls the lightning: whether that button is on after it.
    fn sets_off(a: &mut Arena, from: Block, rod: Block, button: usize) -> bool {
        let (x, y) = place(from);
        a.move_player_to((x, y));
        let falls = |a: &Arena| a.rods().any(|r| r.1.is_some());
        fire(a, BOTH, rod, 3, falls).expect("the lightning comes");
        assert_eq!(wait(a, BOLT_WARNS + 2), 1, "once");
        a.structures()[button].is_on()
    }

    /// Rain falls far and straight, heat works close, both at once do next to nothing.
    #[test]
    fn blue_wets_hollow_ground_and_red_dries_it() {
        let along = |ship, wet| drawn((ship, 25), &[(30, 24, 12, 2, if wet { '=' } else { '-' }), (70, 2, 2, 2, '^')]);
        let row = |a: &Arena, wet| (30..42).filter(|&x| is_wet(a, (x, 24)) == wet || is_wet(a, (x, 25)) == wet).count();
        for ship in [26, 16] {
            let took = fire(&mut along(ship, false), BLUE, (36, 25), 3, |a| row(a, true) == 12);
            println!("rain from {}: {took:?}", 30 - ship);
            assert!(took.is_some_and(|t| t < 1.6), "{took:?} from {}", 30 - ship);
        }
        let across = |y| drawn((36, y), &[(30, 24, 12, 2, '='), (70, 2, 2, 2, '^')]);
        let cut = |a: &Arena| (30..42).any(|x| !is_wet(a, (x, 24)) && !is_wet(a, (x, 25)));
        let (near, far) = (fire(&mut across(31), RED, (36, 25), 3, cut), fire(&mut across(45), RED, (36, 25), 4, cut));
        println!("heat from 5: {near:?}, from 19: {far:?}");
        assert!(near.is_some_and(|t| t < 1.5) && far.is_none(), "{near:?} {far:?}");
        let mut both = along(22, false);
        fire(&mut both, BOTH, (36, 25), 1, |_| false);
        assert!(row(&both, true) < 8, "{}", row(&both, true));
        assert!((0..400).any(|_| (both.step(Input { move_dir: (1.0, 0.0), ..NOTHING }), both.player().x > 260.0).1));
    }

    /// A fork: from the rod to a button by a dry gutter, and to an earth by a wet one.
    fn fork() -> Arena {
        drawn(
            (37, 40),
            &[
                (35, 14, 4, 4, 'M'),
                (30, 30, 2, 2, '^'),
                (32, 30, 6, 2, ':'),
                (36, 18, 2, 4, ':'),
                (36, 22, 2, 8, '-'),
                (38, 30, 10, 2, '='),
                (48, 30, 2, 2, '_'),
            ],
        )
    }

    #[test]
    fn lightning_goes_to_the_earth_unless_one_cuts_the_way() {
        let whole = |a: &Arena| (22..30).all(|y| is_wet(a, (36, y)) || is_wet(a, (37, y)));
        let cut = |a: &Arena| (38..48).any(|x| !is_wet(a, (x, 30)) && !is_wet(a, (x, 31)));
        let mut a = fork();
        assert!(fire(&mut a, BLUE, (37, 24), 3, whole).is_some());
        assert!(!sets_off(&mut a, (24, 36), (31, 31), 0), "all of it wet, the earth drinks it");
        let live = a.circuits[0].struck.iter().map(|s| s.0).collect::<Vec<_>>();
        assert!(live.contains(&(40, 30)) && !live.contains(&(36, 20)), "{live:?}");
        a.move_player_to(place((43, 37)));
        assert!(fire(&mut a, RED, (43, 31), 4, cut).is_some());
        wait(&mut a, 90);
        assert!(whole(&a) && sets_off(&mut a, (24, 36), (31, 31), 0), "cut there");
        // Neither key alone calls it, nor a dry gutter leads it.
        for keys in [BLUE, RED] {
            let mut a = fork();
            a.move_player_to(place((24, 31)));
            assert!(fire(&mut a, keys, (31, 31), 5, |a| a.rods().any(|r| r.1.is_some())).is_none(), "{keys:?}");
        }
        assert!(!sets_off(&mut fork(), (24, 36), (31, 31), 0));
    }

    #[test]
    fn it_falls_by_itself_now_and_then_while_one_is_there() {
        let mut a = drawn((10, 40), &[(35, 14, 4, 4, 'M'), (30, 15, 2, 2, '^'), (32, 15, 3, 1, ':')]);
        assert_eq!(wait(&mut a, ROD_EVERY - 1), 0);
        assert!(a.rods().all(|r| r.1.is_none()));
        assert_eq!(wait(&mut a, BOLT_WARNS + 3), 1);
        assert!(a.structures()[0].is_on(), "whatever its color");
        assert_eq!(wait(&mut a, ROD_EVERY + BOLT_WARNS + 1), 1);
    }

    /// Who stands in it is hurt, the ship and the others, and the ground dries under them.
    #[test]
    fn it_strikes_who_has_wet_feet() {
        let hollow = [(30, 14, 18, 22, '='), (26, 10, 2, 2, '^'), (28, 10, 3, 2, ':'), (30, 12, 2, 2, ':')];
        let mut a = drawn((20, 11), &hollow);
        let at = |x: usize| enemy(EnemyKind::Weasel, (BLOCK * x, BLOCK * 30), SHOT_LEVELS[2], 1, 0).with_speed(0.01);
        a.add_structure(at(36));
        a.add_structure(at(60));
        fire(&mut a, BOTH, (27, 11), 3, |a| a.rods().any(|r| r.1.is_some())).expect("it comes");
        a.move_player_to(place((40, 20)));
        a.still_the_waves();
        assert_eq!(wait(&mut a, BOLT_WARNS + 2), 1);
        assert!(a.structures()[1].is_broken() && !a.structures()[2].is_broken());
        assert_eq!(a.player().hull(), PLAYER_HULL - 1);
        assert!(!is_wet(&a, (40, 20)) && is_wet(&a, (46, 34)));
    }

    /// The arrow of a vane is iron: where it points, it is the piece a wire lacks.
    #[test]
    fn it_goes_along_the_arrow_of_a_vane() {
        let wires = [(20, 24, 2, 2, '^'), (22, 24, 8, 1, ':'), (36, 24, 6, 1, ':'), (42, 23, 4, 4, 'M')];
        for (angle, on) in [(None, false), (Some(0.0), true), (Some(1.0), false)] {
            let mut a = drawn((24, 40), &wires);
            if let Some(angle) = angle {
                let at = middle(super::super::blocks::cells_of((30, 24)));
                let fin = a.structures().len();
                Vane::parts(at, angle, VIOLET, 5).into_iter().for_each(|s| a.add_structure(s));
                // It stays as it is.
                a.light(fin + 1);
                let (room, tail) = (a.circuits[0].room, fin + 1);
                a.vanes.push(Turning::new(Vane { at, angle, room, fin, tail, kind: VaneKind::Arrow }));
            }
            assert_eq!(sets_off(&mut a, (24, 36), (21, 25), 1), on, "{angle:?}");
        }
    }

    /// A horn rains, or dries, where no shot gets; a lamp lights; a jar fills, and is empty again.
    #[test]
    fn it_sounds_horns_lights_lamps_and_fills_jars() {
        for (horn, wet) in [('B', false), ('C', true)] {
            let gutter = if wet { '=' } else { '-' };
            let all = [(20, 24, 2, 2, '^'), (22, 25, 22, 1, ':'), (43, 26, 1, 1, ':'), (43, 27, 2, 2, horn)];
            let mut a = drawn((12, 25), &[&all[..], &[(48, 20, 2, 16, gutter), (30, 26, 2, 24, '#')]].concat());
            fire(&mut a, BOTH, (21, 25), 3, |a| a.rods().any(|r| r.1.is_some())).expect("it comes");
            wait(&mut a, BOLT_WARNS + 270);
            let turned = (20..36).filter(|&y| is_wet(&a, (48, y)) != wet || is_wet(&a, (49, y)) != wet).count();
            println!("{horn}: {turned} of 16");
            assert!(turned >= 14, "{horn}: {turned} of 16");
        }
        let mut a =
            drawn((12, 25), &[(20, 24, 2, 2, '^'), (22, 25, 10, 1, ':'), (32, 24, 2, 2, 'L'), (28, 26, 2, 2, 'J')]);
        let full = |a: &Arena| a.wells().all(|(_, full)| full == 1.0);
        wait(&mut a, 600);
        assert!(!full(&a), "empty at first");
        fire(&mut a, BOTH, (21, 25), 3, |a| a.rods().any(|r| r.1.is_some())).expect("it comes");
        wait(&mut a, BOLT_WARNS + 2);
        assert!(full(&a) && a.embers().all(|e| matches!(e.heat, EmberHeat::Lamp { lit: true, .. })));
        a.move_player_to(place((29, 29)));
        assert!(a.step(Input { action: true, ..NOTHING }).taken);
        assert!(a.step(Input { action: true, ..NOTHING }).let_go);
        assert_eq!(wait(&mut a, 900), 0);
        assert!(!full(&a), "until it is struck again");
    }
}
