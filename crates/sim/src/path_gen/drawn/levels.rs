// SPDX-License-Identifier: GPL-3.0-or-later
//! What each level holds: its rooms, in order, who lives there, and how large the room of
//! its boss is.

use super::Point;
use crate::arena::Pack;
use crate::tuning::{SHOT_LEVELS, WEASELS_HURRY};

/// A room of a level: its drawing (and the name of it, for the tests), and the packs that
/// live there.
pub(super) struct Stop {
    #[cfg(test)]
    pub(super) name: &'static str,
    pub(super) drawn: &'static str,
    pub(super) packs: &'static [Pack],
}

/// A room drawn in `rooms/`, by its name, then the packs that live there.
macro_rules! room {
    ($name:literal $(, $pack:expr)*) => {
        Stop {
            #[cfg(test)]
            name: $name,
            drawn: include_str!(concat!("../rooms/", $name, ".txt")),
            packs: &[$($pack),*],
        }
    };
}

pub(super) const BLUE: Pack = Pack::Same(SHOT_LEVELS[0]);
pub(super) const RED: Pack = Pack::Same(SHOT_LEVELS[2]);
const TRIO: Pack = Pack::Trio;
const EGGS: Pack = Pack::Eggs;
const HANDS: Pack = Pack::Hands;

/// Level 1, the Bell: one button for each.
const BELL: &[Stop] = &[
    room!("start"),
    room!("two_buttons"),
    room!("bars", BLUE, BLUE, BLUE),
    room!("corner"),
    room!("pillars", RED, BLUE, RED),
    room!("relay"),
    room!("buffer"),
];

/// Level 2, Carcinos: break two things, and a third one opens.
const CARCINOS: &[Stop] = &[
    room!("start_hall"),
    room!("latches"),
    room!("moat", RED, BLUE, RED),
    room!("well"),
    room!("gallery", BLUE, RED),
    room!("two_mirrors"),
    room!("latches_den", BLUE, RED),
    room!("buffer_nave"),
];

/// Level 3, the Weathercock: off its arrow, round to its tail.
const WEATHERCOCK: &[Stop] = &[
    room!("start_round"),
    room!("vane"),
    room!("bars", BLUE, RED, BLUE),
    room!("snail"),
    room!("pump", BLUE, BLUE, BLUE),
    room!("first_lamp"),
    room!("vane_den", BLUE, RED, BLUE),
    room!("buffer_round"),
];

/// Level 4, the Bonnacon: what it spits breaks to its color.
const BONNACON: &[Stop] = &[
    room!("start"),
    room!("furnace"),
    room!("pond", RED, BLUE, RED),
    room!("two_cups"),
    room!("pillars", BLUE, RED),
    room!("far_bank"),
    room!("furnace_den", BLUE, RED),
    room!("buffer"),
];

/// Level 5, the Night Train: be behind it, never before it.
const NIGHT_TRAIN: &[Stop] = &[
    room!("start_hall"),
    room!("crossing"),
    room!("crossroads", BLUE, RED, BLUE),
    room!("well"),
    room!("moat", BLUE, RED, BLUE),
    room!("pipes"),
    room!("yard", BLUE, RED),
    room!("buffer_nave"),
];

/// Level 6, Ammout: keep two things up at once.
const AMMOUT: &[Stop] = &[
    room!("start_round"),
    room!("scales"),
    room!("glasses", RED, BLUE),
    room!("vat"),
    room!("gallery", BLUE, RED),
    room!("vigil"),
    room!("scales_den", RED, BLUE, RED),
    room!("buffer_round"),
];

/// Level 7, the Moth: it comes to your shots.
const THE_MOTH: &[Stop] = &[
    room!("start"),
    room!("moth"),
    room!("crossroads", TRIO, BLUE, TRIO),
    room!("ferry"),
    room!("eye"),
    room!("corner"),
    room!("moth_den", RED, TRIO, BLUE),
    room!("buffer"),
];

