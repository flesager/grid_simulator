// SPDX-License-Identifier: GPL-3.0-or-later
//! How each instrument sounds. Data only, to be changed by ear: its `gain`
//! first of all, then its `cutoff`.

use crate::synth::{Drum, Instrument, MUTE, PLUCK, Patch, Skin, Wave};
use crate::theme::VOICES;

pub(crate) fn patch(instrument: Instrument) -> &'static Patch {
    match instrument {
        Instrument::Pad => &PAD,
        Instrument::Arp => &ARP,
        Instrument::Bell => &BELL,
        Instrument::Bass => &BASS,
        Instrument::Riff => &SQUEAL,
        Instrument::Stab => &STAB,
        Instrument::Lead => &LEAD,
        Instrument::Shot(color) => &SHOTS[color as usize],
        Instrument::Drone => &DRONE,
        Instrument::BossRiff => &BOSS_RIFF,
        Instrument::BossLead(k) => &BOSS_LEADS[k % VOICES],
        Instrument::Siren => &SIREN,
        Instrument::Trill => &TRILL,
        Instrument::Blow => &BLOW,
        Instrument::Zap => &ZAP,
        Instrument::Ping | Instrument::Drum(_) => &PING,
        Instrument::Ring => &RING,
        Instrument::Morph => &MORPH,
    }
}

pub(crate) fn skin(drum: Drum) -> &'static Skin {
    match drum {
        Drum::Thump => &THUMP,
        Drum::Kick => &KICK,
        Drum::Snare => &SNARE,
        Drum::Clap => &CLAP,
        Drum::Hat => &HAT,
        Drum::Open => &OPEN,
        Drum::Ride => &RIDE,
        Drum::Shaker => &SHAKER,
        Drum::Rim => &RIM,
        Drum::Tom => &TOM,
        Drum::Crash => &CRASH,
        Drum::Impact => &IMPACT,
        Drum::Riser => &RISER,
        Drum::Heart => &HEART,
        Drum::Thud => &THUD,
        Drum::Snap => &SNAP,
        Drum::Crack => &CRACK,
        Drum::Crunch => &CRUNCH,
        Drum::Clang => &CLANG,
    }
}

/// The squeal: a steep filter that rings, pushed into saturation.
const SQUEAL: Patch = Patch {
    decay: 0.28,
    sustain: 0.15,
    release: 0.05,
    cutoff: 900.0,
    sweep: 2.6,
    sweep_time: 0.09,
    ring: 0.82,
    steep: true,
    drive: 2.4,
    glide: 0.035,
    gain: 0.26,
    ..PLUCK
};
const LEAD: Patch = Patch {
    spread: 0.3,
    third: (Wave::Saw, 0.5, 0.6),
    attack: 0.008,
    decay: 0.3,
    sustain: 0.6,
    release: 0.12,
    cutoff: 3600.0,
    sweep: 1.5,
    sweep_time: 0.15,
    ring: 0.3,
    glide: 0.06,
    vibrato: 0.08,
    gain: 0.2,
    ..PLUCK
};

