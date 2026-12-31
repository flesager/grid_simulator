// SPDX-License-Identifier: GPL-3.0-or-later
//! Bosses: large monsters made of several structures that move as one. Their
//! shapes are the drawings of `art/monsters`, cut into parts: limbs and a
//! core that break to their color, and armor that reflects. Some of the
//! armor, the plate, shuts the core in until the limbs are broken; the core
//! broken, the boss is beaten. What each one is made of and does is in a file
//! of its own, the cutting in `drawing`; the arena moves them
//! (`arena::bosses`).

use crate::footprint::Side;
use crate::tuning::{BALLS_REST, BOSS_REST, EAGLE_GLIDES, NET_RESTS};

pub mod ammout;
pub mod bakunawa;
pub mod bonnacon;
pub mod carcinos;
pub(crate) mod drawing;
pub mod eagle;
pub mod ghost_net;
pub mod great_ear;
pub mod humbaba;
pub mod kit;
pub mod sampo;
pub mod ullikummi;

use drawing::Blueprint;
pub(crate) use drawing::{Cut, drawn, next, turned};

/// The bosses there are.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BossKind {
    /// The crab of Lerna: two blue claws, then its green back.
    Carcinos,
    /// The bull of the bestiaries: it flees, and fires behind it. Two blue
    /// haunches, then its green rump. Its front, here, is its rear.
    Bonnacon,
    /// The Devourer of the Egyptian scales: green jaws and a red mane, to be
    /// hurt evenly, then its blue belly, from behind.
    Ammout,
    /// The lost fishing net that goes on fishing: its red bag is open to who
    /// dares into its mouth, between two green wings that shut as long as
    /// their blue floats hold them.
    GhostNet,
    /// The eagle whose wings make the wind: bone in front, feathers behind,
    /// blue at the tips of its wings, green on its arms, its body red.
    Eagle,
    /// The mill of the Kalevala, planted in its room: three millstones, blue,
    /// green and red, each to be broken while it grinds.
    Sampo,
    /// The listening station: it answers where it hears. A sensor for each color
    /// of the cannons, then its heart, violet: only an exchanger can reach it.
    GreatEar,
    /// The serpent coiled round the last moon, the six others in its belly;
    /// then its throat, violet, which only that moon can light.
    Bakunawa,
    /// Seven radiances that light up a pair at a time, the last one violet, then
    /// his mouth, open while he roars.
    Humbaba,
    /// New stones to break while they burn, columns that fill the room, then the
    /// violet seam at his feet.
    Ullikummi,
    /// One of those told as data.
    Kit(&'static kit::Recipe),
}

impl BossKind {
    /// All of them, in the order they are met.
    pub const ALL: [BossKind; 10] = [
        BossKind::Carcinos,
        BossKind::Bonnacon,
        BossKind::Ammout,
        BossKind::GhostNet,
        BossKind::Eagle,
        BossKind::Sampo,
        BossKind::GreatEar,
        BossKind::Bakunawa,
        BossKind::Humbaba,
        BossKind::Ullikummi,
    ];

    /// Its drawing, and what its cells are for.
    fn blueprint(self) -> Blueprint {
        match self {
            BossKind::Carcinos => carcinos::blueprint(),
            BossKind::Bonnacon => bonnacon::blueprint(),
            BossKind::Ammout => ammout::blueprint(),
            BossKind::GhostNet => ghost_net::blueprint(),
            BossKind::Eagle => eagle::blueprint(),
            BossKind::Sampo => sampo::blueprint(),
            BossKind::GreatEar => great_ear::blueprint(),
            BossKind::Bakunawa => bakunawa::blueprint(),
            BossKind::Humbaba => humbaba::blueprint(),
            BossKind::Ullikummi => ullikummi::blueprint(),
            BossKind::Kit(recipe) => (recipe.blueprint)(),
        }
    }

