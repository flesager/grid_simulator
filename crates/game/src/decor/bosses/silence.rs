// SPDX-License-Identifier: GPL-3.0-or-later
//! What is drawn of the bosses of the country of the Silence besides themselves: lamps and wrecks, washing,
//! frogs' throats, a flame, planks, riddles; and the dark that is the last of them, with its four hearts.

use super::on;
use crate::colors::shot_color;
use crate::decor::sprite::Sprite;
use crate::shapes::{Part, Point, Shape, arc, stroke};
use sim::arena::{
    Answer, Arena, DoorLamp, Flame, FlameLook, GnatLook, HeartLook, LampState, Plank, Question, SilenceSight, Voice,
    Wreck, WreckState,
};
use sim::structure::Kind;
use sim::tuning::{SHOT_LEVELS, VIOLET};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

macro_rules! sprites {
    ($($name:ident $file:literal;)*) => {
        $(static $name: LazyLock<Sprite> = LazyLock::new(|| read!($file));)*
    };
}
macro_rules! read {
    ($file:expr) => {
        Sprite::read(include_str!(concat!("../../../../../art/monsters/boss-", $file, ".txt")))
    };
}
macro_rules! row {
    ($name:ident $($file:literal)*) => {
        static $name: LazyLock<Vec<Sprite>> = LazyLock::new(|| vec![$(read!($file)),*]);
    };
}
sprites! {
    SLAT "washing-machine/shape-slat";
    STEAM "washing-machine/shape-steam";
    SCRAP "debris-ring/shape-scrap";
    SCRAP_2 "debris-ring/shape-scrap-2";
    SCRAP_3 "debris-ring/shape-scrap-3";
    SHAKE "debris-ring/shape-shake";
    TIE "debris-ring/shape-tie";
    NOTCH "candle/shape-notch";
    RUNS "candle/shape-runs";
    POOL "candle/shape-pool";
    TRACKS "ship-of-theseus/shape-tracks";
    CAT "ship-of-theseus/shape-cat";
    RING "mosquito/shape-ring";
    LEAF "mosquito/shape-leaf-shadow";
    POND "chord/shape-pond";
    RIPPLED "chord/shape-pond-rippled";
    TONGUE_TIP "chord/shape-tongue-tip";
    TONGUE_PIECE "chord/shape-tongue-piece";
    BAR "door/shape-bar-piece";
    SLATE "sphinx/shape-slate";
    SMALL_THING "silence/shape-looked-at";
    LISTENS "silence/shape-listens";
}
row!(WET "washing-machine/shape-heap-wet" "washing-machine/shape-heap-wet-2" "washing-machine/shape-heap-wet-3");
row!(DRY "washing-machine/shape-heap-dry" "washing-machine/shape-heap-dry-2" "washing-machine/shape-heap-dry-3");
row!(HULLS "debris-ring/shape-wreck-hull-blue" "debris-ring/shape-wreck-hull-green" "debris-ring/shape-wreck-hull-red");
row!(MASTS "debris-ring/shape-wreck-mast-blue" "debris-ring/shape-wreck-mast-green" "debris-ring/shape-wreck-mast-red");
row!(FLAMES "candle/shape-flame" "candle/shape-flame-tall" "candle/shape-flame-low" "candle/shape-flame-leans");
row!(PLANKS
    "ship-of-theseus/shape-plank-blue" "ship-of-theseus/shape-plank-blue-worn" "ship-of-theseus/shape-plank-blue-worn-2"
    "ship-of-theseus/shape-plank-green" "ship-of-theseus/shape-plank-green-worn" "ship-of-theseus/shape-plank-green-worn-2"
    "ship-of-theseus/shape-plank-red" "ship-of-theseus/shape-plank-red-worn" "ship-of-theseus/shape-plank-red-worn-2");
row!(GNATS "mosquito/shape-sits" "mosquito/shape-back" "mosquito/shape-flies" "mosquito/shape-flies-2" "mosquito/shape-kicks"
    "mosquito/shape-kicks-2");
row!(FULL "mosquito/shape-full-sits" "mosquito/shape-full-flies" "mosquito/shape-full-flies-2");
row!(HER "mosquito/shape-she-sits" "mosquito/shape-she-back" "mosquito/shape-she-flies" "mosquito/shape-she-flies-2"
    "mosquito/shape-she-kicks" "mosquito/shape-she-kicks-2");
