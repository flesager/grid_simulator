// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::rng::Rng;

const RATE: u32 = 48_000;

/// Everything at once: both cannons and an exchanger, enemies all around, a
/// boss, the heart.
fn everything() -> Moment {
    let boss = Boss { number: 7, state: BossState::Fighting, near: 1.0, wear: 0.9 };
    Moment {
        scene: Scene::Play,
        level: 3,
        fire: 1.0,
        enemies: 1.0,
        hull: 0.1,
        boss: Some(boss),
        ringing: Some(Ringing { color: Color::Red, strength: 1.0, wear: 0.9 }),
        bomb: false,
        song: [1.0; 4],
    }
}

fn listen(music: &mut Music, seconds: f32) -> Vec<[f32; 2]> {
    (0..(seconds * RATE as f32) as usize).map(|_| music.next_frame()).collect()
}

fn power(sound: &[[f32; 2]]) -> f32 {
    sound.iter().flatten().map(|v| v * v).sum::<f32>() / sound.len() as f32
}

#[test]
fn the_same_seed_told_the_same_things_plays_the_same_music() {
    let play = |seed| {
        let mut music = Music::new(seed, RATE);
        music.hear(everything());
        listen(&mut music, 3.0)
    };
    assert_eq!(play(1), play(1));
    assert_ne!(play(1), play(2));
}

#[test]
fn each_source_makes_it_louder() {
    let loud = |moment: Moment, shots: bool| {
        let mut music = Music::new(1, RATE);
        music.hear(moment);
        listen(&mut music, 8.0);
        let mut sound = Vec::new();
        for _ in 0..60 {
            if shots {
                music.accent(Accent::Shot(Color::Green));
            }
            sound.extend(listen(&mut music, 1.0 / 6.0));
        }
        // As small speakers play it: the low drums weigh too much else.
        decibels(tenths(&sound, 200.0).iter().sum())
    };
    let play = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let calm = loud(play, false);
    let louder = [
        loud(Moment { fire: 0.6, ..play }, true) - calm,
        loud(Moment { enemies: 1.0, ..play }, false) - calm,
        loud(Moment { boss: everything().boss, ..play }, false) - calm,
    ];
    assert!(louder[0] > 0.6 && louder[1] > 5.0 && louder[2] > 3.0, "{louder:?} dB louder");
}

#[test]
fn whatever_happens_it_stays_under_the_ceiling() {
    let mut music = Music::new(3, RATE);
    let mut rng = Rng::new(3);
    let states = [BossState::Fighting, BossState::Warning, BossState::Striking, BossState::Stunned, BossState::Asleep];
    // Half a minute held still, then one where everything changes at each tick.
    for tick in 0..2 * 30 * 180 {
        let mut moment = everything();
        if tick > 30 * 180 {
            moment.boss = moment.boss.map(|b| Boss { state: rng.pick(&states), ..b });
            moment.scene = rng.pick(&[Scene::Play, Scene::Paused, Scene::Menu, Scene::Lost]);
            moment.enemies = rng.unit();
            moment.level = rng.below(20) as u32;
        }
        music.hear(moment);
        for color in Color::ALL {
            music.accent(Accent::Shot(color));
            music.accent(Accent::Broken { color, size: 0.5 });
            music.accent(Accent::Destroyed(color));
        }
        music.accent(Accent::Hit);
        if tick % 700 == 0 {
            music.accent(Accent::Bomb { lands_in: rng.unit() * 2.0 });
        }
        for frame in listen(&mut music, 1.0 / 180.0) {
            assert!(frame.iter().all(|v| v.abs() <= CEILING + 1e-3), "tick {tick}: {frame:?}");
        }
    }
}

/// The power of each tenth of a second through speakers that play little under
/// `cut` hertz (a Butterworth filter of the fourth order, or nearly).
fn tenths(sound: &[[f32; 2]], cut: f32) -> Vec<f32> {
    let w = std::f32::consts::TAU * cut / RATE as f32;
    let (cos, alpha) = (w.cos(), w.sin() / std::f32::consts::SQRT_2);
    let (a0, side) = (1.0 + alpha, (1.0 + cos) / 2.0);
    let mut states = [[[0.0f32; 2]; 2]; 2];
    let through = |frame: &[f32; 2]| -> [f32; 2] {
        std::array::from_fn(|k| {
            states[k].iter_mut().fold(frame[k], |x, z| {
                let y = side / a0 * x + z[0];
                z[0] = (-2.0 * side * x + 2.0 * cos * y) / a0 + z[1];
                z[1] = (side * x - (1.0 - alpha) * y) / a0;
                y
            })
        })
    };
    let heard: Vec<[f32; 2]> = sound.iter().map(through).collect();
    heard.chunks_exact(RATE as usize / 10).map(power).collect()
}