    /// Its name, as the player reads it.
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Carcinos => "CARCINOS",
            BossKind::Bonnacon => "THE BONNACON",
            BossKind::Ammout => "AMMOUT",
            BossKind::GhostNet => "THE GHOST NET",
            BossKind::Eagle => "THE EAGLE",
            BossKind::Sampo => "THE SAMPO",
            BossKind::GreatEar => "THE GREAT EAR",
            BossKind::Bakunawa => "BAKUNAWA",
            BossKind::Humbaba => "HUMBABA",
            BossKind::Ullikummi => "ULLIKUMMI",
            BossKind::Kit(recipe) => recipe.name,
        }
    }

    /// Who it is, in a few words, for those who meet it.
    pub fn epithet(self) -> &'static str {
        match self {
            BossKind::Carcinos => "the crab of the marsh",
            BossKind::Bonnacon => "the bull that flees",
            BossKind::Ammout => "the devourer of the scales",
            BossKind::GhostNet => "lost at sea, still fishing",
            BossKind::Eagle => "whose wings make the wind",
            BossKind::Sampo => "the mill no one stops",
            BossKind::GreatEar => "it hears every shot",
            BossKind::Bakunawa => "the swallower of moons",
            BossKind::Humbaba => "guardian of the cedar forest",
            BossKind::Ullikummi => "the deaf giant that grows",
            BossKind::Kit(recipe) => recipe.epithet,
        }
    }

    /// Whether it stands in the middle of its room and never leaves it.
    pub(crate) fn is_planted(self) -> bool {
        matches!(
            self,
            BossKind::Sampo | BossKind::GreatEar | BossKind::Bakunawa | BossKind::Humbaba | BossKind::Ullikummi
        ) || matches!(self, BossKind::Kit(recipe) if !recipe.necks && !recipe.along_a_wall)
    }

    /// How far behind the middle of its room one that never leaves it stands, in
    /// cells: what it needs before it.
    pub(crate) fn stands_back(self) -> f32 {
        match self {
            BossKind::Humbaba => 22.0,
            BossKind::Kit(recipe) if recipe.chain => 26.0,
            BossKind::Kit(recipe) => recipe.back,
            _ => 0.0,
        }
    }

    /// Whether it is given a larger room than the others: it takes much of it, and
    /// one fights all round it.
    pub(crate) fn wants_room(self) -> bool {
        match self {
            BossKind::Bakunawa | BossKind::Humbaba | BossKind::Ullikummi => true,
            BossKind::Kit(recipe) => recipe.room.larger,
            _ => false,
        }
    }

    /// Whether it runs away once beaten, instead of breaking.
    pub fn flees(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.flees)
    }

    /// Whether lamps stand in its room.
    pub(crate) fn has_lamps(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.room.lamps)
    }

    /// The way it is drawn facing, for one whose room is entered facing that way.
    pub(crate) fn drawn_facing(self, way_in: Side) -> Side {
        match self {
            BossKind::Kit(recipe) if recipe.along_a_wall && way_in == Side::Top => Side::Top,
            BossKind::Kit(recipe) if recipe.along_a_wall => Side::Bottom,
            BossKind::Kit(recipe) => recipe.drawn.unwrap_or(way_in),
            _ => way_in,
        }
    }

    /// Whether it flies on a line.
    pub(crate) fn has_a_line(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.line)
    }

    /// Whether a net hangs in its room.
    pub(crate) fn has_a_net(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.room.net)
    }

    /// The colors of the light that goes with it, one after the other.
    pub(crate) fn lights(self) -> &'static [f32] {
        match self {
            BossKind::Kit(recipe) => recipe.room.light,
            _ => &[],
        }
    }

    /// The other drawings of its bodies: whose each is, and as a boss of its own.
    pub(crate) fn other_drawings(self) -> Vec<(usize, BossKind)> {
        let BossKind::Kit(recipe) = self else { return Vec::new() };
        let second = recipe.second.map(|r| (0, r));
        second.into_iter().chain(recipe.poses.iter().copied()).map(|(body, r)| (body, BossKind::Kit(r))).collect()
    }

    /// Whether masts stand in its room, and mirrors hang there.
    pub(crate) fn has_masts(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.room.masts)
    }

    /// Whether its first body waits by the wall opposite to the way in.
    pub(crate) fn waits_far(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.far_side)
    }

    /// The heaps of snow of its room, in blocks from its middle.
    pub(crate) fn heaps(self) -> &'static [(f32, f32)] {
        match self {
            BossKind::Kit(recipe) => recipe.room.heaps,
            _ => &[],
        }
    }

    /// Its sand.
    pub(crate) fn sands(self) -> &'static [kit::Bed] {
        match self {
            BossKind::Kit(recipe) => recipe.room.sands,
            _ => &[],
        }
    }

    /// What is laid there.
    pub(crate) fn laid(self) -> &'static [kit::Strip] {
        match self {
            BossKind::Kit(recipe) => recipe.room.laid,
            _ => &[],
        }
    }

    /// How wide the hill in its middle is, if it has one.
    pub(crate) fn hill(self) -> Option<f32> {
        match self {
            BossKind::Kit(recipe) => recipe.room.hill,
            _ => None,
        }
    }

    /// How wide the pool in its middle is, if it has one.
    pub(crate) fn hole(self) -> Option<f32> {
        match self {
            BossKind::Kit(recipe) => recipe.room.hole,
            _ => None,
        }
    }

    /// Where the great glass across it is, if it has one.
    pub(crate) fn glass(self) -> Option<f32> {
        match self {
            BossKind::Kit(recipe) => recipe.room.glass,
            _ => None,
        }
    }

    /// The brakes of what turns there.
    pub(crate) fn brakes(self) -> &'static [(f32, f32)] {
        match self {
            BossKind::Kit(recipe) => recipe.room.brakes,
            _ => &[],
        }
    }

    /// Whether plates that make violet stand by its walls.
    pub(crate) fn has_plates(self) -> bool {
        matches!(self, BossKind::GreatEar) || matches!(self, BossKind::Kit(recipe) if recipe.room.plates)
    }

    /// Whether the lamps of the fair burn there.
    pub(crate) fn is_of_the_fair(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.room.fair)
    }

    /// The water of its room that freezes.
    pub(crate) fn waters(self) -> &'static [kit::Pool] {
        match self {
            BossKind::Kit(recipe) => recipe.room.waters,
            _ => &[],
        }
    }

    /// Whether it carries people off to the pools of its room.
    pub(crate) fn has_pools(self) -> bool {
        matches!(self, BossKind::Kit(recipe) if recipe.room.pools)
    }

    /// Whether it turns to face another way.
    pub(crate) fn turns(self) -> bool {
        !matches!(
            self,
            BossKind::Sampo | BossKind::Bakunawa | BossKind::Humbaba | BossKind::Ullikummi | BossKind::Kit(_)
        )
    }

    /// What it does as the fight begins, at `tick`.
    pub(crate) fn first_act(self, tick: u64) -> Act {
        let next = tick + BOSS_REST;
        match self {
            BossKind::Carcinos => Act::Carcinos(carcinos::Act::Following { next }),
            BossKind::Bonnacon => Act::Bonnacon(bonnacon::Act::Fleeing { next: tick + BALLS_REST }),
            BossKind::Ammout => Act::Ammout(ammout::Act::Stalking { next }),
            BossKind::GhostNet => Act::GhostNet(ghost_net::Act::Drifting { fires: tick + NET_RESTS, shuts: tick }),
            // First it shows its back.
            BossKind::Eagle => Act::Eagle(eagle::Act::Gliding { legs: 2, until: tick + EAGLE_GLIDES }),
            BossKind::Sampo => Act::Sampo(sampo::Act::Changing { stone: 0, at: tick + BOSS_REST / 2 }),
            BossKind::Bakunawa => Act::Bakunawa(bakunawa::Act::Circling { spits: next }),
            BossKind::Humbaba => Act::Humbaba(humbaba::Act::Watching { roars: next, claws: None }),
            BossKind::Ullikummi => Act::Ullikummi(ullikummi::Act::Standing { strikes: next, ground: false }),
            BossKind::Kit(recipe) => Act::Kit(recipe.first(tick)),
            BossKind::GreatEar => Act::GreatEar(great_ear::Act::Listening {
                side: None,
                turns: tick,
                answers: tick,
                quiet: tick,
                answered: 0,
            }),
        }
    }

    /// What it has in mind as the fight begins.
    pub(crate) fn first_memory(self) -> Memory {
        match self {
            BossKind::Carcinos
            | BossKind::Bonnacon
            | BossKind::Eagle
            | BossKind::Sampo
            | BossKind::GreatEar
            | BossKind::Bakunawa
            | BossKind::Kit(_) => Memory::Nothing,
            BossKind::Ammout => Memory::AloneSince(None),
            BossKind::Humbaba => Memory::Trunks([None; 3]),
            BossKind::Ullikummi => Memory::Growth(ullikummi::Growth::first()),
            BossKind::GhostNet => Memory::Shut([0; 2]),
        }
    }
}