row!(SACS_BLUE "chord/shape-sac-blue-1" "chord/shape-sac-blue-2" "chord/shape-sac-blue-3" "chord/shape-sac-blue-4");
row!(SACS_GREEN "chord/shape-sac-green-1" "chord/shape-sac-green-2" "chord/shape-sac-green-3" "chord/shape-sac-green-4");
row!(SACS_RED "chord/shape-sac-red-1" "chord/shape-sac-red-2" "chord/shape-sac-red-3" "chord/shape-sac-red-4");
row!(SACS_VIOLET "chord/shape-sac-violet-1" "chord/shape-sac-violet-2" "chord/shape-sac-violet-3" "chord/shape-sac-violet-4");
row!(LAMPS "door/shape-lamp-red" "door/shape-lamp-blue" "door/shape-lamp-green" "door/shape-lamp-violet"
    "door/shape-lamp-red-out" "door/shape-lamp-blue-out" "door/shape-lamp-green-out" "door/shape-lamp-violet-out"
    "door/shape-lamp-red-boarded" "door/shape-lamp-blue-boarded" "door/shape-lamp-green-boarded"
    "door/shape-lamp-violet-boarded");
row!(PAIRS "sphinx/shape-pair-01" "sphinx/shape-pair-02" "sphinx/shape-pair-03" "sphinx/shape-pair-04"
    "sphinx/shape-pair-05" "sphinx/shape-pair-06" "sphinx/shape-pair-07" "sphinx/shape-pair-08" "sphinx/shape-pair-09"
    "sphinx/shape-pair-10" "sphinx/shape-pair-11" "sphinx/shape-pair-12" "sphinx/shape-pair-13" "sphinx/shape-pair-14"
    "sphinx/shape-pair-15" "sphinx/shape-pair-16");
row!(BEASTS "sphinx/shape-answer-crab" "sphinx/shape-answer-moth" "sphinx/shape-answer-eagle"
    "sphinx/shape-answer-crab-cut" "sphinx/shape-answer-moth-cut" "sphinx/shape-answer-eagle-cut");
row!(PIECES "sphinx/shape-piece-crab" "sphinx/shape-piece-moth" "sphinx/shape-piece-eagle");
row!(WAVES "sphinx/shape-answer-fine" "sphinx/shape-answer-middle" "sphinx/shape-answer-broad");
row!(ECHOES "sphinx/shape-echo-hollow" "sphinx/shape-echo-turned" "sphinx/shape-echo-whole");
row!(HEARTS "silence/shape-heart-blue" "silence/shape-heart-red" "silence/shape-heart-green" "silence/shape-heart-violet"
    "silence/shape-heart-blue-lit" "silence/shape-heart-red-lit" "silence/shape-heart-green-lit"
    "silence/shape-heart-violet-lit");

const EDGE: [u8; 4] = [228, 228, 234, 255];
const DARK: [u8; 4] = [40, 40, 50, 255];
/// What is only drawn on the ground: dull, that nobody fires at.
const DULL: [u8; 4] = [112, 114, 126, 255];
const DEEP: [u8; 4] = [26, 26, 34, 255];
const STONE: [u8; 4] = [42, 44, 54, 255];

fn with([r, g, b, _]: [u8; 4], light: f32) -> [u8; 4] {
    [r, g, b, (255.0 * light.clamp(0.0, 1.0)) as u8]
}

/// Edges, what is between, and what has a color of the game.
fn two(edge: [u8; 4], fill: [u8; 4]) -> impl Fn(char) -> Option<[u8; 4]> {
    move |letter| match letter {
        '#' => Some(edge),
        'o' => Some(fill),
        'b' => Some(shot_color(SHOT_LEVELS[0])),
        'g' => Some(shot_color(SHOT_LEVELS[1])),
        'r' => Some(shot_color(SHOT_LEVELS[2])),
        'v' => Some(shot_color(VIOLET)),
        _ => None,
    }
}

fn disc(at: Point, radius: f32, color: [u8; 4]) -> Part {
    Part { shape: Shape::Disc(at, radius), color }
}