/// Level 8, the Ghost Net: the way in is the danger.
const GHOST_NET: &[Stop] = &[
    room!("start_hall"),
    room!("trap"),
    room!("pond", TRIO, BLUE, TRIO),
    room!("spill"),
    room!("slope", BLUE, TRIO),
    room!("snail"),
    room!("trap_den", BLUE, TRIO),
    room!("buffer_nave"),
];

/// Level 9, the Hydra: cut, then burn, in time.
const HYDRA: &[Stop] = &[
    room!("start_round"),
    room!("vines"),
    room!("two_caves", BLUE, TRIO),
    room!("crossing"),
    room!("glasses", TRIO, RED, TRIO),
    room!("two_cups"),
    room!("vines_den", RED, BLUE, RED),
    room!("buffer_round"),
];

/// Level 10, the Eagle: not the color, the angle.
const EAGLE: &[Stop] = &[
    room!("start"),
    room!("perch"),
    room!("cage", BLUE, TRIO),
    room!("vat"),
    room!("furnace_den", TRIO, BLUE),
    room!("gusts"),
    room!("perch_den", BLUE, TRIO),
    room!("buffer"),
];

/// Level 11, the Claw Machine: watch the shadow, and make it fall where one wants.
const CLAW_MACHINE: &[Stop] = &[
    room!("start_hall"),
    room!("crane"),
    room!("catwalks", RED, BLUE, RED),
    room!("night_shift"),
    room!("two_caves", TRIO, BLUE),
    room!("drawbar"),
    room!("crane_den", BLUE, RED),
    room!("buffer_nave"),
];

/// Level 12, the Sampo: only while it is lit.
const SAMPO: &[Stop] = &[
    room!("start_round"),
    room!("chimes"),
    room!("wind_tunnel", BLUE, RED, BLUE),
    room!("aviary"),
    room!("slope", TRIO, RED),
    room!("ferry"),
    room!("mill", RED, BLUE),
    room!("buffer_round"),
];

/// Level 13, Nian: red drives it off; and the first plate that makes violet.
const NIAN: &[Stop] = &[
    room!("start"),
    room!("shy"),
    room!("hourglass", RED, TRIO, BLUE),
    room!("plates"),
    room!("cage", TRIO, BLUE),
    room!("far_bank"),
    room!("shy_den", BLUE, BLUE),
    room!("buffer"),
];

/// Level 14, the Great Ear: fire, move, fire.
const GREAT_EAR: &[Stop] = &[
    room!("start_hall"),
    room!("post"),
    room!("pinwheel", BLUE, TRIO, RED),
    room!("airlock"),
    room!("eye"),
    room!("shutter_glass"),
    room!("post_den", RED, BLUE),
    room!("buffer_nave"),
];

/// Level 15, Talos: the one that is down is the one to hit.
const TALOS: &[Stop] = &[
    room!("start_round"),
    room!("hammers"),
    room!("roundhouse", TRIO, BLUE, RED),
    room!("distillery"),
    room!("pump", BLUE, BLUE, BLUE),
    room!("shutter"),
    room!("hammers_den", BLUE, TRIO, RED),
    room!("buffer_round"),
];

/// Level 16, Bakunawa: a mirror is used from the side, at the right moment.
const BAKUNAWA: &[Stop] = &[
    room!("start"),
    room!("orrery"),
    room!("dam", TRIO, BLUE, RED),
    room!("decant"),
    room!("catwalks", BLUE, EGGS, BLUE),
    room!("night_shift"),
    room!("eclipse", RED, EGGS),
    room!("buffer"),
];

/// Level 17, the Murmuration: fire when they draw together.
const MURMURATION: &[Stop] = &[
    room!("start_hall"),
    room!("flock"),
    room!("comb", BLUE, EGGS, TRIO),
    room!("twin_bars"),
    room!("wind_tunnel", TRIO, EGGS, TRIO),
    room!("aviary"),
    room!("flock_den", RED, BLUE),
    room!("buffer_nave"),
];

