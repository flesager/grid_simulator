// SPDX-License-Identifier: GPL-3.0-or-later
//! The kit: a boss told as data. Its fight is a few stages, each a list of steps
//! gone through over and over: how long, how it moves, what it does and when, what
//! of it waves can hurt meanwhile. What no other boss does is a rule of its own, a
//! function beside its table. `arena::bosses::kit` plays it; each boss is a file
//! here.

use super::drawing::Blueprint;
use crate::arena::{
    Arena, BellLook, Dust, Events, GardenSight, Gust, HEADS, KiteAct, NeckAct, Run, SandState, Shape, SilenceSight,
    Talk, WhirlOfSand,
};
use crate::footprint::Side;

mod ankou;
mod ant_lion;
mod arachne;
mod aurora_fox;
mod ball_lightning;
mod bat;
mod birdcage;
mod blasted_oak;
mod boitata;
mod bowerbird;
mod candle;
mod carousel;
mod chameleon;
mod charybdis;
mod chord;
mod claw_machine;
mod colossi;
mod cracked_bell;
mod dahu;
mod debris_ring;
mod diogenes;
mod dodgems;
mod door;
mod dung_beetle;
mod fallen_tree;
mod firefly;
mod gates_of_ys;
pub(crate) mod geyser;
mod giant;
mod glass_tear;
mod glassblower;
mod hermit_crab;
mod hidebehind;
mod hive;
mod hourglass;
mod huldra;
mod hut;
pub(crate) mod hydra;
mod kelpie;
pub(crate) mod kite;
mod knife_thrower;
mod kraken;
mod leshy;
mod leyden_jar;
mod log_driver;
mod looking_glass;
mod love_tester;
mod magic_lantern;
mod magnetic_mountain;
mod magpie;
mod mirage;
mod mosquito;
mod moth;
pub(crate) mod murmuration;
mod naglfar;
mod narcissus;
mod nian;
mod night_train;
pub(crate) mod organ;
mod other_echo;
mod phonograph;
mod photographer;
mod pied_piper;
mod raiju;
mod rat_king;
mod scorpion;
mod sea_urchin;
mod shadow_hands;
mod ship_of_theseus;
mod shooting_gallery;
mod silence;
mod simoom;
mod snow_queen;
mod snowman;
mod sphinx;
mod star_nosed_mole;
mod storm_cloud;
mod strangler_fig;
mod talos;
mod teakettle;
mod telegraph;
mod two_dyers;
mod vertumnus;
mod washing_machine;
mod weather_house;
mod weathercock;
mod wild_hunt;
mod wolf_in_sheeps_clothing;
mod wolves;
mod world_serpent;

use ankou::ANKOU;
use ant_lion::ANT_LION;
use arachne::ARACHNE;
use aurora_fox::AURORA_FOX;
use ball_lightning::BALL_LIGHTNING;
use bat::BAT;
use birdcage::BIRDCAGE;
use blasted_oak::BLASTED_OAK;
use boitata::BOITATA;
use bowerbird::BOWERBIRD;
use candle::CANDLE;
use carousel::CAROUSEL;
use chameleon::CHAMELEON;
use charybdis::CHARYBDIS;
use chord::CHORD;
use claw_machine::CLAW_MACHINE;
use colossi::COLOSSI;
use cracked_bell::CRACKED_BELL;
use dahu::DAHU;
pub(crate) use dahu::HOLES as HOLES_OF_MARMOTS;
use debris_ring::DEBRIS_RING;
use diogenes::DIOGENES;
use dodgems::DODGEMS;
use door::DOOR;
use dung_beetle::DUNG_BEETLE;
use fallen_tree::FALLEN_TREE;
use firefly::FIREFLY;
use gates_of_ys::GATES_OF_YS;
use geyser::GEYSER;
use giant::GIANT;
use glass_tear::GLASS_TEAR;
use glassblower::GLASSBLOWER;
use hermit_crab::HERMIT_CRAB;
use hidebehind::HIDEBEHIND;
use hive::HIVE;
use hourglass::HOURGLASS;
use huldra::HULDRA;
use hut::HUT;
use hydra::HYDRA;
use kelpie::KELPIE;
use kite::KITE;
use knife_thrower::KNIFE_THROWER;
use kraken::KRAKEN;
use leshy::LESHY;
use leyden_jar::LEYDEN_JAR;
use log_driver::LOG_DRIVER;
use looking_glass::LOOKING_GLASS;
use love_tester::LOVE_TESTER;
use magic_lantern::MAGIC_LANTERN;
use magnetic_mountain::MAGNETIC_MOUNTAIN;
use magpie::MAGPIE;
use mirage::MIRAGE;
use mosquito::MOSQUITO;
use moth::MOTH;
use murmuration::MURMURATION;
use naglfar::NAGLFAR;
use narcissus::NARCISSUS;
use nian::NIAN;
pub(crate) use nian::is_used_to_it;
use night_train::NIGHT_TRAIN;
use organ::ORGAN;
use other_echo::OTHER_ECHO;
use phonograph::PHONOGRAPH;
use photographer::PHOTOGRAPHER;
pub(crate) use photographer::frame as frame_of_a_picture;
use pied_piper::PIED_PIPER;
use raiju::RAIJU;
use rat_king::RAT_KING;
use scorpion::SCORPION;
use sea_urchin::SEA_URCHIN;
use shadow_hands::SHADOW_HANDS;
use ship_of_theseus::SHIP_OF_THESEUS;
use shooting_gallery::SHOOTING_GALLERY;
use silence::SILENCE;
use simoom::SIMOOM;
use snow_queen::SNOW_QUEEN;
use snowman::SNOWMAN;
use sphinx::SPHINX;
#[cfg(test)]
pub(crate) use sphinx::answer as answer_of_the_sphinx;
pub(crate) use star_nosed_mole::HOLES as HOLES_OF_THE_MOLE;
use star_nosed_mole::STAR_NOSED_MOLE;
use storm_cloud::STORM_CLOUD;
use strangler_fig::STRANGLER_FIG;
use talos::TALOS;
use teakettle::TEAKETTLE;
use telegraph::TELEGRAPH;
use two_dyers::TWO_DYERS;
use vertumnus::VERTUMNUS;
use washing_machine::WASHING_MACHINE;
use weather_house::WEATHER_HOUSE;
use weathercock::WEATHERCOCK;
use wild_hunt::WILD_HUNT;
use wolf_in_sheeps_clothing::WOLF_IN_SHEEPS_CLOTHING;
use wolves::WOLVES;
use world_serpent::WORLD_SERPENT;

