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
    room!("relay"),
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
    room!("two_mirrors"),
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
    room!("shutter"),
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
    room!("spill"),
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

/// A level: its rooms up to its boss's; how large that one is, across the map and down, in
/// blocks; and how fast its weasels are, against those of the first levels.
#[derive(Clone, Copy)]
pub(super) struct Level {
    pub(super) stops: &'static [Stop],
    pub(super) lair: Point,
    pub(super) pace: f32,
}

const LAIR: Point = (46, 36);
/// In a larger room, the squalls of the Weathercock hit nearly twice as often.
const NARROWER: Point = (40, 32);

/// What a level is made of: none if it is not drawn by hand yet.
pub(super) fn plan(level: u32) -> Option<Level> {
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
        _ => return None,
    };
    Some(Level { stops, lair, pace: if level > 10 { WEASELS_HURRY } else { 1.0 } })
}