fn decibels(power: f32) -> f32 {
    10.0 * power.max(1e-12).log10()
}

/// The largest rise from half a second to the next, in decibels, in the ten
/// seconds that follow a change from `before` to `after`, over a few seeds.
/// The half second a blow falls in is left out: it is meant to startle.
fn largest_rise(before: Moment, after: Moment, shots: bool) -> f32 {
    let rise = |seed: u8| {
        // Each seed with another boss.
        let of = |m: Moment| Moment { boss: m.boss.map(|b| Boss { number: 1 + u32::from(seed), ..b }), ..m };
        let (before, after) = (of(before), of(after));
        let mut music = Music::new(u64::from(seed), RATE);
        music.set_layer(Layer::Signals, 0.0);
        music.hear(before);
        listen(&mut music, 9.0 + 0.37 * f32::from(seed));
        // The change happens half a second in.
        let mut sound = listen(&mut music, 0.5);
        music.hear(after);
        for _ in 0..60 {
            if shots {
                music.accent(Accent::Shot(Color::Green));
            }
            sound.extend(listen(&mut music, 1.0 / 6.0));
        }
        let halves: Vec<f32> = tenths(&sound, 40.0).windows(5).map(|w| w.iter().sum()).collect();
        halves.windows(6).map(|w| decibels(w[5]) - decibels(w[0])).fold(0.0, f32::max)
    };
    (0..5).map(rise).fold(0.0, f32::max)
}

#[test]
fn no_change_startles() {
    let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let boss = |state| Moment { boss: everything().boss.map(|b| Boss { state, wear: 0.0, ..b }), ..calm };
    let many = Moment { enemies: 1.0, ..calm };
    let fight = Moment { fire: 0.8, enemies: 1.0, ..boss(BossState::Fighting) };
    let paused = Moment { scene: Scene::Paused, ..fight };
    let changes = [
        ("the first enemy", largest_rise(calm, Moment { enemies: 0.1, ..calm }, false)),
        ("many enemies at once", largest_rise(calm, many, false)),
        ("a fight goes on after a pause", largest_rise(paused, fight, true)),
    ];
    println!("{changes:.1?}");
    assert!(changes.iter().all(|c| c.1 < 9.0), "{changes:?} dB in half a second");
}

/// The loudness of these layers alone over the next seconds, in decibels.
fn loudness_of(music: &mut Music, layers: &[Layer], seconds: f32) -> f32 {
    for layer in Layer::ALL {
        music.set_layer(layer, if layers.contains(&layer) { 1.0 } else { 0.0 });
    }
    decibels(power(&listen(music, seconds)))
}

#[test]
fn a_warning_and_a_strike_are_as_loud_after_a_pause_as_later() {
    let play = |state| {
        let boss = Some(Boss { number: 1, state, near: 1.0, wear: 0.0 });
        Moment { scene: Scene::Play, level: 2, boss, ..Moment::default() }
    };
    let signals = |pause: bool| {
        let mut music = Music::new(1, RATE);
        let only = [Layer::Signals];
        music.hear(play(BossState::Fighting));
        loudness_of(&mut music, &only, 9.0);
        if pause {
            music.hear(Moment { scene: Scene::Paused, ..play(BossState::Fighting) });
            loudness_of(&mut music, &only, 3.0);
            music.hear(play(BossState::Fighting));
            loudness_of(&mut music, &only, 0.1);
        }
        music.hear(play(BossState::Warning));
        let warning = loudness_of(&mut music, &only, 0.9);
        music.hear(play(BossState::Striking));
        [warning, loudness_of(&mut music, &only, 0.6)]
    };
    let (later, at) = (signals(false), signals(true));
    let quieter = [later[0] - at[0], later[1] - at[1]];
    assert!(quieter.iter().all(|&q| q < 2.5), "{quieter:?} dB quieter");
}