/// Dots that go from one place to the other.
fn dots(from: Point, to: Point, tick: u64, parts: &mut Vec<Part>) {
    const APART: f32 = 12.0;
    let long = (to.0 - from.0).hypot(to.1 - from.1);
    let goes = (tick % 120) as f32 / 120.0 * APART;
    for k in 0..(long / APART) as usize {
        let share = ((k as f32 * APART + goes) / long).min(1.0);
        let at = (from.0 + share * (to.0 - from.0), from.1 + share * (to.1 - from.1));
        parts.push(disc(at, 1.2, with(EDGE, 0.7)));
    }
}

/// How much of something is done, round it.
fn gauge(at: Point, radius: f32, share: f32, color: [u8; 4], parts: &mut Vec<Part>) {
    if share > 0.02 {
        arc(at, radius, (-FRAC_PI_2, -FRAC_PI_2 + share.min(1.0) * TAU), 0.9, color, parts);
    }
}

/// On the ground of its room.
pub(super) fn under(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    match arena.silence_sight() {
        Some(SilenceSight::Washing { at, turned, heaps, spins }) => {
            // Slats that run together into one disc as it is about to spin.
            for k in 0..20 {
                let way = turned + k as f32 * TAU / 20.0;
                let c = (at.0 + 67.0 * way.cos(), at.1 + 67.0 * way.sin());
                SLAT.lay(c, way, two(with(DULL, 0.5), with(DEEP, 0.7)), &mut parts);
            }
            if spins > 0.0 {
                parts.push(disc(at, 62.0, with(DULL, 0.25 * spins)));
            }
            for (k, (at, dry)) in heaps.into_iter().enumerate() {
                let is_dry = dry >= 1.0;
                (if is_dry { &DRY[k] } else { &WET[k] }).lay(at, FRAC_PI_2, two(DULL, DEEP), &mut parts);
                if is_dry {
                    STEAM.lay((at.0, at.1 - 24.0), FRAC_PI_2, two(DULL, DULL), &mut parts);
                } else {
                    gauge(at, 20.0, dry, shot_color(SHOT_LEVELS[2]), &mut parts);
                }
            }
        }
        Some(SilenceSight::Candle { pools, .. }) => {
            for at in pools {
                POOL.lay(at, FRAC_PI_2, two(EDGE, DULL), &mut parts);
            }
        }
        Some(SilenceSight::Ships { ships, .. }) => {
            for (at, front) in ships {
                for k in [-1.0, 1.0] {
                    TRACKS.lay(on(at, front, (k * 88.0, 0.0)), front, two(DEEP, DEEP), &mut parts);
                }
            }
        }
        Some(SilenceSight::Riddle { answers, left, .. }) => {
            for (at, answer) in answers {
                let drawn = match answer {
                    Answer::Beast { which, is_cut } => &BEASTS[which + if is_cut { 3 } else { 0 }],
                    Answer::Wave(n) => &WAVES[n],
                    Answer::Echo(n) => &ECHOES[n],
                };
                drawn.lay(at, FRAC_PI_2, two(EDGE, DARK), &mut parts);
                arc(at, 25.0, (0.0, TAU), 0.4, with(EDGE, 0.5), &mut parts);
                gauge(at, 25.0, left, with(EDGE, 0.95), &mut parts);
            }
        }
        Some(SilenceSight::Frogs { .. }) => {
            for (n, (wide, high)) in [(38.0, 30.0), (48.0, 40.0), (66.0, 54.0), (86.0, 72.0)].into_iter().enumerate() {
                if let Some((at, _)) = arena.boss_body(n) {
                    let round = (0..24).map(|k| {
                        let way = k as f32 * TAU / 24.0;
                        (at.0 + 0.5 * wide * way.cos(), at.1 + 0.5 * high * way.sin())
                    });
                    parts.push(Part { shape: Shape::Fan(round.collect()), color: STONE });
                }
            }
            for (well, full) in arena.wells() {
                (if full >= 1.0 { &POND } else { &RIPPLED }).lay(well.at, FRAC_PI_2, two(DULL, DEEP), &mut parts);
            }
        }
        Some(SilenceSight::Dark { middle, hearts, clock, .. }) => {
            the_dark(arena, middle, &hearts, &mut parts);
            for (n, heart) in hearts.iter().enumerate() {
                a_heart(n, heart, &mut parts);
            }
            if let Some(left) = clock {
                let p = arena.player();
                arc((p.x, p.y), 13.0, (0.0, TAU), 0.3, with(EDGE, 0.3), &mut parts);
                gauge((p.x, p.y), 13.0, left, EDGE, &mut parts);
            }
        }
        Some(SilenceSight::Mosquito { at, look: GnatLook::Flies, .. }) => {
            RING.lay(at, FRAC_PI_2, two(with(EDGE, 0.8), with(EDGE, 0.8)), &mut parts);
        }
        _ => {}
    }
    parts
}