/// All of them, in the order they are met, and the level each one ends.
pub(crate) const KIT: [(u32, &Recipe); 90] = [
    (1, &CRACKED_BELL),
    (3, &WEATHERCOCK),
    (5, &NIGHT_TRAIN),
    (7, &MOTH),
    (9, &HYDRA),
    (11, &CLAW_MACHINE),
    (13, &NIAN),
    (15, &TALOS),
    (17, &MURMURATION),
    (19, &HUT),
    (21, &BIRDCAGE),
    (22, &KELPIE),
    (23, &SEA_URCHIN),
    (24, &KITE),
    (25, &ORGAN),
    (26, &GEYSER),
    (27, &CHARYBDIS),
    (28, &HIDEBEHIND),
    (29, &ARACHNE),
    (30, &ANKOU),
    (31, &WOLVES),
    (32, &RAT_KING),
    (33, &NAGLFAR),
    (34, &AURORA_FOX),
    (35, &WORLD_SERPENT),
    (36, &MAGNETIC_MOUNTAIN),
    (37, &SNOWMAN),
    (38, &GIANT),
    (39, &HERMIT_CRAB),
    (40, &SNOW_QUEEN),
    (41, &ANT_LION),
    (42, &SCORPION),
    (43, &GLASS_TEAR),
    (44, &MAGIC_LANTERN),
    (45, &COLOSSI),
    (46, &DUNG_BEETLE),
    (47, &HOURGLASS),
    (48, &MIRAGE),
    (49, &SIMOOM),
    (50, &GLASSBLOWER),
    (51, &BLASTED_OAK),
    (52, &RAIJU),
    (53, &TELEGRAPH),
    (54, &BALL_LIGHTNING),
    (55, &KRAKEN),
    (56, &WEATHER_HOUSE),
    (57, &WILD_HUNT),
    (58, &LEYDEN_JAR),
    (59, &GATES_OF_YS),
    (60, &STORM_CLOUD),
    (61, &SHOOTING_GALLERY),
    (62, &DODGEMS),
    (63, &PHONOGRAPH),
    (64, &SHADOW_HANDS),
    (65, &LOOKING_GLASS),
    (66, &LOVE_TESTER),
    (67, &KNIFE_THROWER),
    (68, &PHOTOGRAPHER),
    (69, &CAROUSEL),
    (70, &NARCISSUS),
    (71, &FALLEN_TREE),
    (72, &HULDRA),
    (73, &DIOGENES),
    (74, &BAT),
    (75, &LESHY),
    (76, &DAHU),
    (77, &STAR_NOSED_MOLE),
    (78, &FIREFLY),
    (79, &LOG_DRIVER),
    (80, &BOITATA),
    (81, &CHAMELEON),
    (82, &WOLF_IN_SHEEPS_CLOTHING),
    (83, &BOWERBIRD),
    (84, &STRANGLER_FIG),
    (85, &TWO_DYERS),
    (86, &TEAKETTLE),
    (87, &HIVE),
    (88, &PIED_PIPER),
    (89, &MAGPIE),
    (90, &VERTUMNUS),
    (91, &WASHING_MACHINE),
    (92, &SPHINX),
    (93, &DEBRIS_RING),
    (94, &CANDLE),
    (95, &SHIP_OF_THESEUS),
    (96, &MOSQUITO),
    (97, &DOOR),
    (98, &CHORD),
    (99, &OTHER_ECHO),
    (100, &SILENCE),
];