#[test]
fn the_first_enemy_is_heard_at_the_next_beat() {
    for seed in 0..6u8 {
        let mut music = Music::new(u64::from(seed), RATE);
        let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
        music.hear(calm);
        let only = [Layer::Enemies];
        assert!(loudness_of(&mut music, &only, 6.0 + 0.37 * f32::from(seed)) < -100.0, "silent without them");
        // One, far away.
        music.hear(Moment { enemies: 0.08, ..calm });
        let beat = 60.0 / music.tempo();
        let heard = loudness_of(&mut music, &only, 1.2 * beat);
        assert!(heard > -32.0, "seed {seed}: {heard} dB");
    }
}

#[test]
fn small_speakers_play_the_enemies_and_the_heart() {
    let loud = |moment: Moment, only: Option<Layer>| {
        let mut music = Music::new(1, RATE);
        for layer in Layer::ALL {
            music.set_layer(layer, if only.is_none_or(|l| l == layer) { 1.0 } else { 0.0 });
        }
        music.hear(moment);
        listen(&mut music, 10.0);
        decibels(tenths(&listen(&mut music, 12.0), 200.0).iter().sum::<f32>() / 120.0)
    };
    let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let quiet = loud(calm, None);
    let near = loud(Moment { enemies: 0.53, ..calm }, None);
    assert!(near > quiet + 4.0, "three enemies near: {near}, calm: {quiet}");
    let far = loud(Moment { enemies: 0.08, ..calm }, Some(Layer::Enemies));
    assert!(far > quiet - 5.0, "one enemy far: {far}, calm: {quiet}");
    let heart = loud(Moment { hull: 0.2, ..calm }, Some(Layer::Accents));
    assert!(heart > quiet - 14.0, "the heart: {heart}, calm: {quiet}");
}

/// What a player must feel at once, each on its own.
const FELT: [Accent; 12] = [
    Accent::Shot(Color::Blue),
    Accent::Shot(Color::Violet),
    Accent::Broken { color: Color::Red, size: 1.0 },
    Accent::Destroyed(Color::Green),
    Accent::ShotDown(Color::Red),
    Accent::Torn(Color::Blue),
    Accent::Trigger,
    Accent::Opened,
    Accent::Checkpoint,
    Accent::Hit,
    Accent::Moved { up: true },
    Accent::Bomb { lands_in: 0.9 },
];

#[test]
fn what_the_player_does_is_felt_at_once() {
    let mut latest = 0.0f32;
    for accent in FELT {
        for late in 0..7 {
            let mut music = Music::new(1, RATE);
            music.hear(Moment { scene: Scene::Play, level: 1, ..Moment::default() });
            loudness_of(&mut music, &[Layer::Touch], 2.0 + 0.0173 * late as f32);
            music.accent(accent);
            let sound = listen(&mut music, 0.06);
            let first = sound.iter().position(|f| f[0].abs() + f[1].abs() > 0.03);
            let seconds = first.map(|n| n as f32 / RATE as f32);
            assert!(seconds.is_some_and(|s| s < 0.006), "{accent:?} after {seconds:?} s");
            latest = latest.max(seconds.unwrap_or_default());
        }
    }
    println!("felt after {:.1} ms at most", 1000.0 * latest);
}

#[test]
fn a_touch_is_over_before_the_beat() {
    for accent in [Accent::Shot(Color::Red), Accent::Destroyed(Color::Red), Accent::Trigger, Accent::Checkpoint] {
        let mut music = Music::new(1, RATE);
        music.hear(Moment { scene: Scene::Play, level: 1, ..Moment::default() });
        loudness_of(&mut music, &[Layer::Touch], 2.0);
        music.accent(accent);
        let (start, rest) = (power(&listen(&mut music, 0.035)), power(&listen(&mut music, 0.035)));
        assert!(decibels(rest) < decibels(start) - 14.0, "{accent:?}: {rest} after {start}");
    }
}