/// The dark, from wall to wall but where it drew back: strokes that lie in rings round the middle, and nothing
/// that moves. Where it lets a voice by, ways go from whoever sings to the heart that hears it.
fn the_dark(arena: &Arena, m: Point, hearts: &[HeartLook; 4], parts: &mut Vec<Part>) {
    const STROKE: [u8; 4] = [125, 130, 152, 255];
    const CLEAR: f32 = 24.0;
    let hushes: Vec<_> = arena.hushes().filter(|h| h.is_the_dark).collect();
    let open = hushes.iter().find_map(|h| h.open);
    let ship = (arena.player().x, arena.player().y);
    let half = arena.other_half().map(|h| h.0);
    let singers: Vec<Point> = std::iter::once(ship).chain(half).collect();
    let is_dark = |(x, y): Point| {
        hushes
            .iter()
            .any(|h| (h.at.0 as f32..h.at.2 as f32).contains(&x) && (h.at.1 as f32..h.at.3 as f32).contains(&y))
    };
    for h in &hushes {
        let (x0, y0, x1, y1) = (h.at.0 as f32, h.at.1 as f32, h.at.2 as f32, h.at.3 as f32);
        let dark = if open.is_some() { 0.55 } else { 0.9 };
        let corners = vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        parts.push(Part { shape: Shape::Fan(corners), color: [2, 2, 4, (255.0 * dark) as u8] });
    }
    if !hushes.is_empty() || half.is_some() {
        for &at in &singers {
            parts.push(disc(at, CLEAR, [18, 19, 28, 200]));
            arc(at, CLEAR, (0.0, TAU), 0.35, [201, 204, 216, 190], parts);
        }
    }
    // Broken rings, the same ones always.
    let light = if open.is_some() { 0.2 } else { 0.5 };
    let mut lot = 0x9E37_79B1u32;
    let mut toss = |from: f32, to: f32| {
        lot ^= lot << 13;
        lot ^= lot >> 17;
        lot ^= lot << 5;
        from + (to - from) * (lot & 0xffff) as f32 / 65535.0
    };
    let near_a_heart = |(x, y): Point| hearts.iter().any(|h| (x - h.at.0).abs() < 26.0 && (y - h.at.1).abs() < 18.0);
    let near_a_singer = |(x, y): Point| singers.iter().any(|s| (x - s.0).hypot(y - s.1) < CLEAR + 1.0);
    for ring in 0..30 {
        let far = 14.0 + 8.0 * ring as f32;
        let (long, gap) = ((60.0 / far).powf(0.4), (60.0 / far).powf(0.6));
        let mut at = toss(0.0, 0.6);
        let end = at + TAU - 0.05;
        while at < end {
            let to = (at + toss(9.0, 30.0).to_radians() * long).min(end);
            let strong = light * toss(0.72, 1.2);
            let steps = (((to - at) * far / 9.0) as usize).max(1);
            let on = |t: f32| (m.0 + far * t.cos(), m.1 + 0.78 * far * t.sin());
            for k in 0..steps {
                let (a, b) = (at + (to - at) * k as f32 / steps as f32, at + (to - at) * (k + 1) as f32 / steps as f32);
                let c = on(0.5 * (a + b));
                if is_dark(c) && !near_a_heart(c) && !near_a_singer(c) {
                    parts.push(stroke(on(a), on(b), 0.5, with(STROKE, strong)));
                }
            }
            at = to + toss(3.0, 8.0).to_radians() * gap;
        }
    }
    // The ways: toward the heart one aims at, or straight ahead.
    let Some((voice, left)) = open else { return };
    let aim = arena.player().aim();
    let way = aim.1.atan2(aim.0);
    let off = |h: &&HeartLook| {
        let to = (h.at.1 - ship.1).atan2(h.at.0 - ship.0);
        ((to - way + PI).rem_euclid(TAU) - PI).abs()
    };
    let aimed = hearts.iter().filter(|h| !h.is_lit && off(h) < 0.44).min_by(|a, b| off(a).total_cmp(&off(b)));
    let end = aimed.map_or((ship.0 + 114.0 * way.cos(), ship.1 + 114.0 * way.sin()), |h| h.at);
    let (dx, dy) = (end.0 - ship.0, end.1 - ship.1);
    let long = dx.hypot(dy).max(1.0);
    let (ux, uy) = (dx / long, dy / long);
    let reach = CLEAR + 3.0 + (long - CLEAR - 16.0).max(0.0) * left;
    let (count, apart, wide, color) = match voice {
        Voice::Small => (9, 3.0, 0.45, SHOT_LEVELS[0]),
        Voice::Big => (2, 18.0, 3.0, SHOT_LEVELS[2]),
    };
    for k in 0..count {
        let aside = (k as f32 - (count as f32 - 1.0) / 2.0) * apart;
        let point = |d: f32| (ship.0 + d * ux - aside * uy, ship.1 + d * uy + aside * ux);
        parts.push(stroke(point(CLEAR + 3.0), point(reach), wide, with(shot_color(color), 0.8)));
    }
}

