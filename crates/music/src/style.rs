// SPDX-License-Identifier: GPL-3.0-or-later
//! What is played, in techno and acid: a hard straight kick over a low rumble,
//! chords that hardly move, and a line that squeals and slides as its filter
//! opens. Data only, to be changed by ear; when it plays is the composer's, how
//! it sounds is in `sounds.rs`.

use crate::harmony::{AEOLIAN, DORIAN, PHRYGIAN, Scale};
use crate::pattern::{Beat, Line, REST, SILENT};
use crate::theme::BOSS_BEATS;

/// Beats a minute: in the menu, in the calm, with as many enemies as can be, in
/// front of a boss (whole, then almost beaten), once the ship is lost.
pub(crate) const MENU_TEMPO: f32 = 128.0;
pub(crate) const CALM_TEMPO: f32 = 131.0;
pub(crate) const CROWD_TEMPO: f32 = 137.0;
pub(crate) const BOSS_TEMPO: (f32, f32) = (137.0, 141.0);
pub(crate) const LOST_TEMPO: f32 = 112.0;
/// How late every other sixteenth comes, as a share of one.
pub(crate) const SWING: f32 = 0.08;

/// The scales of the calm, by level; with many enemies; once a boss is beaten.
pub(crate) const CALM_SCALES: [Scale; 3] = [DORIAN, AEOLIAN, PHRYGIAN];
pub(crate) const DARK_SCALE: Scale = PHRYGIAN;
pub(crate) const RELIEF_SCALE: Scale = DORIAN;
/// Chords that go round, by degree, and the bars each lasts.
pub(crate) const LOOPS: [[i32; 4]; 5] = [[0, 0, 0, 0], [0, 0, 1, 0], [0, 0, 5, 6], [0, 0, 3, 0], [0, 0, 6, 5]];
pub(crate) const CHORD_BARS: u32 = 2;

/// The lowest chord root of the bass, of the enemies' riff, of the bosses'.
pub(crate) const BASS_FROM: i32 = 29;
pub(crate) const RIFF_FROM: i32 = 45;
pub(crate) const BOSS_FROM: i32 = 40;

/// The rumble: the root, in the holes the kick leaves.
const RUMBLE: Line =
    Line { gates: &[".xox.xox.xox.xox"], steps: &[&[0]], strays: (&[0], 0.0), length: 0.9, slides: 0.0 };
/// The acid line: around the root, with leaps, slides and the odd wrong note.
const ACID: Line = Line {
    gates: &["X.xxX.xx.xX.xxX.", "XxX.xX.xXxX.xX.x", "X.xX.xX.XxX.xXx."],
    steps: &[
        &[0, 0, 7, 0, 0, 3, 0, 7, 0, 0, 9, 0, 1, 0, 7, 4],
        &[0, 7, 0, 0, 4, 0, 0, 7, 0, 0, 0, 10, 0, 7, 1, 0],
        &[0, 0, 0, 7, 0, 0, 1, 0, 7, 0, 0, 3, 0, 0, 7, 2],
    ],
    strays: (&[0, 0, 0, 7, 7, 1, 2, 4, 9, 14], 0.15),
    length: 0.7,
    slides: 0.3,
};
/// What the shots' sequences are made of.
const SHOTS: Line = Line {
    gates: &[""],
    steps: &[&[0, 7, 0, 4, 7, 0, 9, 7], &[0, 0, 7, 0, 4, 0, 7, 9], &[7, 0, 4, 0, 7, 0, 11, 9]],
    strays: (&[0, 4, 7, 9], 0.08),
    length: 0.7,
    slides: 0.12,
};