#[test]
fn a_crowd_of_events_does_not_cover_the_music() {
    let moments = [0.0, 0.53, 0.9].map(|enemies| Moment { scene: Scene::Play, level: 1, enemies, ..Moment::default() });
    for moment in moments {
        let loud = |every: Option<usize>| {
            let mut music = Music::new(1, RATE);
            let mut rng = Rng::new(4);
            music.hear(moment);
            listen(&mut music, 6.0);
            let mut sound = Vec::new();
            for tick in 0..12 * 60 {
                if every.is_some_and(|n| tick % n == 0) {
                    let color = rng.pick(&Color::ALL);
                    let accents = [
                        Accent::Destroyed(color),
                        Accent::Broken { color, size: rng.unit() },
                        Accent::ShotDown(color),
                        Accent::Exchanged { from: color, to: Color::Green },
                        Accent::Trigger,
                    ];
                    music.accent(rng.pick(&accents));
                }
                sound.extend(listen(&mut music, 1.0 / 60.0));
            }
            let tenths = tenths(&sound, 40.0);
            [decibels(power(&sound)), decibels(tenths.iter().copied().fold(0.0, f32::max))]
        };
        let (quiet, busy, flood) = (loud(None), loud(Some(8)), loud(Some(1)));
        println!("{}: {quiet:.1?}, busy {busy:.1?}, flood {flood:.1?}", moment.enemies);
        for crowd in [busy, flood] {
            assert!(crowd[0] < quiet[0] + 3.0, "{} enemies: {crowd:?} dB, {quiet:?} without", moment.enemies);
            assert!(crowd[1] < quiet[1] + 4.0, "{} enemies: {crowd:?} dB, {quiet:?} without", moment.enemies);
        }
    }
}

#[test]
fn a_bomb_goes_off_when_told() {
    for (k, lands_in) in [0.4, 0.9, 1.0, 1.7, 0.9, 0.9].into_iter().enumerate() {
        let mut music = Music::new(k as u64, RATE);
        music.hear(Moment { scene: Scene::Play, level: 1, enemies: 0.2 * k as f32, ..Moment::default() });
        listen(&mut music, 4.0 + 0.0137 * k as f32);
        music.accent(Accent::Bomb { lands_in });
        let sound = listen(&mut music, lands_in + 0.5);
        // A breath of silence, then the loudest of all.
        let lands = (lands_in * RATE as f32) as usize;
        let loud = |f: &[f32; 2]| f[0].abs().max(f[1].abs());
        let silent = sound.windows(240).position(|w| w.iter().all(|f| loud(f) < 1e-3)).expect("a breath");
        let off = silent + sound[silent..].iter().position(|f| loud(f) > 0.05).expect("it goes off");
        let late = (off as f32 - lands as f32) / RATE as f32;
        assert!(late.abs() < 0.006, "asked for {lands_in} s: {late} s late");
        assert!((0.01..0.12).contains(&((off - silent) as f32 / RATE as f32)), "the breath");
        let peak = |s: &[[f32; 2]]| s.iter().map(loud).fold(0.0, f32::max);
        assert!(peak(&sound[off..]) >= peak(&sound[..silent]) && peak(&sound[off..]) > 0.6);
    }
}

#[test]
fn a_bomb_follows_the_game_whatever_was_foreseen() {
    // Foreseen in 3 s, it goes off after 1; or was never foreseen: heard at
    // once. As foreseen: once, not twice. Given up: not at all.
    let play = |bomb| Moment { scene: Scene::Play, level: 1, bomb, ..Moment::default() };
    let peak = |s: &[[f32; 2]]| s.iter().map(|f| f[0].abs().max(f[1].abs())).fold(0.0, f32::max);
    for foreseen in [Some(3.0), None] {
        let mut music = Music::new(3, RATE);
        music.hear(play(true));
        listen(&mut music, 4.0);
        foreseen.into_iter().for_each(|lands_in| music.accent(Accent::Bomb { lands_in }));
        let calm = peak(&listen(&mut music, 1.0));
        music.accent(Accent::BombBurst);
        let burst = peak(&listen(&mut music, 0.08));
        assert!(burst > 0.6 && burst > calm, "foreseen {foreseen:?}: {burst} after {calm}");
    }
    let after = |told: bool| {
        let mut music = Music::new(3, RATE);
        music.hear(play(true));
        listen(&mut music, 4.0);
        music.accent(Accent::Bomb { lands_in: 0.9 });
        listen(&mut music, 0.93);
        if told {
            music.accent(Accent::BombBurst);
        }
        listen(&mut music, 1.0)
    };
    assert_eq!(after(true), after(false), "it went off twice");
    let mut music = Music::new(3, RATE);
    music.hear(play(true));
    listen(&mut music, 4.0);
    music.accent(Accent::Bomb { lands_in: 0.9 });
    listen(&mut music, 0.4);
    music.hear(play(false));
    let given_up = peak(&listen(&mut music, 1.0));
    assert!(given_up < 0.6, "{given_up}");
}