fn a_heart(n: usize, heart: &HeartLook, parts: &mut Vec<Part>) {
    let color = shot_color(heart.color);
    if heart.is_lit {
        for (wide, light) in [(40.0, 0.10), (30.0, 0.14), (21.0, 0.2)] {
            parts.push(disc(heart.at, wide, with(color, light)));
        }
    }
    let drawn = &HEARTS[n + if heart.is_lit { 4 } else { 0 }];
    drawn.lay(heart.at, FRAC_PI_2, two(EDGE, [6, 6, 10, 255]), parts);
    if !heart.is_lit {
        gauge(heart.at, 24.0, heart.hears, color, parts);
    }
    if heart.gapes {
        // It hears anybody now.
        arc(heart.at, 27.0, (0.0, TAU), 0.6, with(EDGE, 0.9), parts);
    }
}

/// Over the boss.
pub(super) fn over(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    let tick = arena.tick();
    match arena.silence_sight() {
        Some(SilenceSight::Track(dots)) => {
            for (k, at) in dots.into_iter().enumerate() {
                parts.push(disc(at, 1.2, with(EDGE, 0.7 - 0.1 * k as f32)));
            }
        }
        Some(SilenceSight::Door { front, lamps, bar }) => {
            for (n, lamp) in lamps.iter().enumerate() {
                if let Some(lamp) = lamp {
                    a_lamp(n, lamp, front, &mut parts);
                }
            }
            if let Some((from, to, share)) = bar {
                let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
                let light = if share >= 1.0 { 1.0 } else { 0.35 + 0.4 * share };
                for k in 0..(long / 24.0) as usize {
                    let d = 24.0 * k as f32 + 12.0;
                    let at = (from.0 + d * way.cos(), from.1 + d * way.sin());
                    BAR.lay(at, way + FRAC_PI_2, two(with(EDGE, light), with(DARK, light)), &mut parts);
                }
            }
        }
        Some(SilenceSight::Frogs { sacs, rests, tongue }) => {
            let all = [&*SACS_BLUE, &*SACS_GREEN, &*SACS_RED, &*SACS_VIOLET];
            for (n, left) in sacs.into_iter().enumerate() {
                let Some((at, _)) = arena.boss_body(n) else { continue };
                let front = arena.boss_front(n);
                let chin = on(at, front, (0.0, [8.0, 10.0, 14.0, 16.0][n]));
                let Some(left) = left else {
                    // At rest its throat says what to sing to it.
                    if rests[n] {
                        let color = [SHOT_LEVELS[0], SHOT_LEVELS[1], SHOT_LEVELS[2], VIOLET][n];
                        parts.push(disc(chin, [4.5, 5.5, 6.5, 8.0][n], DARK));
                        parts.push(disc(chin, [3.5, 4.5, 5.5, 7.0][n], shot_color(color)));
                    }
                    continue;
                };
                // It goes down in four steps: one sees who will not wait.
                let step = (((1.0 - left) * 4.0) as usize).min(3);
                all[n][step].lay(chin, front, two(EDGE, EDGE), &mut parts);
            }
            if let Some((from, to)) = tongue {
                let (long, way) = ((to.0 - from.0).hypot(to.1 - from.1), (to.1 - from.1).atan2(to.0 - from.0));
                let point = |d: f32| (from.0 + d * way.cos(), from.1 + d * way.sin());
                for k in 0..((long - 8.0) / 12.0) as usize {
                    TONGUE_PIECE.lay(point(12.0 * k as f32 + 6.0), way, two(EDGE, DARK), &mut parts);
                }
                TONGUE_TIP.lay(point(long - 8.0), way, two(EDGE, DARK), &mut parts);
            }
        }
        Some(SilenceSight::Debris { wrecks, ties }) => {
            for (a, b) in ties {
                let way = (b.1 - a.1).atan2(b.0 - a.0);
                TIE.lay(middle_of(a, b), way + FRAC_PI_2, two(EDGE, EDGE), &mut parts);
            }
            wrecks.iter().enumerate().for_each(|(k, w)| a_wreck(k, w, tick, &mut parts));
        }
        Some(SilenceSight::Candle { flames, notch, melts, runs, wind, .. }) => {
            if let (Some(way), Some(flame)) = (notch, flames[0]) {
                let cup = (flame.at.0, flame.at.1 - 1.0);
                (if runs { &RUNS } else { &NOTCH }).lay(cup, way, two(EDGE, DARK), &mut parts);
                gauge(on(cup, way, (0.0, 26.0)), 7.0, melts, EDGE, &mut parts);
            }
            flames.into_iter().flatten().for_each(|f| a_flame(&f, wind, &mut parts));
            if wind != 0.0 {
                streaks(arena, wind, &mut parts);
            }
        }
        Some(SilenceSight::Riddle { slate, front, question, .. }) => {
            SLATE.lay(slate, front, two(EDGE, [12, 12, 16, 255]), &mut parts);
            match question {
                Question::Piece(n) => PIECES[n].lay(slate, FRAC_PI_2, two(EDGE, DARK), &mut parts),
                Question::Pair(n) => PAIRS[n].lay(slate, FRAC_PI_2, two(EDGE, DARK), &mut parts),
                Question::Who => {
                    // A small one, a big one, then who?
                    for (x, r) in [(-12.0, 3.0), (-2.0, 5.0)] {
                        parts.push(disc((slate.0 + x, slate.1), r, EDGE));
                    }
                    arc((slate.0 + 12.0, slate.1), 6.0, (0.0, TAU), 0.6, EDGE, &mut parts);
                }
            }
        }
        Some(SilenceSight::Ships { ships, planks, are_bare }) => {
            planks.iter().filter(|p| !p.flies).for_each(|p| a_plank(p, &mut parts));
            CAT.lay(on(ships[0].0, ships[0].1, (-49.0, -6.0)), ships[0].1, two(EDGE, DARK), &mut parts);
            planks.iter().filter(|p| p.flies).for_each(|p| a_plank(p, &mut parts));
            if are_bare {
                // The other keel is as bare, and as red.
                let (at, front) = ships[1];
                let corner = |x: f32, y: f32| on(at, front, (x, y));
                let keel = vec![corner(-14.0, -11.0), corner(16.0, -11.0), corner(16.0, 11.0), corner(-14.0, 11.0)];
                parts.push(Part { shape: Shape::Fan(keel), color: shot_color(SHOT_LEVELS[2]) });
            }
        }
        Some(SilenceSight::Mosquito { at, front, look, is_she, is_full, leaf }) => {
            a_gnat(at, front, look, (is_she, is_full), tick, &mut parts);
            if let Some(leaf) = leaf {
                LEAF.lay(leaf, tick as f32 * 0.02, two(with(EDGE, 0.5), with(DARK, 0.6)), &mut parts);
            }
            if look == GnatLook::Flies {
                whine(arena, at, tick, &mut parts);
            }
        }
        Some(SilenceSight::Dark { middle, small, parts: between, hearts, leads, .. }) => {
            let ship = (arena.player().x, arena.player().y);
            let halves = [Some(ship), arena.other_half().map(|h| h.0)];
            for (n, heart) in hearts.iter().enumerate().filter(|(n, _)| leads[*n]) {
                // The small voice to the blue one, the big one to the red one; both to what wants both.
                let mine = |k: usize| n == 2 || k == n || n == 3 && k == 1;
                for from in halves.into_iter().enumerate().filter(|(k, _)| mine(*k)).filter_map(|(_, at)| at) {
                    // The violet one hears what comes back from the plate behind it.
                    let far = |at: Point| (at.0 - heart.at.0).hypot(at.1 - heart.at.1);
                    let plates = arena.structures().iter().filter(|s| matches!(s.kind(), Kind::Exchanger(_)));
                    let plate = plates.map(|s| s.center()).min_by(|a, b| far(*a).total_cmp(&far(*b)));
                    match plate.filter(|_| n == 3) {
                        Some(plate) => {
                            dots(from, plate, tick, &mut parts);
                            dots(plate, heart.at, tick, &mut parts);
                        }
                        None => dots(from, heart.at, tick, &mut parts),
                    }
                }
            }
            if let Some(heard) = small {
                let p = arena.player();
                let tilt = FRAC_PI_2 + 0.16 * (p.x - middle.0).signum();
                (if heard > 0.0 { &LISTENS } else { &SMALL_THING }).lay(
                    middle,
                    tilt,
                    two(EDGE, [4, 4, 7, 255]),
                    &mut parts,
                );
                gauge(middle, 34.0, heard, EDGE, &mut parts);
            }
            if let Some(share) = between {
                // It puts itself between the two heads.
                let p = arena.player();
                let far = 60.0 * (1.0 - share) + 2.0;
                arc((p.x, p.y), far, (0.0, TAU), 0.8, with(EDGE, 0.4 + 0.5 * share), &mut parts);
            }
        }
        _ => {}
    }
    parts
}