/// A boss of the kit.
pub struct Recipe {
    /// Its name, as the player reads it: no two have the same.
    pub(crate) name: &'static str,
    /// Who it is, in a few words.
    pub(crate) epithet: &'static str,
    pub(super) blueprint: fn() -> Blueprint,
    /// Another drawing of the same parts, in the same order, that its rule changes it into:
    /// only its blueprint and the way it is drawn count.
    pub(crate) second: Option<&'static Recipe>,
    /// Further drawings of its bodies, one after the other: whose each is, and what it is; the same
    /// parts of that body, in the same order.
    pub(crate) poses: &'static [(usize, &'static Recipe)],
    /// The drawing its medal is cut from, for one whose bodies are drawn side by side.
    pub(crate) medal: Option<&'static str>,
    /// From the first to the last: it is in the first that asks for no more
    /// colored parts than it has left.
    pub(crate) stages: &'static [Stage],
    /// Steps only its own rule leads to (see `ASIDE`); the first of its stage comes
    /// after.
    pub(crate) aside: &'static [Step],
    /// Whether its steps aside go on to their end, whatever breaks meanwhile: what one opened stays
    /// open. Else a part that breaks brings the next stage at once.
    pub(crate) keeps_aside: bool,
    /// How much more its parts take in its first step aside, where its trick leads: it is helpless there.
    pub(crate) helpless: f32,
    /// Whether it goes on from where it was after a step aside, instead of from its first step: for
    /// one that is led aside so often that it would never get to its last ones.
    pub(crate) goes_on: bool,
    /// Whether it runs away in the end instead of breaking.
    pub(crate) flees: bool,
    /// Whether its bodies follow one another: only the last of them can be hurt.
    pub(crate) chain: bool,
    /// Whether each part that breaks sends out its color, and wears those beside it.
    pub(crate) bursts: bool,
    /// Whether it has necks that grow back, its trunk against the wall: the stages only
    /// count what they grow from, shut while one stands there.
    pub(crate) necks: bool,
    /// The way it faces as it is drawn, wherever one comes in from, for one that would lie on
    /// its side: else it faces the way in.
    pub(crate) drawn: Option<Side>,
    /// How far behind the middle of its room it is at first, in cells, as far as that goes.
    pub(crate) back: f32,
    /// Whether its first body is by the wall opposite to the way in at first, wherever it is drawn.
    pub(crate) far_side: bool,
    /// Whether it lies along the longer wall of its room, not by the way in.
    pub(crate) along_a_wall: bool,
    /// Its parts that show they are about to act, one by one, and are only bare a while after,
    /// in the order of `Play::acts`.
    pub(crate) in_turn: &'static [&'static str],
    /// Whether its limbs are only bare one after the other, in the order they are told.
    pub(crate) one_by_one: bool,
    /// Whether only its cores tell how far the fight is: all else comes and goes.
    pub(crate) only_cores: bool,
    /// Whether it swims under the ice most of the time: it changes its ways without coming up.
    pub(crate) swims: bool,
    /// Whether it goes under the sand when it leaves the ground.
    pub(crate) digs: bool,
    /// Whether it goes up into the cloud when it leaves the ground: only its glow shows.
    pub(crate) climbs: bool,
    /// Whether it never comes down: it changes its ways up there.
    pub(crate) stays_aloft: bool,
    /// Whether all its bodies but the first are not there: only seen.
    pub(crate) false_ones: bool,
    /// Whether time stands still in its first step aside: what flies hangs in the air.
    pub(crate) stills: bool,
    /// Whether it flies on a line.
    pub(crate) line: bool,
    /// What its room is like.
    pub(crate) room: RoomOf,
    /// What there is of it besides its bodies.
    pub(crate) besides: Option<fn(&Play, u64) -> Besides>,
    /// What it does besides, every tick.
    pub(crate) rule: Option<Rule>,
}

/// What the room of a boss of the kit is like.
pub(crate) struct RoomOf {
    /// Larger than the others.
    pub(crate) larger: bool,
    /// Whether three lamps stand in it, one for each color.
    pub(crate) lamps: bool,
    /// Whether masts stand in it, that it hides behind, and mirrors hang on its long walls.
    pub(crate) masts: bool,
    /// Whether a net hangs over it, that it walks on.
    pub(crate) net: bool,
    /// The colors of the light that goes with the boss in it, one after the other: none if there
    /// is no such light.
    pub(crate) light: &'static [f32],
    /// Whether there are pools at both ends, that it carries people off to.
    pub(crate) pools: bool,
    /// Its water, that freezes.
    pub(crate) waters: &'static [Pool],
    /// Its sand.
    pub(crate) sands: &'static [Bed],
    /// What is laid in it: gutters, posts, trunks, a brook.
    pub(crate) laid: &'static [Strip],
    /// Whether the lamps of the fair burn in it: somebody does again what one did.
    pub(crate) fair: bool,
    /// A round pool in the middle, this wide from there: ships go round it, waves over it.
    pub(crate) hole: Option<f32>,
    /// A round hill in the middle, this wide from there: nothing goes through.
    pub(crate) hill: Option<f32>,
    /// A great glass across it, one's image beyond: so far from the middle, for a boss that faces down.
    pub(crate) glass: Option<f32>,
    /// Steps for no door, that stop what turns in it: their middles, in cells from that of the room.
    pub(crate) brakes: &'static [(f32, f32)],
    /// Whether plates on its walls make violet out of red.
    pub(crate) plates: bool,
    /// Heaps of snow in it, in blocks from its middle.
    pub(crate) heaps: &'static [(f32, f32)],
    /// Whether the way in, once it fights, is no shelter: who stays there is drawn in.
    pub(crate) clears_the_door: bool,
}

/// Some sand in the room of a boss: as wide as such water, what it is dyed with, how it is at first.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bed {
    pub(crate) area: Pool,
    pub(crate) dust: Dust,
    pub(crate) state: SandState,
}

/// Some blocks of what is laid in the room of a boss, or something that stands there:
/// from this corner to that one, in blocks from the middle of the room.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Strip {
    pub(crate) from: (i32, i32),
    pub(crate) to: (i32, i32),
    pub(crate) laid: Laid,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Laid {
    Dry,
    Wet,
    Wire,
    Earth,
    Rod,
    /// A post, that nothing goes through.
    Post,
    /// A horn of this color.
    Horn(f32),
    /// What is only there when it is called: a trunk, a log over the water.
    Trunk,
    Log,
    /// Running water, that stops ships.
    Brook,
    /// The hook of a lantern, in the middle of it.
    Hook,
    /// Leaves of the garden of this color, that learn or not; a tub.
    Loose(f32),
    Clipped(f32),
    Tub(f32),
    /// A well of violet, in the middle of it.
    Well,
    /// The dark of the Silence, from wall to wall: a hush for each quarter of the room.
    Dark,
}