#[test]
fn a_kick_makes_room_for_itself() {
    // The chords alone, under the kicks of a crowd: up and down at each beat.
    let mut music = Music::new(1, RATE);
    for layer in Layer::ALL {
        music.set_layer(layer, if layer == Layer::Pad { 1.0 } else { 0.0 });
    }
    music.hear(Moment { scene: Scene::Play, enemies: 0.1, ..Moment::default() });
    listen(&mut music, 6.0);
    let looks: Vec<f32> = listen(&mut music, 4.0).chunks(960).map(power).collect();
    let lowest = looks.iter().copied().fold(f32::MAX, f32::min);
    let highest = looks.iter().copied().fold(0.0, f32::max);
    assert!(decibels(highest) - decibels(lowest) > 5.0, "{lowest} to {highest}");
}

#[test]
fn what_happens_while_muted_is_not_played_later() {
    let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let unmuted = |happens: bool| {
        let mut music = Music::new(1, RATE);
        music.hear(if happens { everything() } else { calm });
        listen(&mut music, 5.0);
        music.set_volume(0.0);
        listen(&mut music, 1.0);
        if happens {
            music.hear(Moment { scene: Scene::Lost, ..everything() });
            for accent in FELT.into_iter().chain([Accent::Wave, Accent::Completed]) {
                music.accent(accent);
            }
        }
        music.hear(calm);
        listen(&mut music, 1.0);
        for layer in Layer::ALL {
            music.set_layer(
                layer,
                if matches!(layer, Layer::Pad | Layer::Bass | Layer::Melody | Layer::Pulse) { 0.0 } else { 1.0 },
            );
        }
        music.set_volume(1.0);
        power(&listen(&mut music, 6.0))
    };
    assert_eq!(unmuted(false), 0.0);
    assert_eq!(unmuted(true), 0.0, "neither notes nor what still rang");
}

#[test]
fn volume_goes_down_to_silence_without_a_click() {
    let mut music = Music::new(1, RATE);
    music.hear(everything());
    listen(&mut music, 5.0);
    let steepest = |s: &[[f32; 2]]| s.windows(2).map(|w| (w[1][0] - w[0][0]).abs()).fold(0.0, f32::max);
    let before = steepest(&listen(&mut music, 1.0));
    music.set_volume(0.0);
    let fall = listen(&mut music, 1.0);
    assert!(steepest(&fall) <= before);
    assert_eq!(fall.last(), Some(&[0.0; 2]));
    assert!(listen(&mut music, 1.0).iter().all(|f| *f == [0.0; 2]));
    music.set_volume(1.0);
    assert!(power(&listen(&mut music, 1.0)) > 0.0, "it comes back");
}

#[test]
fn it_plays_at_any_rate() {
    for rate in [0, 8000, 22_050, 44_100, 96_000, 192_000] {
        let mut music = Music::new(1, rate);
        music.hear(everything());
        let frames: Vec<[f32; 2]> = (0..rate.max(8000) * 3).map(|_| music.next_frame()).collect();
        assert!(frames.iter().flatten().all(|v| v.abs() <= CEILING + 1e-3) && power(&frames) > 1e-4, "{rate} Hz");
    }
}

/// Slow: run it with `cargo test --release -p music -- --ignored`.
#[test]
#[ignore = "an hour of music: half a minute"]
fn an_hour_later_it_is_as_loud_and_as_quick() {
    let mut music = Music::new(1, RATE);
    let mut minutes = Vec::new();
    for minute in 0..60 {
        // A fight, a calm, in turn: what rings on ends in numbers too small
        // to be normal ones, which would slow it down.
        let fight = minute % 2 == 0;
        music.hear(if fight { everything() } else { Moment { scene: Scene::Play, ..Moment::default() } });
        let start = std::time::Instant::now();
        let mut sum = 0.0;
        for frame in 0..60 * RATE {
            if fight && frame % (RATE / 6) == 0 {
                Color::ALL.into_iter().for_each(|c| music.accent(Accent::Shot(c)));
            }
            let [l, r] = music.next_frame();
            assert!(l.is_finite() && r.is_finite());
            sum += l * l + r * r;
        }
        minutes.push((fight, 10.0 * (sum / (60 * RATE) as f32).log10(), start.elapsed().as_secs_f32() / 0.6));
    }
    for (minute, (fight, loud, cost)) in minutes.iter().enumerate() {
        println!("minute {minute}: fight {fight}, {loud:.1} dB, {cost:.2}% of a core");
        let (_, first, _) = minutes[2 + minute % 2];
        assert!((loud - first).abs() < 3.0, "minute {minute}: {loud} dB, {first} dB at first");
    }
}