fn middle_of(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

fn a_lamp(n: usize, lamp: &DoorLamp, front: f32, parts: &mut Vec<Part>) {
    let k = match lamp.state {
        LampState::Lit(_) => 0,
        LampState::Set => 4,
        LampState::Boarded => 8,
    };
    LAMPS[n + k].lay(lamp.at, front, two(EDGE, DARK), parts);
    if let LampState::Lit(share) = lamp.state {
        gauge(lamp.at, 15.0, share, EDGE, parts);
    }
    if let Some(open) = lamp.scrap {
        // A scrap of the Silence, 24 by 6, before its lamp.
        let c = on(lamp.at, front, (0.0, 14.0));
        let block = |x0: f32, x1: f32, y0: f32, y1: f32, color| {
            let corners = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)].map(|p| on(c, front, p));
            Part { shape: Shape::Fan(corners.into()), color }
        };
        parts.push(block(-12.5, 12.5, -3.5, 3.5, [1, 1, 3, 240]));
        for y in [-1.2, 1.2] {
            parts.push(block(-11.0, 11.0, y - 0.4, y + 0.4, [154, 158, 180, if open.is_some() { 45 } else { 160 }]));
        }
        if let Some((voice, left)) = open {
            let (count, apart, wide, color) = match voice {
                Voice::Small => (8, 3.0, 0.45, SHOT_LEVELS[0]),
                Voice::Big => (2, 11.0, 2.5, SHOT_LEVELS[2]),
            };
            for i in 0..count {
                let x = (i as f32 - (count as f32 - 1.0) / 2.0) * apart;
                parts.push(block(x - wide, x + wide, -5.0 * left, 5.0 * left, with(shot_color(color), 0.86)));
            }
        }
    }
}