pub(crate) const fn strip(laid: Laid, from: (i32, i32), to: (i32, i32)) -> Strip {
    Strip { from, to, laid }
}

/// Some water in the room of a boss, in blocks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pool {
    /// Its middle, from the middle of the room, and how far it goes from there across and down.
    pub(crate) at: (f32, f32),
    pub(crate) half: (f32, f32),
    pub(crate) is_round: bool,
    /// Whether it is ice at first.
    pub(crate) frozen: bool,
    /// How much of it, from its middle, is dry land: the share of its width.
    pub(crate) isle: f32,
    /// The ways from its middle that are ice at first, in radians: bridges.
    pub(crate) bridges: &'static [f32],
    /// A round isle in it: its middle, from that of the room, and how far it goes.
    pub(crate) dry: Option<((f32, f32), f32)>,
}

/// Open water, all of it: what a pool does not say is as here.
pub(crate) const POOL: Pool =
    Pool { at: (0.0, 0.0), half: (1.0, 1.0), is_round: true, frozen: false, isle: 0.0, bridges: &[], dry: None };
/// How far on each side of its middle a bridge goes, in blocks.
const BRIDGE: f32 = 2.5;

impl Pool {
    /// Whether a point, from the middle of the room, is in it, and then whether it is ice at first.
    pub(crate) fn holds(&self, (x, y): (f32, f32)) -> Option<bool> {
        if self.dry.is_some_and(|(at, far)| (x - at.0).hypot(y - at.1) < far) {
            return None;
        }
        let (dx, dy) = (x - self.at.0, y - self.at.1);
        let (x, y) = (dx.abs() / self.half.0, dy.abs() / self.half.1);
        let far = if self.is_round { x.hypot(y) } else { x.max(y) };
        let on = |way: &f32| {
            let (sin, cos) = way.sin_cos();
            dx * cos + dy * sin > 0.0 && (dy * cos - dx * sin).abs() < BRIDGE
        };
        (self.isle..1.0).contains(&far).then(|| self.frozen || self.bridges.iter().any(on))
    }
}

/// As those of the first bosses were.
pub(crate) const ROOM: RoomOf = RoomOf {
    larger: false,
    lamps: false,
    masts: false,
    net: false,
    light: &[],
    pools: false,
    waters: &[],
    sands: &[],
    laid: &[],
    fair: false,
    brakes: &[],
    plates: false,
    glass: None,
    hole: None,
    hill: None,
    heaps: &[],
    clears_the_door: false,
};
/// As those of the bosses past level 20 are.
pub(crate) const NO_SHELTER: RoomOf = RoomOf { clears_the_door: true, ..ROOM };

/// With nothing of its own: what a recipe does not say is as here.
pub(crate) const PLAIN: Recipe = Recipe {
    name: "",
    epithet: "",
    blueprint: || unreachable!("every boss has a drawing"),
    second: None,
    poses: &[],
    medal: None,
    stages: &[],
    aside: &[],
    keeps_aside: false,
    helpless: 1.0,
    goes_on: false,
    flees: false,
    chain: false,
    bursts: false,
    necks: false,
    drawn: None,
    back: 0.0,
    far_side: false,
    along_a_wall: false,
    in_turn: &[],
    one_by_one: false,
    only_cores: false,
    swims: false,
    digs: false,
    climbs: false,
    stays_aloft: false,
    false_ones: false,
    stills: false,
    line: false,
    room: ROOM,
    besides: None,
    rule: None,
};

/// How long a part that acts in turn shows it (0.9 s), and is bare after (3 s).
pub(crate) const GLOWS: u64 = 162;
pub(crate) const BARE: u64 = 540;

/// The number of the first of the steps aside.
pub(crate) const ASIDE: usize = 100;

/// A rule of its own: it may write in `Play::notes`, and lead to a step aside.
pub(crate) type Rule = fn(&mut Arena, &mut Play, u64, &mut Events);

/// A part of the fight.
pub(crate) struct Stage {
    /// It lasts while at least so many of its colored parts stand.
    pub(crate) standing: usize,
    /// How much faster than told its steps go.
    pub(crate) pace: f32,
    pub(crate) steps: &'static [Step],
}

/// What it does for a while.
pub(crate) struct Step {
    /// In ticks, at a pace of 1.
    pub(crate) lasts: u64,
    pub(crate) moves: Move,
    pub(crate) does: &'static [Timed],
    /// The parts waves can hurt meanwhile, by name.
    pub(crate) open: &'static [&'static str],
    /// Whether it shows that it is about to act.
    pub(crate) warns: bool,
    /// Whether a rule of its own may cut it short: on its feet, free to do something
    /// else.
    pub(crate) yields: bool,
}