const PAD: Patch = Patch {
    spread: 0.12,
    attack: 0.3,
    decay: 4.0,
    sustain: 0.8,
    release: 0.6,
    cutoff: 1500.0,
    sweep: 0.6,
    sweep_time: 2.0,
    ring: 0.25,
    steep: true,
    gain: 0.05,
    ..PLUCK
};
const ARP: Patch = Patch {
    wave: Wave::Square,
    decay: 0.13,
    cutoff: 1200.0,
    sweep: 2.2,
    sweep_time: 0.05,
    ring: 0.55,
    gain: 0.2,
    ..PLUCK
};
const BELL: Patch = Patch {
    wave: Wave::Triangle,
    third: (Wave::Sine, 3.0, 0.35),
    decay: 0.45,
    release: 0.3,
    cutoff: 3000.0,
    sweep: 1.0,
    gain: 0.18,
    ..PLUCK
};
const BASS: Patch = Patch {
    wave: Wave::Sine,
    third: (Wave::Saw, 1.0, 0.6),
    attack: 0.004,
    decay: 0.16,
    sustain: 0.5,
    release: 0.06,
    cutoff: 1000.0,
    sweep: 0.8,
    sweep_time: 0.06,
    ring: 0.1,
    steep: true,
    drive: 1.8,
    gain: 0.17,
    ..PLUCK
};
const STAB: Patch = Patch {
    spread: 0.12,
    decay: 0.13,
    release: 0.08,
    cutoff: 2600.0,
    sweep: 1.8,
    sweep_time: 0.06,
    ring: 0.35,
    drive: 1.0,
    gain: 0.22,
    ..PLUCK
};
const DRONE: Patch = Patch {
    spread: 0.08,
    attack: 0.8,
    decay: 4.0,
    sustain: 0.9,
    release: 0.8,
    cutoff: 600.0,
    sweep: 0.0,
    ring: 0.5,
    steep: true,
    drive: 1.0,
    gain: 0.09,
    ..PLUCK
};
const BOSS_RIFF: Patch = Patch {
    third: (Wave::Square, 0.5, 0.9),
    decay: 0.18,
    sustain: 0.35,
    cutoff: 1900.0,
    sweep: 2.8,
    ring: 0.6,
    drive: 3.0,
    gain: 0.22,
    ..SQUEAL
};
const SIREN: Patch = Patch {
    spread: 0.15,
    attack: 0.05,
    decay: 5.0,
    sustain: 1.0,
    release: 0.12,
    cutoff: 1800.0,
    sweep: 0.0,
    ring: 0.6,
    drive: 1.0,
    glide: 0.0,
    gain: 0.09,
    ..PLUCK
};
const TRILL: Patch =
    Patch { wave: Wave::Square, decay: 0.1, cutoff: 900.0, sweep: 2.6, ring: 0.75, gain: 0.1, ..PLUCK };
const BLOW: Patch = Patch {
    spread: 0.35,
    decay: 0.45,
    release: 0.2,
    cutoff: 1500.0,
    sweep: 2.4,
    sweep_time: 0.18,
    ring: 0.4,
    drive: 2.2,
    gain: 0.13,
    ..PLUCK
};
const ZAP: Patch = Patch {
    decay: 0.16,
    sustain: 0.0,
    cutoff: 1500.0,
    sweep: 2.4,
    sweep_time: 0.08,
    ring: 0.78,
    drive: 2.0,
    glide: 0.045,
    gain: 0.2,
    ..SQUEAL
};
const PING: Patch = Patch {
    wave: Wave::Triangle,
    third: (Wave::Sine, 2.76, 0.5),
    decay: 0.22,
    release: 0.2,
    cutoff: 6000.0,
    sweep: 0.5,
    gain: 0.2,
    ..PLUCK
};
/// Its filter opens as the note goes, against all the others.
const RING: Patch = Patch {
    spread: 0.1,
    attack: 0.004,
    decay: 0.1,
    cutoff: 2600.0,
    sweep: -2.6,
    sweep_time: 0.04,
    ring: 0.75,
    drive: 1.2,
    gain: 0.2,
    ..PLUCK
};
const MORPH: Patch = Patch {
    wave: Wave::Square,
    decay: 0.6,
    sustain: 0.6,
    release: 0.15,
    cutoff: 1800.0,
    sweep: 0.0,
    ring: 0.6,
    glide: 0.0,
    gain: 0.12,
    ..PLUCK
};
/// The shots, by color.
static SHOTS: [Patch; 4] = [
    Patch { wave: Wave::Square, cutoff: 1800.0, ring: 0.6, drive: 1.2, gain: 0.12, ..SQUEAL },
    Patch { cutoff: 1100.0, ring: 0.65, drive: 1.5, gain: 0.13, ..SQUEAL },
    Patch { wave: Wave::Square, cutoff: 600.0, ring: 0.7, gain: 0.14, ..SQUEAL },
    Patch {
        spread: 0.15,
        third: (Wave::Sine, 1.0, 0.4),
        attack: 0.006,
        decay: 0.7,
        release: 0.3,
        cutoff: 800.0,
        sweep: 2.8,
        sweep_time: 0.28,
        ring: 0.5,
        steep: true,
        drive: 2.0,
        gain: 0.1,
        ..PLUCK
    },
];
/// The voices of the bosses' themes.
static BOSS_LEADS: [Patch; VOICES] = [
    LEAD,
    Patch { wave: Wave::Square, spread: 0.0, ring: 0.7, cutoff: 1100.0, sweep: 2.0, drive: 1.5, gain: 0.12, ..LEAD },
    Patch { third: (Wave::Saw, 1.5, 0.7), decay: 0.18, sustain: 0.2, cutoff: 2600.0, ..LEAD },
];