/// Level 18, Humbaba: in order, and what one broke serves.
const HUMBABA: &[Stop] = &[
    room!("start_round"),
    room!("radiances"),
    room!("rings", TRIO, EGGS, TRIO),
    room!("overgrown"),
    room!("hourglass", TRIO, EGGS),
    room!("plates"),
    room!("cedars", BLUE, EGGS),
    room!("buffer_round"),
];

/// Level 19, the Hut: slow it down, then outrun it.
const HUT: &[Stop] = &[
    room!("start"),
    room!("hut"),
    room!("ess", TRIO, EGGS, RED),
    room!("tube"),
    room!("pinwheel", TRIO, EGGS),
    room!("airlock"),
    room!("hut_den", RED, EGGS),
    room!("buffer"),
];

/// Level 20, Ullikummi: before it hardens.
const ULLIKUMMI: &[Stop] = &[
    room!("start_hall"),
    room!("basalt"),
    room!("throne", TRIO, EGGS),
    room!("vault"),
    room!("roundhouse", EGGS, TRIO),
    room!("distillery"),
    room!("basalt_den", TRIO, EGGS),
    room!("buffer_nave"),
];

/// Level 21, the Birdcage: the finer the bars, the shorter the wave that passes.
const BIRDCAGE: &[Stop] = &[
    room!("start_round"),
    room!("fences"),
    room!("weir", BLUE, RED, BLUE),
    room!("net_loft"),
    room!("yard", RED, TRIO, BLUE),
    room!("decant"),
    room!("cage_den", BLUE, RED),
    room!("buffer_round"),
];

/// Level 22, the Kelpie: let the water take you.
const KELPIE: &[Stop] = &[
    room!("start"),
    room!("ford"),
    room!("two_streams", TRIO, BLUE),
    room!("race"),
    room!("comb", TRIO, BLUE, TRIO),
    room!("windmill"),
    room!("pools", TRIO, RED),
    room!("buffer"),
];

/// Level 23, the Sea Urchin: a color is made, where a wave crosses a light.
const SEA_URCHIN: &[Stop] = &[
    room!("start_hall"),
    room!("lighthouse"),
    room!("buoys", TRIO, TRIO, TRIO),
    room!("lamp_yard"),
    room!("ess", TRIO, BLUE, TRIO),
    room!("overgrown"),
    room!("lamps_den", RED, TRIO),
    room!("buffer_nave"),
];

/// Level 24, the Kite and its Reel: a color is counted out, by the conch.
const KITE: &[Stop] = &[
    room!("start_round"),
    room!("conch"),
    room!("dam", TRIO, EGGS),
    room!("string"),
    room!("post_den", RED, TRIO),
    room!("vault"),
    room!("kite_den", TRIO, RED),
    room!("buffer_round"),
];

/// Level 25, the Organ: in order, and one breath for several notes.
const ORGAN: &[Stop] = &[
    room!("start"),
    room!("scale"),
    room!("nave", TRIO, EGGS, TRIO),
    room!("organ_loft"),
    room!("throne", EGGS, TRIO, EGGS),
    room!("chimes"),
    room!("bellows_den", RED, TRIO),
    room!("buffer"),
];

/// Level 26, the Geyser: remember the order, the last one is yours.
const GEYSER: &[Stop] = &[
    room!("start_hall"),
    room!("signal"),
    room!("board", TRIO, BLUE),
    room!("two_voices"),
    room!("rings", EGGS, TRIO, EGGS),
    room!("echoes"),
    room!("shy_den", TRIO, EGGS),
    room!("buffer_nave"),
];