/// What a part of a boss is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// Reflects, never breaks.
    Armor,
    /// Armor that shuts the core in, and falls once the limbs are broken.
    Plate,
    /// Breaks to its color.
    Limb,
    /// Breaks to its color; then the boss is beaten.
    Core,
}

/// A part of a boss on the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Part {
    pub(crate) role: Role,
    pub(crate) name: &'static str,
    /// The limb it falls with, by name.
    pub(crate) hangs_on: Option<&'static str>,
    /// Whether it stands apart from it: what fell or grew beside a boss.
    pub(crate) beside: bool,
    /// The body it moves with.
    pub(crate) body: usize,
    /// Its number among the structures.
    pub(crate) number: usize,
}

/// What moves as one: most bosses are one body, some are several. All are cut from one
/// drawing, and each has its own way from there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Body {
    /// Where the box of the whole drawing starts, for its parts, broken ones included: off
    /// the map, sometimes, for one drawn far from there.
    pub(crate) corner: (i64, i64),
    /// Fraction of a cell it moved since its last step.
    pub(crate) travel: f32,
    /// How far it has turned from how it is drawn, in steps (see `drawing::POSES`).
    pub(crate) pose: u32,
    /// The point it turns round, from that corner, in cells.
    pub(crate) pivot: (f32, f32),
}