/// What there is of a boss besides its bodies, for who draws it and for who asks: each recipe tells
/// it from its own play.
#[derive(Clone, Debug)]
pub(crate) enum Besides {
    /// How much its bodies show, from 0 to 1.
    Shows(f32),
    /// Its ball is of glass: how much it still glows, from 0 to 1.
    Ball {
        glass: Option<f32>,
    },
    /// The heap its sting is stuck in: how much heat it took, from 0 to 1, and whether it is glass.
    Heap(Option<(f32, bool)>),
    /// For how long a crack has run up the tail of each of its heads, in ticks.
    Cracks([Option<u64>; HEADS]),
    Whirl {
        whirl: WhirlOfSand,
        gust: Option<Gust>,
    },
    /// The side its roots drink on, -1 on the left or 1, and for how much of that time.
    Roots(Option<(f32, f32)>),
    /// The messages under way, from the middle of the room, and whether each burns back; the line
    /// about to carry one, by how far beside the middle it is; whether the key is down.
    Line {
        messages: [Option<((f32, f32), bool)>; 2],
        lit: Option<f32>,
        key_down: bool,
    },
    /// The arc about to be between two of its bodies: how near it is, from 0 to 1.
    Arc(Option<(usize, usize, f32)>),
    /// How far out he is, from 0 to 1, or she, below 0; the side a bird flies down, -1 or 1, and
    /// how far from the wall, if it does.
    Beam(f32, Option<(f32, f32)>),
    /// The end of a chain it drags, on the map, and whether it holds it up.
    Chain {
        end: (f32, f32),
        is_up: bool,
    },
    /// For each of three gates, how near it is to open, from 0 to 1, and 2 once it is.
    Tide([f32; 3]),
    /// The clear eye in the dark: where it is, how far one sees in it, and for how much of the time
    /// one may one has been out of it, from 0 to 1.
    Eye(Option<((f32, f32), f32, f32)>),
    /// The road one is safe on: from where to where it goes, from the middle of the room, and how
    /// near they are, from 0 to 1, or 2 once they come; how far along the first are then, and the last.
    Road(Option<RoadToBe>),
    /// The knives that stand in the floor.
    Knives([Option<(f32, f32)>; 7]),
    /// Whether it follows the ship with its frame.
    Frame(bool),
    /// How far its floor turned, in radians.
    Disc(f32),
    /// Whether his tears are in his pool; whether his image is still there; and, once that got up,
    /// whether it lowers its mirror.
    Pool {
        weeps: bool,
        image: bool,
        lowers: bool,
    },
    /// Whether nobody called it for long, and it is not there; where it would be, and the way its front is.
    Hush {
        gone: bool,
        at: (f32, f32),
        front: f32,
    },
    /// Its signal, while it asks: how many times, how many it made so far, how many came back, and whether
    /// its lamp is lit now.
    Signal(Option<(u32, u32, u32, bool)>),
    /// The way its pine falls, how far down that is, from 0 to 1, none if it stands, and whether anybody
    /// heard it.
    Pine {
        way: f32,
        falls: Option<f32>,
        heard: bool,
    },
    /// Its cries under way: where from, and how far each got.
    Cries([Option<((f32, f32), f32)>; 2]),
    /// Where it digs, if it is under the ground, and whether it just bumped into something.
    Ridge {
        at: Option<(f32, f32)>,
        bumped: bool,
    },
    /// Where the last pine it threw lies, if it still does.
    PineOnTheGround(Option<(f32, f32)>),
    /// The dark it carries before it: where, and how far.
    Dark {
        at: (f32, f32),
        far: f32,
    },
    /// How near those who live in the walls are to throw something, from 0 to 1, if they were called.
    Marmots(Option<f32>),
    /// What one sees of a boss of the garden besides its bodies, on the map, if there is something.
    Garden(Option<GardenSight>),
    /// Of one of the country of the Silence.
    Silence(Option<SilenceSight>),
    /// The bell over it, wherever it is, and the one over the ship.
    Bells {
        his: Option<BellLook>,
        yours: Option<BellLook>,
    },
}

/// A road, told so.
type RoadToBe = ((f32, f32), (f32, f32), f32, Option<(f32, f32)>);

/// Something done so many ticks after the step began, then again every so many
/// ticks until it ends, or once (0).
pub(crate) struct Timed {
    pub(crate) at: u64,
    pub(crate) every: u64,
    pub(crate) does: Do,
}

impl Timed {
    /// As the step begins, once.
    pub(crate) const fn first(does: Do) -> Self {
        Self { at: 0, every: 0, does }
    }

    pub(crate) fn is_due(&self, since: u64) -> bool {
        since == self.at || (self.every > 0 && since > self.at && (since - self.at).is_multiple_of(self.every))
    }
}