fn a_wreck(k: usize, wreck: &Wreck, tick: u64, parts: &mut Vec<Part>) {
    if wreck.state == WreckState::Scraps {
        for (n, scrap) in [&SCRAP, &SCRAP_2, &SCRAP_3].into_iter().enumerate() {
            let along = 9.0 * (n as f32 - 1.0);
            let c = (wreck.at.0 + along * wreck.way.cos(), wreck.at.1 + along * wreck.way.sin());
            scrap.lay(c, wreck.way + n as f32, two(EDGE, DARK), parts);
        }
        return;
    }
    let color = SHOT_LEVELS.iter().position(|&l| l == wreck.color).unwrap_or(0);
    let shakes = wreck.state == WreckState::Shakes;
    let by = if shakes { 1.4 * (tick as f32 * 0.9).sin() } else { 0.0 };
    let at = (wreck.at.0 + by, wreck.at.1);
    (if k.is_multiple_of(2) { &HULLS } else { &MASTS })[color].lay(at, wreck.way + FRAC_PI_2, two(EDGE, DARK), parts);
    if shakes {
        SHAKE.lay(at, wreck.way + FRAC_PI_2, two(EDGE, EDGE), parts);
    }
}

fn a_flame(flame: &Flame, wind: f32, parts: &mut Vec<Part>) {
    let (k, way) = match (flame.look, flame.leans) {
        (FlameLook::Tall, _) => (1, FRAC_PI_2),
        (_, Some(way)) => (3, way),
        (FlameLook::Low, None) => (2, FRAC_PI_2 - wind * 0.4),
        (FlameLook::Burns, None) => (0, FRAC_PI_2 - wind * 0.4),
    };
    FLAMES[k].lay(flame.at, way, two([250, 246, 236, 255], [60, 56, 60, 255]), parts);
}