/// What a boss keeps in mind through a fight, besides what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Memory {
    Nothing,
    /// Since when one limb of Ammout is broken and not the other.
    AloneSince(Option<u64>),
    /// How far each wing of the Ghost Net is shut, in steps: from 0, open, to
    /// `ghost_net::SHUT`.
    Shut([u32; 2]),
    /// The ticks the trunks of Humbaba land at, once called.
    Trunks([Option<u64>; 3]),
    Growth(ullikummi::Growth),
}

impl Memory {
    /// The boss just turned: its parts are where they are drawn.
    pub(crate) fn faced_anew(&mut self) {
        if let Memory::Shut(shut) = self {
            *shut = [0; 2];
        }
    }
}

/// Whether a boss fights, and what it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
// There is one in the game: nothing to save by boxing it.
#[allow(clippy::large_enum_variant)]
pub enum Mood {
    /// Nobody in its room: it waits.
    Asleep,
    /// Someone came in for the first time: it wakes, from one tick to another.
    /// Nothing hurts it yet, and it does nothing.
    Waking {
        from: u64,
        until: u64,
    },
    Fighting(Act),
    /// Its core is broken.
    Beaten,
}

/// What a boss that fights is doing: each has its own ways.
#[derive(Clone, Copy, Debug, PartialEq)]
// As above.
#[allow(clippy::large_enum_variant)]
pub enum Act {
    Carcinos(carcinos::Act),
    Bonnacon(bonnacon::Act),
    Ammout(ammout::Act),
    GhostNet(ghost_net::Act),
    Eagle(eagle::Act),
    Sampo(sampo::Act),
    GreatEar(great_ear::Act),
    Bakunawa(bakunawa::Act),
    Humbaba(humbaba::Act),
    Ullikummi(ullikummi::Act),
    Kit(kit::Play),
}

/// What of a boss shows that it is about to act.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// This part (its number among the structures).
    Part(usize),
    /// Its plate, or its core once the plate has fallen.
    Outermost,
    /// Its limbs, or its armor once they are broken.
    Limbs,
    /// All of it.
    Everything,
}

/// A boss on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct Boss {
    pub(crate) kind: BossKind,
    pub(crate) facing: Side,
    pub(crate) parts: Vec<Part>,
    pub(crate) mood: Mood,
    /// At least one; most have no other.
    pub(crate) bodies: Vec<Body>,
    /// Ticks the player has not been in front of it, in a row.
    pub(crate) flanked: u32,
    /// The tick it can turn again from.
    pub(crate) turns_from: u64,
    pub(crate) memory: Memory,
    /// How many bombs went off on it in this fight.
    pub(crate) bombed: usize,
    /// The tick it is out of sight at, once it ran away.
    pub(crate) gone_at: u64,
}