/// How it moves during a step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Move {
    Still,
    /// To the other end of its room along the long way, slow at both ends, in the
    /// time the step lasts: it stops so many cells before the wall. The next time,
    /// back.
    Swing {
        margin: f32,
    },
    /// Off the ground, its shadow slides over the player, or where they will be in
    /// so many ticks, along one axis then the other: this fast, in cells per tick.
    Stalk {
        speed: f32,
        ahead: u64,
    },
    /// Goes to where it aimed (`Do::Aim`), over everything, there by that tick of the
    /// step.
    Leap {
        by: u64,
    },
    /// Faces the player, keeps that far from them and goes round them: this fast,
    /// in cells per tick, then in cells.
    Prowl {
        speed: f32,
        far: f32,
    },
    /// A flock: each of its bodies flies to its place in that shape, shown while the step
    /// warns, on its way after.
    Flock(Shape),
    /// A train: it follows its rails, laid ahead of it, this fast, in cells per tick; its
    /// engine alone runs backward.
    Rails {
        speed: f32,
        backward: bool,
    },
    /// Necks on a trunk: what they do together.
    Necks(NeckAct),
    /// Flutters over everything to what draws it (`Play::prey`), this fast, in cells
    /// per tick.
    Flutter {
        speed: f32,
    },
    /// Stays there and turns its front away from the player, one step of its drawing
    /// every so many ticks.
    Hide {
        every: u64,
    },
    /// Turns its back to the player and runs.
    Bolt {
        speed: f32,
    },
    /// Drawn from its side: faces the player, and settles where it will gallop through them.
    Rear,
    /// The same: runs there, this fast, in cells per tick, for as long as it takes.
    Gallop {
        to: Goal,
        speed: f32,
    },
    /// Stays there, and settles where it will roll to: where the player will be in so many
    /// ticks. One sees its way.
    Settle {
        ahead: u64,
    },
    /// Rolls there, this fast, in cells per tick.
    Roll {
        speed: f32,
    },
    /// Seen from above, its front first: round its room, near the walls, this fast, in cells per
    /// tick.
    Lope {
        speed: f32,
    },
    /// Stays there, turns to where the player will be in so many ticks: it will run through there,
    /// to the wall. One sees its way, that far on each side of its line.
    Eye {
        ahead: u64,
        half: f32,
    },
    /// Runs there, this fast, over whoever is on its way.
    Dash {
        speed: f32,
        half: f32,
    },
    /// What its own rule does: it knows that step by its number.
    Rule(u8),
    /// The same, along a way that shows: that far on each side of it, one is hit.
    Own {
        half: f32,
    },
    /// The same for several of its bodies, those that it shows are about to act (`Play::warns`): each
    /// along its own.
    Pack {
        half: f32,
    },
    /// Two halves: they line up on both sides of the player, this fast, along the line they are on
    /// or across it.
    LineUp {
        speed: f32,
        across: bool,
    },
    /// They stay there, about to rush: that far on each side of their line, one is crushed.
    Hum {
        half: f32,
    },
    /// They rush at each other, this fast, until they stick.
    Meet {
        speed: f32,
        half: f32,
    },
    /// They let go of each other.
    Part {
        speed: f32,
    },
    /// Stays there, and settles which mast it will leap to: one sees its way.
    Crouch,
    /// Leaps to it, in the time the step lasts.
    LeapToTheMast,
    /// The same on a net: settles which mesh it goes to, the ground struck there so wide, so
    /// many ticks later.
    AimAtAMesh {
        radius: f32,
        after: u64,
    },
    /// Goes over to it, in the time the step lasts.
    HopToTheMesh,
    /// A cart: along its ruts, this fast, in cells per tick.
    Drive {
        speed: f32,
    },
    /// On foot, to the player, this fast.
    Walk {
        speed: f32,
    },
    /// A kite, and all that hangs on its line.
    Kite(KiteAct),
    /// An organ: a note every so many ticks, so many pipes at once.
    Tune {
        apart: u64,
        pipes: u64,
    },
    /// Leans to the other side of how it is drawn, so many steps of its drawing at most, one
    /// every so many ticks.
    Sway {
        every: u64,
        most: u32,
    },
    /// Turns on itself, so many steps of its drawing in all, one every so many ticks.
    Spin {
        every: u64,
        steps: u64,
    },
    /// Turns to the player, or to where they will be in so many ticks, one step
    /// of its drawing every so many ticks: what points at them is that far beside
    /// its pivot, in cells.
    Turn {
        every: u64,
        ahead: u64,
        beside: f32,
    },
}

/// Where one that gallops goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goal {
    /// To the end of its room, through where the player is.
    Through,
    NearEnd,
    /// The pool of the other end.
    FarPool,
}

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Do {
    /// So many bodies all around it, one of them straight at the player, or at where
    /// they will be in so many ticks.
    Ring {
        count: usize,
        shot: Shot,
        ahead: u64,
    },
    /// A ring from another of its bodies.
    RingOf {
        body: usize,
        count: usize,
        shot: Shot,
        ahead: u64,
    },
    /// So many side by side, that far apart, in radians: the middle one as in a ring.
    Fan {
        count: usize,
        spread: f32,
        shot: Shot,
        ahead: u64,
    },
    /// Shoots so many of its parts of this name, those toward the player first: white spines, that
    /// no wave breaks.
    Shed {
        name: &'static str,
        count: usize,
    },
    /// Those that are gone are there again.
    Regrow {
        name: &'static str,
    },
    /// One from this part, at the player or ahead of them too.
    Shoot {
        from: &'static str,
        shot: Shot,
        ahead: u64,
    },
    /// Aims at the player, or where they will be in so many ticks, as near as it can
    /// land: its middle that far at least from the walls of its room, in cells.
    Aim {
        ahead: u64,
        apart: f32,
    },
    /// Leaves the ground, or comes back to it where it is.
    TakeOff,
    Land,
    /// Strikes the ground there, in so many ticks.
    Strike {
        ground: Ground,
        after: u64,
    },
    /// A wind blows there, in so many ticks, for so many: that strong, in cells per
    /// tick, the way it points.
    Wind {
        ground: Ground,
        after: u64,
        lasts: u64,
        strong: f32,
    },
}

/// Some ground, from where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ground {
    /// All round where it aimed, between two circles.
    Shock { inner: f32, outer: f32 },
    /// Round who it aimed at: in a corner, it cannot land on them itself.
    Prey { radius: f32 },
    /// Round where it aimed.
    Aimed { radius: f32 },
    /// All that its body covers where it aimed, and so many cells beyond.
    Sole { beyond: f32 },
    /// Under it, round its middle.
    Under { radius: f32 },
    /// From wall to wall where it points, that far on each side, so many cells
    /// beside its pivot; across it instead.
    Lane { half: f32, beside: f32, across: bool },
}