/// The wind of the North, across the room.
fn streaks(arena: &Arena, wind: f32, parts: &mut Vec<Part>) {
    let Some((x0, y0, x1, y1)) = arena.room_of_the_boss() else { return };
    let (wide, high) = ((x1 - x0) as f32, (y1 - y0) as f32);
    let way = if wind > 0.0 { 1.0 } else { -1.0 };
    for k in 0..14 {
        let y = y0 as f32 + high * (0.07 * k as f32 + 0.03);
        let run = (arena.tick() as f32 * 1.6 + 97.0 * k as f32) % (wide + 40.0);
        let x = if way > 0.0 { x0 as f32 + run - 20.0 } else { x1 as f32 - run + 20.0 };
        let clamp = |x: f32| x.clamp(x0 as f32 + 2.0, x1 as f32 - 2.0);
        parts.push(stroke((clamp(x), y), (clamp(x - way * 22.0), y), 0.35, [190, 200, 220, 90]));
    }
}

fn a_plank(plank: &Plank, parts: &mut Vec<Part>) {
    let color = SHOT_LEVELS.iter().position(|&l| l == plank.color).unwrap_or(0);
    if plank.flies {
        // Its shadow under it.
        parts.push(disc((plank.at.0 + 5.0, plank.at.1 + 9.0), 11.0, [0, 0, 0, 90]));
    }
    PLANKS[3 * color + plank.times.min(2)].lay(plank.at, plank.way, two(EDGE, DARK), parts);
    gauge(plank.at, 15.0, plank.hurt, EDGE, parts);
}

fn a_gnat(at: Point, front: f32, look: GnatLook, (is_she, is_full): (bool, bool), tick: u64, parts: &mut Vec<Part>) {
    let beat = (tick / 5 % 2) as usize;
    let paint = two(EDGE, DARK);
    if is_full && !is_she {
        FULL[if look == GnatLook::Flies { 1 + beat } else { 0 }].lay(at, front, paint, parts);
        return;
    }
    let all = if is_she { &*HER } else { &*GNATS };
    match look {
        GnatLook::Sits => all[0].lay(at, front, paint, parts),
        GnatLook::Flies => all[2 + beat].lay(at, front, paint, parts),
        GnatLook::Kicks => {
            all[1].lay(at, front, &paint, parts);
            all[4 + (tick / 20 % 2) as usize].lay(at, front, &paint, parts);
        }
    }
}

/// Its whine, in strokes: closer as it comes nearer.
fn whine(arena: &Arena, at: Point, tick: u64, parts: &mut Vec<Part>) {
    let p = arena.player();
    let is_near = (p.x - at.0).hypot(p.y - at.1) < 40.0;
    let (apart, every) = if is_near { (2.1, 5.0) } else { (5.0, 12.0) };
    let out = (tick as f32 / every).fract();
    for ring in 0..4 {
        let far = 17.4 + (ring as f32 + out) * apart;
        for k in 0..3 {
            let way = k as f32 * TAU / 3.0 + ring as f32 * 0.4;
            arc(at, far, (way, way + 0.38), 0.3, [201, 204, 216, (217.0 - 54.0 * ring as f32) as u8], parts);
        }
    }
}
