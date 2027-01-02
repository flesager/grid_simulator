// SPDX-License-Identifier: GPL-3.0-or-later
//! What each level holds: its rooms, in order, who lives there, and how large the room of
//! its boss is.

use super::Point;
use crate::arena::Pack;
use crate::tuning::{BEAST_PACK, SHOT_LEVELS, WEASELS_HURRY};
use crate::waves::EnemyKind;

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
const HANDS: Pack = Pack::Hands(BEAST_PACK);
/// Small, quick and frail, four at once.
const BLUE_SPRATS: Pack = Pack::Sprats(SHOT_LEVELS[0]);
const GREEN_SPRATS: Pack = Pack::Sprats(SHOT_LEVELS[1]);
const RED_SPRATS: Pack = Pack::Sprats(SHOT_LEVELS[2]);
/// A shield that is up while it stops, and two sprats of another color.
const BLUE_SHIELD: Pack = Pack::Guarded(SHOT_LEVELS[0], SHOT_LEVELS[2]);
const RED_SHIELD: Pack = Pack::Guarded(SHOT_LEVELS[2], SHOT_LEVELS[0]);
/// Broken among its weasels, it wears them out.
const BLUE_TOAD: Pack = Pack::Toad(SHOT_LEVELS[0]);
const GREEN_TOAD: Pack = Pack::Toad(SHOT_LEVELS[1]);
const RED_TOAD: Pack = Pack::Toad(SHOT_LEVELS[2]);
/// Two, that change their coats by turns.
const ERMINES: Pack = Pack::Ermines(SHOT_LEVELS[0]);

/// Of the City under the Sand: they hop, and hide behind the sand they kick up.
const JERBOAS: Pack = Pack::Of(EnemyKind::Jerboa, SHOT_LEVELS[0]);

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
    room!("gallery", BLUE_SPRATS, RED),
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
    room!("pump", BLUE, BLUE_SPRATS, BLUE),
    room!("first_lamp"),
    room!("vane_den", BLUE, RED, BLUE),
    room!("buffer_round"),
];

/// Level 4, the Bonnacon: what it spits breaks to its color.
const BONNACON: &[Stop] = &[
    room!("start"),
    room!("furnace"),
    room!("pond", RED, BLUE, RED_SPRATS),
    room!("two_cups"),
    room!("pillars", BLUE_SPRATS, RED),
    room!("far_bank"),
    room!("furnace_den", BLUE, RED),
    room!("buffer"),
];

/// Level 5, the Night Train: be behind it, never before it.
const NIGHT_TRAIN: &[Stop] = &[
    room!("start_hall"),
    room!("crossing"),
    room!("crossroads", BLUE_SPRATS, RED, BLUE),
    room!("well"),
    room!("moat", BLUE, RED_SHIELD, BLUE),
    room!("pipes"),
    room!("yard", BLUE, RED),
    room!("buffer_nave"),
];

/// Level 6, Ammout: keep two things up at once.
const AMMOUT: &[Stop] = &[
    room!("start_round"),
    room!("scales"),
    room!("glasses", RED_SPRATS, BLUE),
    room!("vat"),
    room!("gallery", BLUE_SHIELD, RED),
    room!("vigil"),
    room!("scales_den", RED, BLUE, RED),
    room!("buffer_round"),
];

/// Level 7, the Moth: it comes to your shots.
const THE_MOTH: &[Stop] = &[
    room!("start"),
    room!("moth"),
    room!("crossroads", TRIO, BLUE_SPRATS, TRIO),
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
    room!("pond", TRIO, BLUE_SHIELD, TRIO),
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
    room!("two_caves", BLUE_SPRATS, TRIO),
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
    room!("cage", RED_SHIELD, TRIO),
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
    room!("two_caves", TRIO, GREEN_SPRATS),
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
    room!("slope", TRIO, RED_SPRATS),
    room!("ferry"),
    room!("mill", RED, BLUE),
    room!("buffer_round"),
];

/// Level 13, Nian: red drives it off; and the first plate that makes violet.
const NIAN: &[Stop] = &[
    room!("start"),
    room!("shy"),
    room!("hourglass", RED, TRIO, BLUE_SPRATS),
    room!("plates"),
    room!("cage", RED_SHIELD, BLUE),
    room!("far_bank"),
    room!("shy_den", BLUE, BLUE),
    room!("buffer"),
];

/// Level 14, the Great Ear: fire, move, fire.
const GREAT_EAR: &[Stop] = &[
    room!("start_hall"),
    room!("post"),
    room!("pinwheel", BLUE_SPRATS, TRIO, RED),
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
    room!("pump", BLUE, BLUE_SHIELD, BLUE_SPRATS),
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
    room!("catwalks", BLUE_SPRATS, EGGS, BLUE),
    room!("night_shift"),
    room!("eclipse", RED, EGGS),
    room!("buffer"),
];

/// Level 17, the Murmuration: fire when they draw together.
const MURMURATION: &[Stop] = &[
    room!("start_hall"),
    room!("flock"),
    room!("comb", BLUE_SHIELD, EGGS, TRIO),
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
    room!("rings", TRIO, GREEN_SPRATS, TRIO),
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
    room!("pinwheel", BLUE_SHIELD, EGGS),
    room!("airlock"),
    room!("hut_den", RED, EGGS),
    room!("buffer"),
];