/// Exploring: light, never empty. Its kick is the muffled one (`Drum::Thump`).
pub(crate) const CALM_BEAT: Beat = Beat {
    kick: "x...o...x...o...",
    hat: "..o...o...o...o.",
    shaker: "-.o.-.o.-.o.-.oo",
    rim: "......................-.....-..-",
    ..REST
};
/// The same once a boss is beaten or a level completed.
pub(crate) const RELIEF_BEAT: Beat = Beat {
    kick: "X...X...X...X...",
    clap: "....o.......o...",
    open: "..o...o...o...o.",
    shaker: "x-o-x-o-x-o-x-o-",
    ..REST
};
pub(crate) const CALM_BASS: Line = Line { gates: &["..x...x...x...x.", ".ox..ox..ox..ox."], ..RUMBLE };
/// The sequence of the calm: three against four, few notes.
pub(crate) const CALM_ARP: Line = Line {
    gates: &["x..x..x..x..x..x", "x..x..x.x..x..x.", "x.x..x.x..x.x..x", "xo.xo.xo.xo.xo.x"],
    steps: &[
        &[0, 0, 0, 4, 0, 0, 7, 0, 0, 4, 0, 0, 9, 0, 0, 7],
        &[7, 0, 0, 7, 0, 0, 8, 0, 0, 7, 0, 0, 4, 0, 0, 2],
        &[0, 7, 4, 7, 0, 7, 2, 7],
    ],
    strays: (&[0, 2, 4, 7, 9, 11], 0.1),
    length: 0.7,
    slides: 0.0,
};

/// What plays at a step of the enemies.
pub(crate) struct Step {
    pub(crate) beat: Beat,
    pub(crate) bass: Line,
    pub(crate) riff: Line,
    /// Chords: only its rhythm is read.
    pub(crate) stab: Line,
    /// Whether something sings over it all.
    pub(crate) lead: bool,
}

/// How many steps the enemies' beat comes in by.
pub(crate) const STEPS: usize = 5;

/// What the enemies bring, from the first one to as many as can be.
pub(crate) static ENEMIES: [Step; STEPS] = [
    // The first: the kick, hard, and the open hat between the beats.
    Step {
        beat: Beat {
            kick: "X...X...X...X...",
            clap: "............x...",
            open: "..x...x...x...x.",
            hat: "o.-.o.-.o.-.o.-.",
            ..REST
        },
        bass: RUMBLE,
        riff: SILENT,
        stab: SILENT,
        lead: false,
    },
    // The acid line, still closed.
    Step {
        beat: Beat {
            kick: "X...X...X...X...",
            clap: "....X.......X...",
            open: "..X...X...X...X.",
            hat: "x.-ox.-ox.-ox.-o",
            ..REST
        },
        bass: RUMBLE,
        riff: ACID,
        stab: SILENT,
        lead: false,
    },
    // Sixteenths, rims across the beat.
    Step {
        beat: Beat {
            kick: "X...X...X...X...X...X...X...X.o.",
            clap: "....X.......X..-",
            open: "..X...X...X...X.",
            hat: "XoxoXoxoXoxoXoxo",
            rim: "x..x..x...x..x..",
            ..REST
        },
        bass: Line { gates: &[".xxx.xxx.xxx.xxx"], ..RUMBLE },
        riff: ACID,
        stab: SILENT,
        lead: false,
    },
    // The ride, chords that cut in.
    Step {
        beat: Beat {
            kick: "X...X...X...X...X...X..xX...X.x.",
            clap: "....X..-....X.-.",
            open: "..X...X...X...X.",
            hat: "XoxoXoxoXoxoXoxo",
            ride: "x.x.x.x.x.x.x.x.",
            rim: "x..x..x...x..x..",
            shaker: "ox-xox-xox-xox-x",
            ..REST
        },
        bass: Line { gates: &[".xxx.xxx.xxx.xxx"], ..RUMBLE },
        riff: Line { gates: &["XxX.xXxxXxX.xXxx", "XxxXxxXxXxxXxxXx"], ..ACID },
        stab: Line { gates: &["..X..X........X.", "...X..X....X....", "..X....X..X....."], ..SILENT },
        lead: false,
    },
    // All of it, wide open.
    Step {
        beat: Beat {
            kick: "X...X...X...X.xxX...X..xX...XxX.",
            clap: "....X..o....X.o.",
            snare: ".......o.o.....o",
            open: "..X...X...X...X.",
            hat: "XxxxXxxxXxxxXxxx",
            ride: "XoxoXoxoXoxoXoxo",
            rim: "X..X..X..X..X.X.",
            shaker: "xoxoxoxoxoxoxoxo",
            ..REST
        },
        bass: Line { gates: &[".XxX.XxX.XxX.XxX"], ..RUMBLE },
        riff: Line { gates: &["XxxxXxxxXxxxXxxx", "XxxXxxXxxXxxXxXx"], ..ACID },
        stab: Line { gates: &["..X..X....X..X..", "X..X..X..X..X..."], ..SILENT },
        lead: true,
    },
];