const THUMP: Skin = Skin {
    fall: (110.0, 47.0, 0.03),
    tone: (1.0, 0.14),
    body: (2.6, 0.35, 0.05),
    noise: (0.15, 0.008, 700.0),
    gain: 0.36,
    ..MUTE
};
const KICK: Skin = Skin {
    fall: (260.0, 50.0, 0.026),
    tone: (1.0, 0.14),
    body: (2.3, 0.6, 0.055),
    drive: 2.4,
    noise: (1.0, 0.005, 3800.0),
    gain: 0.4,
    ..MUTE
};
const SNARE: Skin = Skin {
    fall: (300.0, 210.0, 0.015),
    tone: (0.5, 0.05),
    body: (1.6, 0.3, 0.04),
    noise: (1.4, 0.08, 3200.0),
    gain: 0.5,
    ..MUTE
};
const CLAP: Skin = Skin { noise: (2.0, 0.09, 1700.0), bursts: 3, gain: 0.55, ..MUTE };
const HAT: Skin = Skin { noise: (1.0, 0.02, 8200.0), above: true, metal: 0.45, gain: 0.36, ..MUTE };
const OPEN: Skin = Skin { noise: (1.0, 0.09, 7600.0), above: true, metal: 0.45, gain: 0.36, ..MUTE };
const RIDE: Skin = Skin { noise: (1.0, 0.2, 6800.0), above: true, metal: 0.6, gain: 0.18, ..MUTE };
const SHAKER: Skin = Skin { noise: (1.0, 0.025, 6800.0), gain: 0.42, ..MUTE };
const RIM: Skin = Skin {
    fall: (1500.0, 1300.0, 0.008),
    tone: (0.9, 0.016),
    body: (1.5, 0.4, 0.012),
    noise: (0.7, 0.012, 3000.0),
    gain: 0.36,
    ..MUTE
};
const TOM: Skin = Skin {
    fall: (210.0, 88.0, 0.05),
    tone: (1.0, 0.14),
    body: (1.8, 0.35, 0.06),
    drive: 1.6,
    noise: (0.3, 0.02, 1300.0),
    gain: 0.4,
    ..MUTE
};
const CRASH: Skin = Skin { noise: (1.0, 0.45, 5000.0), above: true, metal: 0.4, gain: 0.26, ..MUTE };
const IMPACT: Skin = Skin {
    fall: (170.0, 38.0, 0.09),
    tone: (1.0, 0.5),
    body: (3.3, 0.5, 0.15),
    drive: 2.6,
    noise: (1.0, 0.22, 1000.0),
    gain: 0.55,
    ..MUTE
};
const RISER: Skin = Skin { noise: (1.0, 0.05, 1500.0), gain: 0.22, ..MUTE };
const HEART: Skin = Skin { fall: (62.0, 46.0, 0.05), tone: (1.0, 0.13), body: (4.7, 0.6, 0.09), gain: 0.42, ..MUTE };
const THUD: Skin = Skin {
    fall: (140.0, 42.0, 0.07),
    tone: (1.0, 0.3),
    body: (3.1, 0.5, 0.12),
    drive: 1.6,
    noise: (0.7, 0.09, 700.0),
    gain: 0.5,
    ..MUTE
};
/// What is felt at once: over in 20 to 30 ms.
const SNAP: Skin =
    Skin { fall: (3000.0, 450.0, 0.005), tone: (0.9, 0.008), noise: (0.8, 0.005, 5000.0), gain: 0.3, ..MUTE };
const CRACK: Skin = Skin {
    fall: (1100.0, 250.0, 0.006),
    tone: (0.6, 0.008),
    noise: (1.8, 0.011, 3400.0),
    metal: 0.35,
    gain: 0.34,
    ..MUTE
};
const CRUNCH: Skin = Skin { noise: (1.5, 0.07, 1900.0), metal: 0.4, bursts: 4, gain: 0.34, ..MUTE };
const CLANG: Skin = Skin {
    fall: (420.0, 330.0, 0.02),
    tone: (0.4, 0.12),
    body: (2.41, 0.4, 0.16),
    noise: (1.2, 0.2, 2600.0),
    metal: 0.85,
    gain: 0.3,
    ..MUTE
};