/// What it throws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shot {
    /// 0 to 2: blue, green, red.
    pub(crate) color: usize,
    /// In cells per tick, then in cells.
    pub(crate) speed: f32,
    pub(crate) radius: f32,
    /// The ticks it hangs before it goes.
    pub(crate) waits: u32,
    /// How many times it bounces off a wall.
    pub(crate) bounces: u32,
}

/// `Play::runs` has room for as many heads: named there, rustc 1.95 breaks on it.
const _: () = assert!(HEADS == 6);

/// Where it is in its fight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Play {
    pub(crate) stage: usize,
    pub(crate) step: usize,
    /// The step of its stage that comes after the last one it was in, whatever it did aside since.
    pub(crate) then: usize,
    /// The ticks this step began and ends at.
    pub(crate) from: u64,
    pub(crate) until: u64,
    /// Which way it swings, and from how far to how far this time, in cells.
    pub(crate) way: i64,
    pub(crate) swings: f32,
    /// Where it aimed, and from where, in map cells.
    pub(crate) aimed: (f32, f32),
    pub(crate) left: (f32, f32),
    /// Where whom it aimed at was, or was going.
    pub(crate) prey: (f32, f32),
    /// The body its steps are about: a rule of its own may choose another.
    pub(crate) body: usize,
    /// Where each of its bodies that run front first is, and where it goes.
    pub(crate) runs: [Run; 6],
    /// Which of its bodies show that it is about to act, a bit for each: all of them if none is
    /// said.
    pub(crate) warns: u16,
    /// What its own rule keeps in mind.
    pub(crate) notes: [i32; 4],
    /// The tick each of the parts that act in turn acts at (see `Recipe::in_turn`), and the one
    /// it is bare until from then on: 0 if it is not.
    pub(crate) acts: [u64; 8],
    pub(crate) bare: [u64; 8],
    /// What each of its bodies, or of what it sends out, does by itself, if they do not act together.
    pub(crate) each: [Does; 8],
    /// Its knocks, or its signals, and what came back.
    pub(crate) talk: Talk,
}

/// What one of several does by itself: its own rule knows what by a number, 0 for nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Does {
    pub(crate) what: u8,
    /// The ticks it began and ends at.
    pub(crate) from: u64,
    pub(crate) until: u64,
}

/// A point told from one whose front is that way, as things are drawn: front downward.
fn on(at: (f32, f32), front: f32, (x, y): (f32, f32)) -> (f32, f32) {
    let (sin, cos) = (front - std::f32::consts::FRAC_PI_2).sin_cos();
    (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
}

impl Play {
    /// Which of the steps aside it is in: none in those of its stages, nor before the first.
    pub(crate) fn aside(&self) -> Option<usize> {
        (self.step != usize::MAX).then(|| self.step.checked_sub(ASIDE)).flatten()
    }

    /// Goes to a step now, for so many ticks.
    pub(crate) fn begins(&mut self, step: usize, tick: u64, lasts: u64) {
        if self.step != usize::MAX && self.aside().is_none() {
            self.then = self.step + 1;
        }
        (self.step, self.from, self.until) = (step, tick, tick + lasts);
    }

    /// Goes to a step as this tick ends, for so many ticks: what that step does as it begins is done
    /// at the next one.
    pub(crate) fn goes_on_to(&mut self, step: usize, tick: u64, lasts: u64) {
        self.begins(step, tick + 1, lasts);
    }

    /// Its first parts that act in turn are all bare for this tick, or none of them is.
    pub(crate) fn lays_bare(&mut self, count: usize, bare: bool, tick: u64) {
        for n in 0..count {
            (self.acts[n], self.bare[n]) = if bare { (tick, tick + 2) } else { (0, 0) };
        }
    }

    /// Whether that one of its parts that act in turn does, this very tick.
    pub(crate) fn acts_now(&self, k: usize, tick: u64) -> bool {
        self.acts[k] > 0 && self.acts[k] == tick
    }
}

impl Recipe {
    /// Its fight as it begins, at `tick`: a moment before its first step.
    pub(crate) fn first(&self, tick: u64) -> Play {
        Play {
            stage: 0,
            step: usize::MAX,
            then: 0,
            from: tick,
            until: tick + 180,
            way: 1,
            swings: 0.0,
            aimed: (0.0, 0.0),
            left: (0.0, 0.0),
            prey: (0.0, 0.0),
            body: 0,
            runs: [Run::default(); 6],
            warns: 0,
            notes: [0; 4],
            acts: [0; 8],
            bare: [0; 8],
            each: [Does::default(); 8],
            talk: Talk::default(),
        }
    }

    /// The step under way; none before the first.
    pub(crate) fn step(&self, play: Play) -> Option<&'static Step> {
        match play.aside() {
            Some(k) => self.aside.get(k),
            None => self.stages[play.stage].steps.get(play.step),
        }
    }
}

impl PartialEq for Recipe {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

impl Eq for Recipe {}

impl std::fmt::Debug for Recipe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boss::{BossKind, Role};
    use crate::footprint::Side;

    /// Those with parts that no step opens, for no wave wears them: their own rule does. The duels of
    /// `trial.rs` tell whether they can be beaten.
    const WORN_BY_THEIR_RULE: &[&str] = &["THE CANDLE", "THE SHIP OF THESEUS", "THE SILENCE"];