/// The ends of phrases: the last beat of four bars, the last two of eight.
/// Only that part of the bar is read.
pub(crate) static FILLS: [Beat; 3] = [
    Beat { kick: "X...X...X.......", clap: "............X.XX", snare: "........o.x.xxXX", ..REST },
    Beat { kick: "X...X...X..X..X.", rim: "........XxXxXxXx", tom: "............X..X", ..REST },
    Beat { kick: "X...X...X...X.XX", snare: "........o.o.oxxX", open: "..........X...X.", ..REST },
];

/// A boss's drums, and the rhythm of its riff (its notes are the boss's).
pub(crate) struct BossBeat {
    pub(crate) beat: Beat,
    pub(crate) riff: &'static str,
}

/// Dealt to the bosses in turn.
pub(crate) static BOSSES: [BossBeat; BOSS_BEATS] = [
    BossBeat {
        beat: Beat {
            kick: "X..X..X...X..X..",
            clap: "....X.......X...",
            hat: "XoxoXoxoXoxoXoxo",
            open: "..............X.",
            ..REST
        },
        riff: "X.XX.XX.X.XX.X.X",
    },
    BossBeat {
        beat: Beat {
            kick: "X...X...X...X...",
            clap: "....X.......X...",
            open: "..X...X...X...X.",
            tom: ".x..x..x..x..x..",
            ..REST
        },
        riff: "..X.X.XX..X.X.XX",
    },
    BossBeat {
        beat: Beat {
            kick: "X.....X.X.X.....",
            snare: "....X.......X..x",
            ride: "x.x.x.x.x.x.x.x.",
            rim: "..x..x.x..x..x.x",
            ..REST
        },
        riff: "XXX.XX..XXX.XX..",
    },
    BossBeat {
        beat: Beat {
            kick: "X...X.X.X...X.X.",
            clap: "....X.......X.X.",
            shaker: "xxoxxxoxxxoxxxox",
            hat: "..X...X...X...X.",
            ..REST
        },
        riff: "X..X..X..X..X.X.",
    },
    BossBeat {
        beat: Beat {
            kick: "XX..X...X..XX...",
            snare: "....X..o.o..X...",
            hat: "x.xxx.xxx.xxx.xx",
            rim: "...X......X.....",
            ..REST
        },
        riff: "XxxX.xxX.XxxX.x.",
    },
];
/// Half as fast, while a boss is stunned.
pub(crate) const STUNNED_BEAT: Beat =
    Beat { kick: "X.........o.....", clap: "........X.......", hat: "o...o...o...o...", ..REST };

/// What the shots play while they last, by color.
pub(crate) static SHOT_LINES: [Line; 4] = [
    Line { gates: &["XoxoXoxoXoxoXoxo"], ..SHOTS },
    Line { gates: &["XoxxoxXoXoxxoxXo", "XoxoXoxoXoxoXoxo"], ..SHOTS },
    Line { gates: &["X..x..X..x..X.x."], steps: &[&[0, 0, 0, 7], &[0, 7, 0, 4]], slides: 0.4, ..SHOTS },
    Line { gates: &["X.....X...x....."], steps: &[&[0]], strays: (&[0], 0.0), length: 3.0, slides: 0.0 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_pattern_is_whole_bars_of_known_hits() {
        let mut beats = vec![CALM_BEAT, RELIEF_BEAT, STUNNED_BEAT];
        beats.extend(ENEMIES.iter().map(|s| s.beat));
        beats.extend(BOSSES.iter().map(|b| b.beat));
        beats.extend(FILLS);
        let mut patterns: Vec<&str> = beats
            .iter()
            .flat_map(|b| [b.kick, b.snare, b.clap, b.hat, b.open, b.ride, b.shaker, b.rim, b.tom])
            .collect();
        patterns.extend(BOSSES.iter().map(|b| b.riff));
        let steps = ENEMIES.iter().flat_map(|s| [s.bass, s.riff, s.stab]);
        for line in steps.chain([CALM_BASS, CALM_ARP]).chain(SHOT_LINES) {
            patterns.extend(line.gates);
            assert!(line.steps.iter().all(|s| 16 % s.len() == 0), "{line:?}");
        }
        for p in patterns {
            assert!(p.len().is_multiple_of(16) && p.chars().all(|c| "Xxo-.".contains(c)), "{p:?}");
        }
    }
}