impl Boss {
    pub fn kind(&self) -> BossKind {
        self.kind
    }

    /// Where the box of the whole drawing of its first body starts.
    pub(crate) fn corner(&self) -> (usize, usize) {
        let (x, y) = self.bodies[0].corner;
        (x.max(0) as usize, y.max(0) as usize)
    }

    /// The side its front is on.
    pub fn facing(&self) -> Side {
        self.facing
    }

    pub fn mood(&self) -> Mood {
        self.mood
    }

    /// Whether time stands still now, for what flies.
    pub(crate) fn has_stopped_time(&self) -> bool {
        match (self.kind, self.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) => recipe.stills && play.aside() == Some(0),
            _ => false,
        }
    }

    /// Whether all its bodies but the first are only seen.
    pub(crate) fn has_false_ones(&self) -> bool {
        matches!(self.kind, BossKind::Kit(recipe) if recipe.false_ones)
    }

    /// What there is of it besides its bodies, as its recipe tells it, once it fights.
    pub(crate) fn besides(&self, tick: u64) -> Option<kit::Besides> {
        match (self.kind, self.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) => recipe.besides.map(|tells| tells(&play, tick)),
            _ => None,
        }
    }

    /// How much of it shows now, from 0 to 1: all of it, but for those that fade.
    pub(crate) fn shows(&self, tick: u64) -> f32 {
        match self.besides(tick) {
            Some(kit::Besides::Shows(share)) => share,
            _ => 1.0,
        }
    }

    /// Whether this part, by number, is of a body that shows it, as one of several is about to act.
    pub fn warns_with(&self, i: usize) -> bool {
        let Mood::Fighting(Act::Kit(play)) = self.mood else { return true };
        play.warns == 0 || self.parts.iter().any(|p| p.number == i && play.warns & (1 << p.body) != 0)
    }

    /// The part that shows it is about to strike or fire, if it is.
    pub fn warning_part(&self) -> Option<Warning> {
        match self.mood {
            Mood::Fighting(Act::Kit(play)) => match self.kind {
                BossKind::Kit(recipe) if recipe.step(play).is_some_and(|s| s.warns) => Some(Warning::Everything),
                _ => None,
            },
            Mood::Fighting(Act::Carcinos(carcinos::Act::Warning { part, .. })) => Some(Warning::Part(part)),
            Mood::Fighting(Act::Bonnacon(bonnacon::Act::Warning { .. })) => Some(Warning::Outermost),
            Mood::Fighting(Act::Ammout(ammout::Act::Warning { .. })) => Some(Warning::Limbs),
            Mood::Fighting(Act::GhostNet(act)) => match act {
                ghost_net::Act::Warning { .. } | ghost_net::Act::Whirling { shows: true, .. } => {
                    Some(Warning::Outermost)
                }
                ghost_net::Act::Luring { .. } | ghost_net::Act::Shutting => Some(Warning::Limbs),
                _ => None,
            },
            Mood::Fighting(Act::Eagle(eagle::Act::Warning { .. } | eagle::Act::Aiming { .. })) => {
                self.named(eagle::BONE).next().map(Warning::Part)
            }
            Mood::Fighting(Act::Ullikummi(ullikummi::Act::Warning { .. })) => Some(Warning::Limbs),
            Mood::Fighting(Act::Humbaba(humbaba::Act::Warning { .. })) => {
                self.named(humbaba::MOUTH).next().map(Warning::Part)
            }
            Mood::Fighting(Act::Bakunawa(bakunawa::Act::Warning { .. })) => {
                self.named(bakunawa::THROAT).next().map(Warning::Part)
            }
            Mood::Fighting(Act::Sampo(sampo::Act::Changing { stone, .. })) => {
                self.named(sampo::STONES[stone]).next().map(Warning::Part)
            }
            _ => None,
        }
    }

    /// Whether it is rushing at the player.
    pub(crate) fn is_striking(&self) -> bool {
        use {ammout::Act::Charging, carcinos::Act::Striking, eagle::Act::Pecking};
        matches!(
            self.mood,
            Mood::Fighting(Act::Carcinos(Striking { .. }) | Act::Ammout(Charging { .. }) | Act::Eagle(Pecking { .. }))
        )
    }

    /// Whether it beats its wings.
    pub(crate) fn is_beating(&self) -> bool {
        matches!(self.mood, Mood::Fighting(Act::Eagle(eagle::Act::Beating { .. })))
    }

    /// Whether it cannot do anything for a while.
    pub fn is_stunned(&self) -> bool {
        matches!(self.mood, Mood::Fighting(Act::Ammout(ammout::Act::Stunned { .. })))
    }

    pub fn is_beaten(&self) -> bool {
        self.mood == Mood::Beaten
    }

    /// How far it is in waking up at `tick`, from 0 to 1, if it is.
    pub fn waking(&self, tick: u64) -> Option<f32> {
        let Mood::Waking { from, until } = self.mood else { return None };
        Some((tick.saturating_sub(from) as f32 / (until - from) as f32).min(1.0))
    }

    /// Whether it fears nothing for now, at `tick`: Nian, once it is used to red.
    pub fn is_used_to_it(&self, tick: u64) -> bool {
        match (self.kind, self.mood) {
            (BossKind::Kit(recipe), Mood::Fighting(Act::Kit(play))) => kit::is_used_to_it(recipe, &play, tick),
            _ => false,
        }
    }

    /// Whether nobody met it yet, or came back.
    pub fn is_asleep(&self) -> bool {
        self.mood == Mood::Asleep
    }

    /// Whether the fight is on.
    pub fn is_awake(&self) -> bool {
        matches!(self.mood, Mood::Fighting(_))
    }

    /// All its parts, by number among the structures.
    pub fn every_part(&self) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().map(|p| p.number)
    }

    /// Whether this one only stands beside it: what fell or grew there.
    pub fn is_beside(&self, i: usize) -> bool {
        self.parts.iter().any(|p| p.number == i && p.beside)
    }

    /// Its parts of this role, by number among the structures.
    pub fn parts(&self, role: Role) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.role == role).map(|p| p.number)
    }

    /// Whether its bodies follow one another, the last one the first to break.
    pub fn is_chain(&self) -> bool {
        matches!(self.kind, BossKind::Kit(recipe) if recipe.chain)
    }

    /// Whether its parts only break in their order.
    pub fn breaks_in_order(&self) -> bool {
        matches!(self.kind, BossKind::Kit(recipe) if recipe.one_by_one)
    }

    /// Whether it has necks that grow back: only what they grow from counts.
    pub fn has_necks(&self) -> bool {
        matches!(self.kind, BossKind::Kit(recipe) if recipe.necks)
    }

    /// What tells how far the fight is: all it has to lose, but for what comes and goes.
    pub fn that_count(&self) -> impl Iterator<Item = usize> + '_ {
        let cores = self.has_necks() || matches!(self.kind, BossKind::Kit(recipe) if recipe.only_cores);
        self.to_break().filter(move |&i| !cores || self.parts(Role::Core).any(|c| c == i))
    }

    /// Whether what breaks of it sends out its color, as enemies do.
    pub(crate) fn bursts(&self) -> bool {
        matches!(self.kind, BossKind::Kit(recipe) if recipe.bursts)
    }

    /// What has to be broken to beat it: its limbs, then its core.
    pub fn to_break(&self) -> impl Iterator<Item = usize> + '_ {
        // What is not there is not to be broken.
        let there = move |p: &&Part| !self.has_false_ones() || p.body == 0;
        let of = move |role: Role| self.parts.iter().filter(there).filter(move |p| p.role == role).map(|p| p.number);
        of(Role::Limb).chain(of(Role::Core))
    }

    /// Its parts of this name, by number among the structures.
    pub(crate) fn named(&self, name: &'static str) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.name == name).map(|p| p.number)
    }

    /// What falls with this limb, by number among the structures.
    pub(crate) fn hanging_on(&self, limb: &'static str) -> impl Iterator<Item = usize> + '_ {
        self.parts.iter().filter(move |p| p.hangs_on == Some(limb)).map(|p| p.number)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Those with two limbs, a core and a plate.
    const KINDS: [BossKind; 3] = [BossKind::Carcinos, BossKind::Bonnacon, BossKind::Ammout];

    #[test]
    fn a_boss_is_cut_into_two_limbs_a_core_a_plate_and_its_armor() {
        let sides = [Side::Bottom, Side::Top, Side::Left, Side::Right];
        for (kind, facing) in KINDS.into_iter().flat_map(|k| sides.map(|s| (k, s))) {
            let parts = kind.parts((10, 20), facing);
            let count = |role| parts.iter().filter(|p| p.role == role).count();
            assert_eq!((count(Role::Limb), count(Role::Core), count(Role::Plate)), (2, 1, 1), "{kind:?}, {facing:?}");
            // As many cells as the drawing, all in its box, none twice.
            let mut cells: Vec<_> = parts.iter().flat_map(|p| p.structure.cells()).collect();
            let drawn = kind.rows().concat().chars().filter(|&c| c != '.').count();
            assert_eq!(cells.len(), drawn);
            cells.sort_unstable();
            cells.dedup();
            assert_eq!(cells.len(), drawn, "cells in two parts");
            let (w, h) = kind.size(facing);
            assert!(cells.iter().all(|&(x, y)| (10..10 + w).contains(&x) && (20..20 + h).contains(&y)));
        }
    }

    #[test]
    fn the_eagle_is_a_body_four_groups_of_feathers_and_its_bones() {
        let parts = BossKind::Eagle.parts((0, 0), Side::Bottom);
        let count = |name| parts.iter().filter(|p| p.name == name).count();
        let names = ["body", eagle::BONE, eagle::TIPS[0], eagle::TIPS[1], eagle::ARMS[0], eagle::ARMS[1]];
        assert_eq!((names.map(count), parts.len()), ([1; 6], 6));
    }

    #[test]
    fn the_sampo_is_three_millstones_on_their_roots() {
        let parts = BossKind::Sampo.parts((0, 0), Side::Bottom);
        let colors = sampo::STONES.map(|s| parts.iter().find(|p| p.name == s).and_then(|p| p.structure.color()));
        assert_eq!(colors, crate::tuning::SHOT_LEVELS.map(Some));
        assert_eq!(parts.iter().filter(|p| p.role == Role::Core).count(), 3);
    }

    #[test]
    fn all_of_the_station_but_its_heart_falls_with_its_sensors() {
        let parts = BossKind::GreatEar.parts((0, 0), Side::Bottom);
        let colors = great_ear::SENSORS.map(|s| parts.iter().find(|p| p.name == s).and_then(|p| p.structure.color()));
        assert_eq!(colors, crate::tuning::SHOT_LEVELS.map(Some));
        for p in parts.iter().filter(|p| p.role == Role::Armor) {
            assert!(p.hangs_on.is_some(), "{} stays in the air", p.name);
        }
        assert_eq!(parts.iter().filter(|p| p.role == Role::Core).count(), 1);
    }

    #[test]
    fn what_hangs_on_a_limb_hangs_on_one_that_exists() {
        for kind in BossKind::ALL {
            let parts = kind.parts((100, 100), Side::Bottom);
            for limb in parts.iter().filter_map(|p| p.hangs_on) {
                assert!(parts.iter().any(|p| p.role == Role::Limb && p.name == limb), "{kind:?}: no {limb}");
            }
        }
    }

    #[test]
    fn the_net_is_a_bag_two_wings_and_their_six_floats() {
        let kind = BossKind::GhostNet;
        assert_eq!(kind.size(Side::Bottom), ghost_net::SIZE);
        for facing in [Side::Bottom, Side::Top, Side::Left, Side::Right] {
            let parts = kind.parts((0, 0), facing);
            let count = |name| parts.iter().filter(|p| p.name == name).count();
            let names = ["bag", "left wing", "right wing", "left floats", "right floats"];
            assert_eq!(names.map(count), [1, 1, 1, 3, 3], "{facing:?}");
            // Whatever cell it is, it comes back to its place in the drawing.
            for (x, y) in parts.iter().flat_map(|p| p.structure.cells()) {
                let there = drawn((x, y), ghost_net::SIZE, facing);
                assert_eq!(turned(there, ghost_net::SIZE, facing), (x, y));
            }
        }
        // Its wings torn off, what is left holds together.
        let left: Vec<_> = kind.parts((0, 0), Side::Bottom).into_iter().collect();
        let left = left.iter().filter(|p| p.role != Role::Limb && p.hangs_on.is_none());
        let mut cells: std::collections::BTreeSet<_> = left.flat_map(|p| p.structure.cells()).collect();
        let mut todo = vec![*cells.iter().next().unwrap()];
        while let Some((x, y)) = todo.pop() {
            if cells.remove(&(x, y)) {
                todo.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
            }
        }
        assert!(cells.is_empty(), "left in the air: {cells:?}");
    }

    #[test]
    fn the_core_is_shut_in_until_the_plate_falls() {
        // From the outside, no way to a cell next to the core, armor and
        // plate standing, even with its limbs broken; there is one without
        // the plate.
        for (kind, (plate, open)) in KINDS.into_iter().flat_map(|k| [(true, false), (false, true)].map(|p| (k, p))) {
            let parts = kind.parts((1, 1), Side::Bottom);
            let (w, h) = kind.size(Side::Bottom);
            let (w, h) = (w + 2, h + 2);
            let mut wall = vec![false; w * h];
            let gone = |p: &Cut| p.role == Role::Limb || p.hangs_on.is_some() || (p.role == Role::Plate && !plate);
            let standing = parts.iter().filter(|p| !gone(p));
            standing.flat_map(|p| p.structure.cells()).for_each(|(x, y)| wall[y * w + x] = true);
            let core: Vec<_> = parts.iter().find(|p| p.role == Role::Core).unwrap().structure.cells().collect();
            let mut seen = vec![false; w * h];
            let mut todo = vec![(0usize, 0usize)];
            let mut reached = false;
            while let Some((x, y)) = todo.pop() {
                if seen[y * w + x] {
                    continue;
                }
                seen[y * w + x] = true;
                for (nx, ny) in [(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))] {
                    if nx < w && ny < h {
                        reached |= core.contains(&(nx, ny));
                        if !wall[ny * w + nx] {
                            todo.push((nx, ny));
                        }
                    }
                }
            }
            assert_eq!(reached, open, "{kind:?}, with the plate: {plate}");
        }
    }

    #[test]
    fn a_boss_turns_without_changing_hands() {
        // Seen from behind it, the claw listed first is always on the same
        // side.
        let hand = |facing| {
            let parts = BossKind::Carcinos.parts((200, 200), facing);
            let claws: Vec<_> = parts.iter().filter(|p| p.role == Role::Limb).map(|p| p.structure.center()).collect();
            let (dx, dy) = (claws[0].0 - claws[1].0, claws[0].1 - claws[1].1);
            let (out_x, out_y) = crate::structure::outward(facing);
            (dx * out_y - dy * out_x).signum()
        };
        let hands = [Side::Bottom, Side::Top, Side::Left, Side::Right].map(hand);
        assert!(hands.iter().all(|&h| h == hands[0]), "{hands:?}");
    }

    #[test]
    fn only_the_head_and_the_moons_of_bakunawa_stay_once_its_body_falls() {
        for p in BossKind::Bakunawa.parts((0, 0), Side::Bottom).iter().filter(|p| p.role == Role::Armor) {
            let stays =
                [bakunawa::HEAD, bakunawa::LAST_MOON].contains(&p.name) || bakunawa::FULL_MOON.contains(&p.name);
            assert!(stays, "{} stays in the air", p.name);
        }
    }

    #[test]
    fn no_part_of_bakunawa_is_lost_however_it_is_turned() {
        for side in [Side::Top, Side::Bottom, Side::Left, Side::Right] {
            let cuts = BossKind::Bakunawa.parts((20, 20), side);
            let moon = cuts.iter().find(|p| p.name == bakunawa::LAST_MOON).unwrap().structure.center();
            let of_it = |p: &&drawing::Cut| p.name != bakunawa::LAST_MOON && !bakunawa::FULL_MOON.contains(&p.name);
            let parts: Vec<_> = cuts.iter().filter(of_it).map(|p| p.structure.clone()).collect();
            let sizes =
                |parts: &[crate::structure::Structure]| parts.iter().map(|p| p.cells().count()).collect::<Vec<_>>();
            let drawn = sizes(&parts);
            for pose in 0..drawing::POSES {
                for (now, then) in sizes(&drawing::turned_by(&parts, moon, pose)).iter().zip(&drawn) {
                    assert!(now.abs_diff(*then) <= 4 + then / 40, "{side:?}, {pose}: {now} cells for {then}");
                }
            }
        }
    }
}