/// Level 20, Ullikummi: before it hardens.
const ULLIKUMMI: &[Stop] = &[
    room!("start_hall"),
    room!("basalt"),
    room!("throne", TRIO, RED_SHIELD),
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
    room!("comb", TRIO, BLUE_TOAD, TRIO),
    room!("windmill"),
    room!("pools", TRIO, RED),
    room!("buffer"),
];

/// Level 23, the Sea Urchin: a color is made, where a wave crosses a light.
const SEA_URCHIN: &[Stop] = &[
    room!("start_hall"),
    room!("lighthouse"),
    room!("buoys", TRIO, GREEN_SPRATS, TRIO),
    room!("lamp_yard"),
    room!("ess", TRIO, RED_TOAD),
    room!("overgrown"),
    room!("lamps_den", RED, TRIO),
    room!("buffer_nave"),
];

/// Level 24, the Kite and its Reel: a color is counted out, by the conch.
const KITE: &[Stop] = &[
    room!("start_round"),
    room!("conch"),
    room!("dam", BLUE_TOAD, EGGS),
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
    room!("nave", TRIO, GREEN_TOAD, TRIO),
    room!("organ_loft"),
    room!("throne", EGGS, BLUE_SHIELD, EGGS),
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
    room!("rings", EGGS, RED_TOAD, EGGS),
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
    room!("copse", TRIO, BLUE_TOAD, TRIO),
    room!("race"),
    room!("cedars", EGGS, RED_SPRATS, EGGS),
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
    room!("hut_den", GREEN_TOAD, EGGS),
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

/// Level 31, the wolves: the water is one's third cannon.
const WOLVES: &[Stop] = &[
    room!("start_snow"),
    room!("ice_bridge"),
    room!("thin_ice", TRIO, BLUE, TRIO),
    room!("isles"),
    room!("nave", TRIO, ERMINES),
    room!("vigil"),
    room!("wolf_pond", TRIO, RED),
    room!("buffer_snow"),
];

/// Level 32, the Rat King: hold one thing still, and see to the other.
const RAT_KING: &[Stop] = &[
    room!("start"),
    room!("still_scales"),
    room!("two_streams", TRIO, EGGS),
    room!("string"),
    room!("trap_den", EGGS, TRIO),
    room!("ice_thread"),
    room!("scales_den", RED, TRIO, BLUE),
    room!("buffer"),
];

/// Level 33, Naglfar: freeze it, then go round it.
const NAGLFAR: &[Stop] = &[
    room!("start_hall"),
    room!("still_bird"),
    room!("weir", EGGS, TRIO, EGGS),
    room!("isles"),
    room!("redoubt", ERMINES, EGGS),
    room!("signal"),
    room!("maelstrom", TRIO, EGGS, TRIO),
    room!("buffer_nave"),
];

/// Level 34, the Fox of the Northern Lights: the light turns, and so does she, but on ice.
const AURORA_FOX: &[Stop] = &[
    room!("start_snow"),
    room!("aurora"),
    room!("copse", EGGS, ERMINES, EGGS),
    room!("two_voices"),
    room!("rink", TRIO, BLUE_SPRATS, TRIO),
    room!("glass_hall"),
    room!("kite_den", TRIO, EGGS),
    room!("buffer_snow"),
];

/// Level 35, the World Serpent: the ice is one's floor.
const SERPENT: &[Stop] = &[
    room!("start"),
    room!("floes"),
    room!("pools", TRIO, RED),
    room!("whirl"),
    room!("threads", EGGS, RED_TOAD),
    room!("ice_thread"),
    room!("serpent_den", TRIO, EGGS, TRIO),
    room!("buffer"),
];

/// Level 36, the Magnetic Mountain: stand between, then leave.
const MAGNETIC_MOUNTAIN: &[Stop] = &[
    room!("start_round"),
    room!("crane"),
    room!("crossfire", ERMINES, EGGS),
    room!("wind_cell"),
    room!("bellows_den", EGGS, TRIO),
    room!("snow_train"),
    room!("crane_den", EGGS, TRIO),
    room!("buffer_round"),
];

/// Level 37, the Snowman: cut the road of who mends what one breaks.
const SNOWMAN: &[Stop] = &[
    room!("start_snow"),
    room!("basalt"),
    room!("buoys", TRIO, EGGS, TRIO),
    room!("fork"),
    room!("board", EGGS, TRIO),
    room!("drawbar"),
    room!("three_roads", TRIO, ERMINES, TRIO),
    room!("buffer_snow"),
];

/// Level 38, the Giant without a Heart: lay a bridge, then take it away.
const GIANT: &[Stop] = &[
    room!("start"),
    room!("ice_bridge"),
    room!("redoubt", BLUE_SHIELD, TRIO),
    room!("wind_cell"),
    room!("procession", TRIO, EGGS, TRIO),
    room!("undertow"),
    room!("last_bridge", TRIO, EGGS),
    room!("buffer"),
];

/// Level 39, the Hermit Crab: shut the way before who runs gets there.
const HERMIT_CRAB: &[Stop] = &[
    room!("start_hall"),
    room!("snow_train"),
    room!("warren", EGGS, ERMINES, EGGS),
    room!("fork"),
    room!("rink", TRIO, EGGS),
    room!("twin_bars"),
    room!("serpent_den", EGGS, TRIO),
    room!("buffer_nave"),
];

/// Level 40, the Snow Queen: the lake is a lens.
const SNOW_QUEEN: &[Stop] = &[
    room!("start_snow"),
    room!("ice_glass"),
    room!("thin_ice", EGGS, TRIO, EGGS),
    room!("floes"),
    room!("conch_den", EGGS, TRIO),
    room!("last_winter"),
    room!("queens_court", TRIO, ERMINES, TRIO),
    room!("buffer_snow"),
];

/// Level 41, the Ant Lion: a window in its wall.
const ANT_LION: &[Stop] = &[
    room!("start_city"),
    room!("last_well"),
    room!("dunes", TRIO, JERBOAS, TRIO),
    room!("sand_road"),
    room!("latches_den", EGGS, TRIO),
    room!("shutter_glass"),
    room!("ring_den", TRIO, EGGS),
    room!("buffer_city"),
];

/// Level 42, the Scorpion: what stands in glass stands still.
const SCORPION: &[Stop] = &[
    room!("start_hall"),
    room!("sand_gate"),
    room!("caravan", TRIO, BLUE_TOAD, TRIO),
    room!("sand_bird"),
    room!("vane_den", EGGS, TRIO, EGGS),
    room!("hammers"),
    room!("gate_den", JERBOAS, EGGS),
    room!("buffer_nave"),
];

/// Level 43, the Glass Tear: a crack runs through all that is hot.
const GLASS_TEAR: &[Stop] = &[
    room!("start_round"),
    room!("glass_bank"),
    room!("crossfire", BLUE_SHIELD, TRIO),
    room!("you_first"),
    room!("cage_den", TRIO, JERBOAS),
    room!("web"),
    room!("ring_den", EGGS, ERMINES, EGGS),
    room!("buffer_round"),
];

/// Level 44, the Magic Lantern: the glass, before the button.
const MAGIC_LANTERN: &[Stop] = &[
    room!("start_city"),
    room!("old_windows"),
    room!("glass_alley", TRIO, JERBOAS, TRIO),
    room!("lamplit_glass"),
    room!("moth_den", EGGS, GREEN_SPRATS, EGGS),
    room!("orrery"),
    room!("lamps_den", EGGS, TRIO),
    room!("buffer_city"),
];

/// Level 45, the Colossi: green is two voices.
const COLOSSI: &[Stop] = &[
    room!("start"),
    room!("conch_dune"),
    room!("caravan", EGGS, RED_TOAD, EGGS),
    room!("seam"),
    room!("mill", TRIO, EGGS),
    room!("echoes"),
    room!("kiln_yard", JERBOAS, TRIO, JERBOAS),
    room!("buffer"),
];

/// Level 46, the Dung Beetle: what stands in glass goes nowhere. A short path.
const DUNG_BEETLE: &[Stop] = &[
    room!("start_hall"),
    room!("caught_train"),
    room!("dunes", EGGS, TRIO, EGGS),
    room!("sand_road"),
    room!("dung_yard", TRIO, JERBOAS),
    room!("buffer_nave"),
];

/// Level 47, the Hourglass: what glass holds stops.
const HOURGLASS: &[Stop] = &[
    room!("start_city"),
    room!("still_hours"),
    room!("gate_den", TRIO, JERBOAS, TRIO),
    room!("you_first"),
    room!("perch_den", EGGS, TRIO),
    room!("conch_dune"),
    room!("hour_den", EGGS, ERMINES, EGGS),
    room!("buffer_city"),
];

/// Level 48, the Mirage: what is real stops a wave.
const MIRAGE: &[Stop] = &[
    room!("start_round"),
    room!("mirage"),
    room!("glass_alley", EGGS, TRIO, EGGS),
    room!("lamplit_glass"),
    room!("dung_yard", EGGS, TRIO),
    room!("loom"),
    room!("white_pan", TRIO, JERBOAS, TRIO),
    room!("buffer_round"),
];

/// Level 49, the Simoom: out of the wind, behind glass. The longest path.
const SIMOOM: &[Stop] = &[
    room!("start"),
    room!("sheltered"),
    room!("hour_den", TRIO, JERBOAS),
    room!("flock"),
    room!("roofs", EGGS, BLUE_TOAD, EGGS),
    room!("gusts"),
    room!("perch"),
    room!("kiln_yard", EGGS, TRIO, EGGS),
    room!("buffer"),
];

/// Level 50, the Glassblower: while it glows, or by its own color. A short path.
const GLASSBLOWER: &[Stop] = &[
    room!("start_city"),
    room!("bells"),
    room!("white_pan", JERBOAS, TRIO, JERBOAS),
    room!("last_window"),
    room!("workshop", TRIO, ERMINES, TRIO),
    room!("buffer_city"),
];

/// Level 51, the Blasted Oak: rain to its roots, then call.
const BLASTED_OAK: &[Stop] = &[
    room!("start_storm"),
    room!("first_rain"),
    room!("heath", TRIO, BLUE, TRIO),
    room!("roots"),
    room!("old_oak", BLUE_TOAD, TRIO),
    room!("vines"),
    room!("buffer_storm"),
];

/// Level 52, the Raiju: it comes down where one calls it.
const RAIJU: &[Stop] = &[
    room!("start_hall"),
    room!("two_rods"),
    room!("rod_yard", TRIO, BLUE, TRIO),
    room!("moth"),
    room!("stake_den", TRIO, EGGS),
    room!("stake"),
    room!("buffer_nave"),
];

/// Level 53, the Telegraph: cut the line.
const TELEGRAPH: &[Stop] = &[
    room!("start_storm"),
    room!("wire_office"),
    room!("wire_yard", TRIO, EGGS, TRIO),
    room!("switchboard"),
    room!("heath", TRIO, GREEN_SPRATS, TRIO),
    room!("post"),
    room!("buffer_storm"),
];

/// Level 54, the Ball Lightning: a road that ends in the earth.
const BALL_LIGHTNING: &[Stop] = &[
    room!("start_round"),
    room!("horn"),
    room!("laboratory", TRIO, RED_TOAD, TRIO),
    room!("one_too_many"),
    room!("stake_den", RED, TRIO),
    room!("pipes"),
    room!("buffer_round"),
];

/// Level 55, the Kraken: one water for all, then one bolt.
const KRAKEN: &[Stop] = &[
    room!("start_storm"),
    room!("basins"),
    room!("quay", TRIO, RED, TRIO),
    room!("roots"),
    room!("wire_yard", TRIO, RED),
    room!("foghorn"),
    room!("old_oak", EGGS, ERMINES, EGGS),
    room!("buffer_storm"),
];

/// Level 56, the Weather House: step aside. A short path.
const WEATHER_HOUSE: &[Stop] = &[
    room!("start"),
    room!("weather"),
    room!("rain_yard", BLUE, RED, TRIO),
    room!("stake"),
    room!("rod_yard", TRIO, EGGS, TRIO),
    room!("buffer"),
];

/// Level 57, the Wild Hunt: in the middle of the road.
const WILD_HUNT: &[Stop] = &[
    room!("start_storm"),
    room!("run"),
    room!("high_road", TRIO, EGGS, TRIO),
    room!("switchboard"),
    room!("calm", TRIO, ERMINES),
    room!("wagon_road"),
    room!("buffer_storm"),
];

/// Level 58, the Leyden Jar: close the ring, and at the right moment.
const LEYDEN_JAR: &[Stop] = &[
    room!("start_hall"),
    room!("signpost"),
    room!("jar_hall", TRIO, BLUE_TOAD, TRIO),
    room!("jar"),
    room!("laboratory", TRIO, EGGS),
    room!("conch"),
    room!("rain_yard", TRIO, BLUE, TRIO),
    room!("buffer_nave"),
];

/// Level 59, the Gates of Ys: strike while it touches. The longest path.
const GATES_OF_YS: &[Stop] = &[
    room!("start"),
    room!("wagon"),
    room!("dyke", TRIO, EGGS, TRIO),
    room!("lamps_in_the_rain"),
    room!("high_road", RED_SPRATS, TRIO),
    room!("one_too_many"),
    room!("quay", TRIO, BLUE, TRIO),
    room!("spill"),
    room!("buffer"),
];

/// Level 60, the Storm Cloud: all of it. A short path.
const STORM_CLOUD: &[Stop] = &[
    room!("start_storm"),
    room!("horn"),
    room!("calm", TRIO, EGGS, TRIO),
    room!("last_bolt"),
    room!("jar_hall", TRIO, ERMINES, TRIO),
    room!("buffer_storm"),
];

/// Level 61, the Shooting Gallery: be waited for by oneself; say it twice.
const SHOOTING_GALLERY: &[Stop] = &[
    room!("start_fair"),
    room!("turnstile"),
    room!("midway", TRIO, BLUE_SPRATS, TRIO),
    room!("half_masks"),
    room!("stalls", TRIO, EGGS),
    room!("two_steps"),
    room!("buffer_fair"),
];

/// Level 62, the Dodgems: they go for the nearer of the two.
const DODGEMS: &[Stop] = &[
    room!("start_hall"),
    room!("wrong_man"),
    room!("dodgem_floor", TRIO, BLUE, TRIO),
    room!("limelight"),
    room!("menagerie", GREEN_TOAD, EGGS),
    room!("shy"),
    room!("buffer_nave"),
];

/// Level 63, the Phonograph: call from over there, be quiet here.
const PHONOGRAPH: &[Stop] = &[
    room!("start_fair"),
    room!("brakeman"),
    room!("helter_skelter", TRIO, EGGS, TRIO),
    room!("two_steps"),
    room!("big_top", ERMINES, TRIO),
    room!("vane"),
    room!("buffer_fair"),
];

/// Level 64, the Shadow Hands: one voice each; the light is a thing one fires at.
const SHADOW_HANDS: &[Stop] = &[
    room!("start_round"),
    room!("duet"),
    room!("backstage", TRIO, EGGS, TRIO),
    room!("footlights"),
    room!("midway", TRIO, RED_TOAD),
    room!("first_lamp"),
    room!("buffer_round"),
];

/// Level 65, the Looking Glass: where one's image stands.
const LOOKING_GLASS: &[Stop] = &[
    room!("start_fair"),
    room!("other_side"),
    room!("two_halves", TRIO, BLUE, TRIO),
    room!("limelight"),
    room!("hall_of_mirrors", ERMINES, EGGS),
    room!("two_mirrors"),
    room!("buffer_fair"),
];

/// Level 66, the Love Tester: two things at once. A short path.
const LOVE_TESTER: &[Stop] = &[
    room!("start"),
    room!("half_masks"),
    room!("love_tunnel", TRIO, RED, TRIO),
    room!("footlights"),
    room!("dodgem_floor", TRIO, BLUE_TOAD, TRIO),
    room!("buffer"),
];

/// Level 67, the Knife Thrower: one charge for two.
const KNIFE_THROWER: &[Stop] = &[
    room!("start_hall"),
    room!("wrong_man"),
    room!("wheel_yard", TRIO, EGGS, TRIO),
    room!("one_for_two"),
    room!("stalls", ERMINES, RED),
    room!("furnace"),
    room!("buffer_nave"),
];

/// Level 68, the Spirit Photographer: be in two places.
const PHOTOGRAPHER: &[Stop] = &[
    room!("start_fair"),
    room!("portrait"),
    room!("two_gates", TRIO, EGGS, TRIO),
    room!("long_exposure"),
    room!("big_top", GREEN_SPRATS, EGGS),
    room!("shutter"),
    room!("buffer_fair"),
];

/// Level 69, the Carousel: never let go. The longest path.
const CAROUSEL: &[Stop] = &[
    room!("start"),
    room!("brakeman"),
    room!("rope_walk", TRIO, EGGS, TRIO),
    room!("wheel_yard", TRIO, RED_TOAD, TRIO),
    room!("one_for_two"),
    room!("love_tunnel", EGGS, TRIO),
    room!("turnstile"),
    room!("buffer"),
];

/// Level 70, Narcissus: all of it. A short path.
const NARCISSUS: &[Stop] = &[
    room!("start_fair"),
    room!("portrait"),
    room!("closing_time", TRIO, EGGS, TRIO),
    room!("last_ride"),
    room!("hall_of_mirrors", TRIO, ERMINES, TRIO),
    room!("buffer_fair"),
];

/// Level 71, the Tree that Fell: let go; call, and cross.
const FALLEN_TREE: &[Stop] = &[
    room!("start_wood"),
    room!("let_go"),
    room!("edge", TRIO, BLUE),
    room!("first_log"),
    room!("bracken", TRIO, EGGS),
    room!("relay"),
    room!("buffer_wood"),
];

/// Level 72, the Huldra: let the tree call; stand in the shade.
const HULDRA: &[Stop] = &[
    room!("start_round"),
    room!("hollow_tree"),
    room!("two_hedges", TRIO, BLUE, TRIO),
    room!("in_its_shade"),
    room!("deer_path", TRIO, ERMINES),
    room!("fences"),
    room!("buffer_round"),
];

/// Level 73, Diogenes: the lantern.
const DIOGENES: &[Stop] = &[
    room!("start_wood"),
    room!("take_the_lamp"),
    room!("edge", TRIO, EGGS, TRIO),
    room!("first_log"),
    room!("camp", TRIO, BLUE_TOAD, TRIO),
    room!("lighthouse"),
    room!("buffer_wood"),
];

/// Level 74, the Bat: fire at what is not there.
const BAT: &[Stop] = &[
    room!("start"),
    room!("lark_mirror"),
    room!("bracken", TRIO, RED_SPRATS, TRIO),
    room!("in_its_shade"),
    room!("roosts", TRIO, EGGS, TRIO),
    room!("radiances"),
    room!("buffer"),
];

/// Level 75, the Leshy: where to leave the light.
const LESHY: &[Stop] = &[
    room!("start_wood"),
    room!("leave_the_lamp"),
    room!("two_hedges", TRIO, EGGS, TRIO),
    room!("hush_on_the_log"),
    room!("grove", TRIO, ERMINES, TRIO),
    room!("hut"),
    room!("buffer_wood"),
];

/// Level 76, the Dahu: knock back. A short path.
const DAHU: &[Stop] = &[
    room!("start_hall"),
    room!("knock_knock"),
    room!("deer_path", TRIO, EGGS, TRIO),
    room!("hollow_tree"),
    room!("round_hill", TRIO, BLUE_TOAD, TRIO),
    room!("buffer_nave"),
];

/// Level 77, the Star-nosed Mole: in its place.
const STAR_NOSED_MOLE: &[Stop] = &[
    room!("start_wood"),
    room!("behind_the_first"),
    room!("camp", ERMINES, EGGS, TRIO),
    room!("take_the_lamp"),
    room!("root_cellar", TRIO, RED, TRIO),
    room!("trap"),
    room!("buffer_wood"),
];

/// Level 78, the Firefly: as many times.
const FIREFLY: &[Stop] = &[
    room!("start_round"),
    room!("knock_knock"),
    room!("grove", TRIO, EGGS, TRIO),
    room!("leave_the_lamp"),
    room!("glade", TRIO, ERMINES, TRIO),
    room!("scale"),
    room!("buffer_round"),
];

/// Level 79, the Log Driver: what bears whom. The longest path.
const LOG_DRIVER: &[Stop] = &[
    room!("start_wood"),
    room!("log_trunk_log"),
    room!("roosts", TRIO, BLUE_SPRATS, TRIO),
    room!("behind_the_first"),
    room!("log_jam", TRIO, TRIO),
    room!("hush_on_the_log"),
    room!("two_banks", TRIO, EGGS, TRIO),
    room!("buffer_wood"),
];

/// Level 80, the Boitata: all of it. A short path.
const BOITATA: &[Stop] = &[
    room!("start"),
    room!("two_ways_over"),
    room!("root_cellar", TRIO, EGGS, TRIO),
    room!("last_call"),
    room!("den", TRIO, ERMINES, TRIO),
    room!("buffer"),
];

/// Level 81, the Chameleon: a borrowed coat; teach a tree.
const CHAMELEON: &[Stop] = &[
    room!("start_garden"),
    room!("trellis"),
    room!("lawn", TRIO, BLUE_SPRATS),
    room!("say_it_red"),
    room!("orchard", TRIO, EGGS),
    room!("windmill"),
    room!("buffer_garden"),
];

/// Level 82, the Wolf in Sheep's Clothing: a coat is not a step.
const WOLF_IN_SHEEPS_CLOTHING: &[Stop] = &[
    room!("start_round"),
    room!("arbour"),
    room!("hedgerows", TRIO, BLUE, TRIO),
    room!("last_leaf"),
    room!("topiary", TRIO, RED_SPRATS),
    room!("scales"),
    room!("buffer_round"),
];

/// Level 83, the Bowerbird: make it blue, over there.
const BOWERBIRD: &[Stop] = &[
    room!("start_garden"),
    room!("two_faces"),
    room!("lawn", TRIO, EGGS, TRIO),
    room!("say_it_red"),
    room!("beanpoles", TRIO, RED_TOAD, TRIO),
    room!("aurora"),
    room!("buffer_garden"),
];

/// Level 84, the Strangler Fig: somebody else sings.
const STRANGLER_FIG: &[Stop] = &[
    room!("start"),
    room!("cricket"),
    room!("orchard", TRIO, BLUE_TOAD, TRIO),
    room!("arbour"),
    room!("nursery", TRIO, EGGS, TRIO),
    room!("old_windows"),
    room!("buffer"),
];

/// Level 85, the Two Dyers: teach from afar.
const TWO_DYERS: &[Stop] = &[
    room!("start_garden"),
    room!("last_leaf"),
    room!("hedgerows", TRIO, EGGS, TRIO),
    room!("across_the_beds"),
    room!("drying_green", TRIO, BLUE_SPRATS, TRIO),
    room!("last_lamp"),
    room!("buffer_garden"),
];

/// Level 86, the Teakettle: take a tree along. A short path.
const TEAKETTLE: &[Stop] = &[
    room!("start_hall"),
    room!("two_faces"),
    room!("topiary", TRIO, EGGS, TRIO),
    room!("orange_tree"),
    room!("tea_garden", TRIO, RED_SPRATS, TRIO),
    room!("buffer_nave"),
];

/// Level 87, the Hive: the right step in the right coat.
const HIVE: &[Stop] = &[
    room!("start_garden"),
    room!("across_the_beds"),
    room!("beanpoles", TRIO, EGGS, TRIO),
    room!("under_the_leaves"),
    room!("palm_house", TRIO, GREEN_TOAD, TRIO),
    room!("signpost"),
    room!("buffer_garden"),
];

/// Level 88, the Pied Piper: one's own voice, or another's.
const PIED_PIPER: &[Stop] = &[
    room!("start_round"),
    room!("orange_tree"),
    room!("nursery", TRIO, RED_TOAD, TRIO),
    room!("cricket"),
    room!("hives", TRIO, EGGS, TRIO),
    room!("weather"),
    room!("buffer_round"),
];

/// Level 89, the Magpie: every color with one voice. The longest path.
const MAGPIE: &[Stop] = &[
    room!("start_garden"),
    room!("far_one_first"),
    room!("drying_green", TRIO, EGGS, TRIO),
    room!("hand_it_on"),
    room!("avenue", TRIO, GREEN_SPRATS),
    room!("under_the_leaves"),
    room!("ha_ha", TRIO, EGGS, TRIO),
    room!("buffer_garden"),
];

/// Level 90, Vertumnus: the whole garden. A short path.
const VERTUMNUS: &[Stop] = &[
    room!("start"),
    room!("borrowed_lock"),
    room!("palm_house", TRIO, EGGS, TRIO),
    room!("last_leaves"),
    room!("parterre", TRIO, BLUE_TOAD, TRIO),
    room!("buffer"),
];

/// Level 91, the Washing Machine: the other one first.
const WASHING_MACHINE: &[Stop] = &[
    room!("start_round"),
    room!("one_word"),
    room!("gray_pillars", TRIO, BLUE_SHIELD),
    room!("gray_first_lamp"),
    room!("gray_curtains", TRIO, EGGS),
    room!("latches"),
    room!("buffer_round"),
];

/// Level 92, the Sphinx: say it there, answer here.
const SPHINX: &[Stop] = &[
    room!("start_hall"),
    room!("say_here"),
    room!("gray_hammers", TRIO, BLUE, TRIO),
    room!("gray_plates"),
    room!("whispering_gallery", TRIO, ERMINES),
    room!("chimes"),
    room!("buffer_nave"),
];

/// Level 93, the Debris Ring: count, then begin.
const DEBRIS_RING: &[Stop] = &[
    room!("start_round"),
    room!("two_deep"),
    room!("gray_lamps", TRIO, EGGS, TRIO),
    room!("gray_conch"),
    room!("still_yard", TRIO, RED_TOAD, TRIO),
    room!("ford"),
    room!("buffer_round"),
];

/// Level 94, the Candle: let it speak.
const CANDLE: &[Stop] = &[
    room!("start_snow"),
    room!("let_it_speak"),
    room!("gray_wolf_pond", TRIO, BLUE, TRIO),
    room!("gray_ice_bridge"),
    room!("gray_curtains", ERMINES, EGGS, TRIO),
    room!("still_bird"),
    room!("buffer_snow"),
];

/// Level 95, the Ship of Theseus: one word each, then one for all.
const SHIP_OF_THESEUS: &[Stop] = &[
    room!("start_city"),
    room!("roll_call"),
    room!("gray_dunes", TRIO, EGGS, TRIO),
    room!("gray_old_windows"),
    room!("whispering_gallery", TRIO, BLUE_TOAD, TRIO),
    room!("caught_train"),
    room!("buffer_city"),
];

/// Level 96, the Mosquito: two deep; call. A short path.
const MOSQUITO: &[Stop] = &[
    room!("start_storm"),
    room!("two_deep"),
    room!("gray_heath", TRIO, EGGS, TRIO),
    room!("gray_horn"),
    room!("still_yard", TRIO, ERMINES, TRIO),
    room!("buffer_storm"),
];

/// Level 97, the Door: what one said long ago.
const THE_DOOR: &[Stop] = &[
    room!("start_fair"),
    room!("said_long_ago"),
    room!("gray_midway", TRIO, EGGS, TRIO),
    room!("long_talk"),
    room!("murmurs", TRIO, BLUE_TOAD, TRIO),
    room!("other_side"),
    room!("buffer_fair"),
];

/// Level 98, the Chord: who speaks first.
const CHORD: &[Stop] = &[
    room!("start_wood"),
    room!("let_it_speak"),
    room!("gray_camp", TRIO, EGGS, TRIO),
    room!("gray_hollow_tree"),
    room!("last_choir", TRIO, RED_TOAD, TRIO),
    room!("let_go"),
    room!("buffer_wood"),
];

/// Level 99, the Other Echo: answer oneself. The longest path.
const OTHER_ECHO: &[Stop] = &[
    room!("start_garden"),
    room!("own_answer"),
    room!("gray_lawn", TRIO, EGGS, TRIO),
    room!("roll_call"),
    room!("murmurs", TRIO, GREEN_TOAD),
    room!("say_here"),
    room!("tea_garden", TRIO, BLUE, TRIO),
    room!("buffer_garden"),
];

/// Level 100, the Silence: all of it. A short path.
const THE_SILENCE: &[Stop] = &[
    room!("start_silence"),
    room!("long_talk"),
    room!("last_choir", TRIO, EGGS, TRIO),
    room!("last_conversation"),
    room!("all_of_them", TRIO, ERMINES, TRIO),
    room!("buffer_silence"),
];

/// A level: its rooms up to its boss's; how large that one is, across the map and down, in
/// blocks; and how fast its weasels are, against those of the first levels.
#[derive(Clone, Copy)]
pub(super) struct Level {
    pub(super) stops: &'static [Stop],
    pub(super) lair: Point,
    pub(super) pace: f32,
    /// Whether waves borrow coats there, in its old rooms and before its boss too: one land, one way for waves
    /// to act.
    pub(super) coats: bool,
    /// The ways one never goes as one comes in to its boss: what stands or lies there would shut the way in.
    pub(super) shuns: &'static [Point],
}

const DOWN: Point = (0, 1);
const LEFT: Point = (-1, 0);
const RIGHT: Point = (1, 0);

/// The only one that a boss who wants room has made longer.
pub(super) const LAIR: Point = (46, 36);
/// In a larger room, the squalls of the Weathercock hit nearly twice as often.
const NARROWER: Point = (40, 32);
/// Those that fill their room with what they do: in one a third larger, they last twice as
/// long and hit twice as often.
const FULL: Point = (42, 31);

/// One that has water all round what stands in its middle.
const MOATED: Point = (54, 44);
/// One that a ship sails round.
const AT_SEA: Point = (64, 48);
/// One with a lake, and isles in it: he goes round it, and he is large.
const WITH_ISLES: Point = (62, 48);
/// One for a guard in one rank, round a lake.
const COURT: Point = (62, 50);

/// The largest of the city.
const WORKSHOP: Point = (60, 46);
/// One with someone at each end.
const OF_TWO: Point = (60, 54);
/// One for four that walk.
const OF_AIR: Point = (60, 44);
/// One with a way to the earth on three sides.
const OF_ROADS: Point = (52, 44);
/// One with a large hollow on each side.
const OF_TWO_POOLS: Point = (60, 48);
/// One with basins in it.
const HARBOR: Point = (62, 46);
/// One with a horn in each quarter.
const OF_HORNS: Point = (56, 40);
/// One with a rod in each quarter.
const OF_RODS: Point = (56, 46);
/// One with four holes in it.
const WITH_HOLES: Point = (56, 44);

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
        31 => (WOLVES, LAIR),
        32 => (RAT_KING, LAIR),
        // She is long, and wants water.
        33 => (NAGLFAR, AT_SEA),
        34 => (AURORA_FOX, LAIR),
        35 => (SERPENT, LAIR),
        36 => (MAGNETIC_MOUNTAIN, LAIR),
        // Round a moat, and heaps beyond it.
        37 => (SNOWMAN, MOATED),
        38 => (GIANT, WITH_ISLES),
        39 => (HERMIT_CRAB, LAIR),
        40 => (SNOW_QUEEN, COURT),
        // Four holes, and ways between them.
        41 => (ANT_LION, WITH_HOLES),
        // Room for a long tail; for a ball, and for who pushes it.
        42 => (SCORPION, WITH_HOLES),
        // Long tails.
        43 => (GLASS_TEAR, OF_AIR),
        44 => (MAGIC_LANTERN, LAIR),
        // One at each end, whichever way one comes in.
        45 => (COLOSSI, OF_TWO),
        46 => (DUNG_BEETLE, WITH_HOLES),
        47 => (HOURGLASS, WITH_HOLES),
        // Four oases, and ways between them.
        48 => (MIRAGE, OF_AIR),
        49 => (SIMOOM, WITH_HOLES),
        50 => (GLASSBLOWER, WORKSHOP),
        51 => (BLASTED_OAK, LAIR),
        // Four rods, and room to go behind who holds one.
        52 => (RAIJU, OF_RODS),
        53 => (TELEGRAPH, LAIR),
        // Three roads to the earth, and room to go round them.
        54 => (BALL_LIGHTNING, OF_ROADS),
        // Six basins, and a head between them.
        55 => (KRAKEN, HARBOR),
        56 => (WEATHER_HOUSE, LAIR),
        57 => (WILD_HUNT, LAIR),
        // It is large, and drags a chain.
        58 => (LEYDEN_JAR, OF_TWO_POOLS),
        59 => (GATES_OF_YS, LAIR),
        // Four horns, and the way between them.
        60 => (STORM_CLOUD, OF_HORNS),
        61 => (SHOOTING_GALLERY, LAIR),
        62 => (DODGEMS, LAIR),
        63 => (PHONOGRAPH, LAIR),
        64 => (SHADOW_HANDS, LAIR),
        // A glass across it, and room on both sides.
        65 => (LOOKING_GLASS, WORKSHOP),
        66 => (LOVE_TESTER, LAIR),
        67 => (KNIFE_THROWER, LAIR),
        68 => (PHOTOGRAPHER, LAIR),
        // It is large, with a brake on each side.
        69 => (CAROUSEL, OF_RODS),
        // Round a pool.
        70 => (NARCISSUS, WORKSHOP),
        71 => (FALLEN_TREE, LAIR),
        72 => (HULDRA, LAIR),
        73 => (DIOGENES, LAIR),
        74 => (BAT, LAIR),
        75 => (LESHY, AT_SEA),
        76 => (DAHU, LAIR),
        77 => (STAR_NOSED_MOLE, LAIR),
        78 => (FIREFLY, LAIR),
        79 => (LOG_DRIVER, AT_SEA),
        80 => (BOITATA, AT_SEA),
        81 => (CHAMELEON, LAIR),
        82 => (WOLF_IN_SHEEPS_CLOTHING, LAIR),
        83 => (BOWERBIRD, LAIR),
        // It takes a whole wall, with an arbour far before it.
        84 => (STRANGLER_FIG, AT_SEA),
        // Two men, two tubs, four trees.
        85 => (TWO_DYERS, AT_SEA),
        86 => (TEAKETTLE, LAIR),
        // Room to fly to the walls.
        87 => (HIVE, AT_SEA),
        88 => (PIED_PIPER, LAIR),
        89 => (MAGPIE, LAIR),
        // Three great trees before him.
        90 => (VERTUMNUS, AT_SEA),
        91 => (WASHING_MACHINE, LAIR),
        92 => (SPHINX, LAIR),
        93 => (DEBRIS_RING, OF_RODS),
        94 => (CANDLE, LAIR),
        // Two ships, and the planks that fly from one to the other.
        95 => (SHIP_OF_THESEUS, AT_SEA),
        96 => (MOSQUITO, LAIR),
        97 => (THE_DOOR, LAIR),
        // Four frogs, each in its corner.
        98 => (CHORD, AT_SEA),
        99 => (OTHER_ECHO, LAIR),
        100 => (THE_SILENCE, AT_SEA),
        _ => panic!("no level {level}"),
    };
    let shuns: &[Point] = match level {
        // The Dahu on its side of the hill, and the scarves of the Boitata.
        76 | 80 => &[DOWN],
        // A brook from wall to wall.
        79 => &[DOWN, LEFT, RIGHT],
        // Its violet heart lies between two plates, on the walls beside one.
        100 => &[LEFT, RIGHT],
        _ => &[],
    };
    let pace = if level > 10 { WEASELS_HURRY } else { 1.0 };
    Level { stops, lair, pace, coats: matches!(level, 81..=90 | 99 | 100), shuns }
}