    /// What a slip in a table would break without a word: a part that no step
    /// opens can never be hurt.
    #[test]
    fn every_recipe_holds_together() {
        for (k, (level, recipe)) in KIT.iter().enumerate() {
            assert!(KIT[..k].iter().all(|(l, r)| l < level && r.name != recipe.name), "two {recipe:?}");
            assert!(!recipe.name.is_empty() && !recipe.epithet.is_empty(), "level {level}: who is it?");
            let parts = BossKind::Kit(recipe).parts((200, 200), Side::Bottom);
            let colored: Vec<&str> = parts.iter().filter(|p| p.structure.is_breakable()).map(|p| p.name).collect();
            assert!(parts.iter().any(|p| p.role == Role::Core), "{recipe:?} cannot be beaten");
            // What no piece claims is of the first body.
            let several = parts.iter().any(|p| p.body > 0);
            assert!(!several || parts.iter().all(|p| p.name != "armor"), "{recipe:?}: whose armor?");
            // Another drawing of the same parts, in the same order.
            for (n, (body, other)) in BossKind::Kit(recipe).other_drawings().into_iter().enumerate() {
                let others = other.parts((200, 200), Side::Bottom);
                let first: Vec<_> = parts.iter().filter(|p| p.body == body).collect();
                let same = |(a, b): (&&crate::boss::drawing::Cut, &crate::boss::drawing::Cut)| {
                    (a.name, a.role, b.body) == (b.name, b.role, 0)
                };
                let same = first.len() == others.len() && first.iter().zip(&others).all(same);
                assert!(same, "{recipe:?}: its drawing {n} differs from the first of body {body}");
            }
            let last = recipe.stages.last().expect("a stage");
            assert_eq!(last.standing, 0, "{recipe:?}: no stage for the end");
            assert!(recipe.stages.windows(2).all(|s| s[0].standing > s[1].standing), "{recipe:?}: stages in order");
            for step in recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside) {
                assert!(step.lasts > 0, "{recipe:?}: a step without end");
                for name in step.open {
                    assert!(colored.contains(name), "{recipe:?}: no part to open called {name}");
                }
                for timed in step.does {
                    assert!(timed.at < step.lasts, "{recipe:?}: {:?} comes after its step", timed.does);
                    if let Do::Shoot { from, .. } = timed.does {
                        assert!(parts.iter().any(|p| p.name == from), "{recipe:?}: no part called {from}");
                    }
                }
            }
            assert_eq!(crate::adventure::boss_of(*level), Some(BossKind::Kit(recipe)), "{recipe:?}");
            for stage in recipe.stages {
                // What runs has settled its way just before, and shown it.
                for (k, step) in stage.steps.iter().enumerate() {
                    let settled = |moves: Move| {
                        k > 0 && std::mem::discriminant(&stage.steps[k - 1].moves) == std::mem::discriminant(&moves)
                    };
                    let shown = match step.moves {
                        Move::Roll { .. } => settled(Move::Settle { ahead: 0 }),
                        Move::Gallop { to: Goal::Through, .. } => settled(Move::Rear),
                        Move::Meet { .. } => settled(Move::Hum { half: 0.0 }),
                        Move::Dash { .. } => settled(Move::Eye { ahead: 0, half: 0.0 }),
                        Move::Kite(KiteAct::Dives) => settled(Move::Kite(KiteAct::Aims)),
                        _ => true,
                    };
                    assert!(shown, "{recipe:?}: step {k} runs without a warning");
                }
                // Off the ground, then down with a blow, before anything is open.
                let mut aloft = false;
                for step in stage.steps {
                    aloft |= step.does.iter().any(|t| t.does == Do::TakeOff);
                    assert!(!aloft || several || step.open.is_empty(), "{recipe:?}: open while it is off the ground");
                    for land in step.does.iter().filter(|t| t.does == Do::Land) {
                        let falls = |t: &Timed| matches!(t.does, Do::Strike { after, .. } if t.at + after == land.at);
                        assert!(aloft && step.does.iter().any(falls), "{recipe:?}: it lands without a warning");
                        aloft = false;
                    }
                }
                // Down in a step aside, for one its own rule leads there.
                let lands = |s: &Step| s.does.iter().any(|t| t.does == Do::Land);
                assert!(!aloft || recipe.aside.iter().any(lands), "{recipe:?}: it never comes down");
            }
            let by_its_rule = WORN_BY_THEIR_RULE.contains(&recipe.name);
            assert!(!by_its_rule || recipe.rule.is_some(), "{recipe:?}: nothing ever wears it");
            for core in parts.iter().filter(|p| p.role == Role::Core && !by_its_rule) {
                // Those that act in turn are for another stage: their own.
                let steps = || recipe.stages.iter().flat_map(|s| s.steps);
                let in_turn = recipe.in_turn.contains(&core.name) && steps().any(|s| s.open.contains(&core.name));
                let opened = in_turn || last.steps.iter().chain(recipe.aside).any(|s| s.open.contains(&core.name));
                assert!(opened, "{recipe:?}: {} is shut at the end", core.name);
            }
            for timed in recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside).flat_map(|s| s.does) {
                if let Do::Strike { after, .. } = timed.does {
                    assert!(after >= 144, "{recipe:?}: struck in {after} ticks, too soon to get away");
                }
            }
            // What stays in the air is out of reach of all one fires: its own rule wears its limbs down.
            let is_limb = |name: &str| parts.iter().any(|p| p.name == name && p.role == Role::Limb);
            let is_worn = |name: &str| by_its_rule || recipe.stays_aloft && is_limb(name);
            for name in colored.into_iter().filter(|name| !is_worn(name)) {
                let opened =
                    recipe.stages.iter().flat_map(|s| s.steps).chain(recipe.aside).any(|s| s.open.contains(&name));
                assert!(opened, "{recipe:?}: nothing ever opens {name}");
            }
        }
    }
}