/// Level 27, Charybdis: go round with the water, never against it.
const CHARYBDIS: &[Stop] = &[
    room!("start_round"),
    room!("whirl"),
    room!("maelstrom", HANDS, EGGS, HANDS),
    room!("net_loft"),
    room!("flock_den", TRIO, EGGS),
    room!("undertow"),
    room!("eclipse", HANDS, TRIO),
    room!("buffer_round"),
];

/// Level 28, the Hidebehind: it is never where one looks, use the mirrors.
const HIDEBEHIND: &[Stop] = &[
    room!("start"),
    room!("glass_hall"),
    room!("copse", TRIO, EGGS, TRIO),
    room!("race"),
    room!("cedars", EGGS, TRIO, EGGS),
    room!("tube"),
    room!("conch_den", TRIO, EGGS),
    room!("buffer"),
];

/// Level 29, Arachne: cut the thread under her.
const ARACHNE: &[Stop] = &[
    room!("start_hall"),
    room!("loom"),
    room!("threads", EGGS, HANDS, EGGS),
    room!("lamp_yard"),
    room!("hut_den", TRIO, EGGS),
    room!("web"),
    room!("vines_den", EGGS, TRIO),
    room!("buffer_nave"),
];

/// Level 30, the Ankou: you hear the axle before you see the cart.
const ANKOU: &[Stop] = &[
    room!("start_round"),
    room!("wagon_road"),
    room!("hammers_den", EGGS, TRIO, EGGS),
    room!("organ_loft"),
    room!("basalt_den", EGGS, TRIO),
    room!("last_lamp"),
    room!("procession", HANDS, EGGS, TRIO),
    room!("buffer_round"),
];

/// A level: its rooms up to its boss's; how large that one is, across the map and down, in
/// blocks; and how fast its weasels are, against those of the first levels.
#[derive(Clone, Copy)]
pub(super) struct Level {
    pub(super) stops: &'static [Stop],
    pub(super) lair: Point,
    pub(super) pace: f32,
}

/// The only one that a boss who wants room has made longer.
pub(super) const LAIR: Point = (46, 36);
/// In a larger room, the squalls of the Weathercock hit nearly twice as often.
const NARROWER: Point = (40, 32);
/// Those that fill their room with what they do: in one a third larger, they last twice as
/// long and hit twice as often.
const FULL: Point = (42, 31);

/// What a level is made of.
pub(super) fn plan(level: u32) -> Level {
    let (stops, lair) = match level {
        1 => (BELL, LAIR),
        2 => (CARCINOS, LAIR),
        3 => (WEATHERCOCK, NARROWER),
        4 => (BONNACON, LAIR),
        5 => (NIGHT_TRAIN, LAIR),
        6 => (AMMOUT, LAIR),
        7 => (THE_MOTH, LAIR),
        8 => (GHOST_NET, LAIR),
        9 => (HYDRA, LAIR),
        10 => (EAGLE, LAIR),
        11 => (CLAW_MACHINE, LAIR),
        12 => (SAMPO, LAIR),
        13 => (NIAN, LAIR),
        14 => (GREAT_EAR, LAIR),
        15 => (TALOS, LAIR),
        16 => (BAKUNAWA, FULL),
        17 => (MURMURATION, LAIR),
        18 => (HUMBABA, FULL),
        19 => (HUT, FULL),
        20 => (ULLIKUMMI, FULL),
        21 => (BIRDCAGE, LAIR),
        22 => (KELPIE, LAIR),
        23 => (SEA_URCHIN, LAIR),
        24 => (KITE, LAIR),
        25 => (ORGAN, LAIR),
        26 => (GEYSER, LAIR),
        27 => (CHARYBDIS, LAIR),
        28 => (HIDEBEHIND, LAIR),
        29 => (ARACHNE, LAIR),
        30 => (ANKOU, LAIR),
        _ => panic!("no level {level}"),
    };
    Level { stops, lair, pace: if level > 10 { WEASELS_HURRY } else { 1.0 } }
}
