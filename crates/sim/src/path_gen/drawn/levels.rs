// SPDX-License-Identifier: GPL-3.0-or-later
//! What each level holds: its rooms, in order, who lives there, and how large the room of
//! its boss is.

use super::Point;
use crate::arena::Pack;
use crate::tuning::SHOT_LEVELS;

/// A room of a level: its drawing, and the packs that live there.
pub(super) struct Stop {
    pub(super) drawn: &'static str,
    pub(super) packs: &'static [Pack],
}

const fn stop(drawn: &'static str) -> Stop {
    Stop { drawn, packs: &[] }
}

pub(super) const START: Stop = stop(include_str!("../rooms/start.txt"));
pub(super) const TWO_BUTTONS: Stop = stop(include_str!("../rooms/two_buttons.txt"));
const CORNER: Stop = stop(include_str!("../rooms/corner.txt"));
pub(super) const BUFFER: Stop = stop(include_str!("../rooms/buffer.txt"));

const fn bars(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/bars.txt"), packs }
}

const LATCHES: Stop = stop(include_str!("../rooms/latches.txt"));
const WELL: Stop = stop(include_str!("../rooms/well.txt"));

const fn latches_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/latches_den.txt"), packs }
}

const VANE: Stop = stop(include_str!("../rooms/vane.txt"));
const MOTH: Stop = stop(include_str!("../rooms/moth.txt"));
pub(super) const EYE: Stop = stop(include_str!("../rooms/eye.txt"));
const RELAY: Stop = stop(include_str!("../rooms/relay.txt"));
const TWO_MIRRORS: Stop = stop(include_str!("../rooms/two_mirrors.txt"));

const fn pillars(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/pillars.txt"), packs }
}

const fn pump(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/pump.txt"), packs }
}

const fn vane_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/vane_den.txt"), packs }
}

const fn moth_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/moth_den.txt"), packs }
}

const FURNACE: Stop = stop(include_str!("../rooms/furnace.txt"));
const CROSSING: Stop = stop(include_str!("../rooms/crossing.txt"));
const SCALES: Stop = stop(include_str!("../rooms/scales.txt"));
pub(super) const VAT: Stop = stop(include_str!("../rooms/vat.txt"));

const fn furnace_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/furnace_den.txt"), packs }
}

const fn yard(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/yard.txt"), packs }
}

const fn scales_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/scales_den.txt"), packs }
}

const TRAP: Stop = stop(include_str!("../rooms/trap.txt"));
const SPILL: Stop = stop(include_str!("../rooms/spill.txt"));
const VINES: Stop = stop(include_str!("../rooms/vines.txt"));
pub(super) const PERCH: Stop = stop(include_str!("../rooms/perch.txt"));

const fn trap_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/trap_den.txt"), packs }
}

const fn vines_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/vines_den.txt"), packs }
}

const fn perch_with(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/perch_den.txt"), packs }
}

const fn moat(packs: &'static [Pack]) -> Stop {
    Stop { drawn: include_str!("../rooms/moat.txt"), packs }
}

pub(super) const BLUE: Pack = Pack::Same(SHOT_LEVELS[0]);
pub(super) const RED: Pack = Pack::Same(SHOT_LEVELS[2]);

/// Level 1, the Bell: one button for each.
const BELL: &[Stop] =
    &[START, TWO_BUTTONS, bars(&[BLUE, BLUE, BLUE]), CORNER, pillars(&[RED, BLUE, RED]), RELAY, BUFFER];

/// Level 2, Carcinos: break two things, and a third one opens.
const CARCINOS: &[Stop] = &[
    START,
    LATCHES,
    bars(&[BLUE, RED, BLUE]),
    WELL,
    moat(&[RED, BLUE, RED]),
    TWO_MIRRORS,
    latches_with(&[BLUE, RED, BLUE]),
    BUFFER,
];

/// Level 3, the Weathercock: off its arrow, round to its tail.
const WEATHERCOCK: &[Stop] = &[
    START,
    VANE,
    pillars(&[BLUE, RED, BLUE]),
    CORNER,
    pump(&[BLUE, BLUE, BLUE]),
    RELAY,
    vane_with(&[BLUE, RED, BLUE]),
    BUFFER,
];

/// Level 4, the Bonnacon: what it spits breaks to its color.
const BONNACON: &[Stop] = &[
    START,
    FURNACE,
    moat(&[RED, BLUE, RED]),
    CORNER,
    bars(&[BLUE, RED]),
    TWO_MIRRORS,
    furnace_with(&[BLUE, RED]),
    BUFFER,
];

/// Level 5, the Night Train: be behind it, never before it.
const NIGHT_TRAIN: &[Stop] =
    &[START, CROSSING, pillars(&[BLUE, RED, BLUE]), WELL, moat(&[BLUE, RED, BLUE]), RELAY, yard(&[BLUE, RED]), BUFFER];

/// Level 6, Ammout: keep two things up at once.
const AMMOUT: &[Stop] = &[
    START,
    SCALES,
    pillars(&[RED, BLUE]),
    VAT,
    bars(&[BLUE, RED]),
    TWO_MIRRORS,
    scales_with(&[RED, BLUE, RED]),
    BUFFER,
];

/// Level 7, the Moth: it comes to your shots.
const THE_MOTH: &[Stop] = &[
    START,
    MOTH,
    bars(&[Pack::Trio, BLUE, Pack::Trio]),
    WELL,
    EYE,
    TWO_MIRRORS,
    moth_with(&[RED, Pack::Trio, BLUE]),
    BUFFER,
];

/// Level 8, the Ghost Net: the way in is the danger.
const GHOST_NET: &[Stop] =
    &[START, TRAP, pillars(&[Pack::Trio, BLUE, Pack::Trio]), SPILL, EYE, WELL, trap_with(&[BLUE, Pack::Trio]), BUFFER];

/// Level 9, the Hydra: cut, then burn, in time.
const HYDRA: &[Stop] = &[
    START,
    VINES,
    moat(&[Pack::Trio, RED, Pack::Trio]),
    CROSSING,
    bars(&[BLUE, Pack::Trio, Pack::Trio]),
    CORNER,
    vines_with(&[RED, BLUE, RED]),
    BUFFER,
];

/// Level 10, the Eagle: not the color, the angle.
const EAGLE: &[Stop] =
    &[START, PERCH, EYE, VAT, furnace_with(&[Pack::Trio, BLUE]), TWO_MIRRORS, perch_with(&[BLUE, Pack::Trio]), BUFFER];

/// A level: its rooms up to its boss's, and how large that one is, across the map and
/// down, in blocks.
#[derive(Clone, Copy)]
pub(super) struct Level {
    pub(super) stops: &'static [Stop],
    pub(super) lair: Point,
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
        _ => return None,
    };
    Some(Level { stops, lair })
}
