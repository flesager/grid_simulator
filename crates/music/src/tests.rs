// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::rng::Rng;

const RATE: u32 = 48_000;

/// Everything at once: both cannons and an exchanger, enemies all around, a
/// boss, the heart.
fn everything() -> Moment {
    let boss = Boss { number: 7, state: BossState::Fighting, near: 1.0, wear: 0.9 };
    Moment { scene: Scene::Play, level: 3, fire: 1.0, enemies: 1.0, hull: 0.1, boss: Some(boss) }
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
        10.0 * power(&sound).log10()
    };
    let play = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let calm = loud(play, false);
    assert!(loud(Moment { fire: 0.6, ..play }, true) > calm + 1.5);
    assert!(loud(Moment { enemies: 1.0, ..play }, false) > calm + 3.0);
    assert!(loud(Moment { boss: everything().boss, ..play }, false) > calm + 3.0);
}

#[test]
fn whatever_happens_it_stays_under_the_ceiling() {
    let mut music = Music::new(3, RATE);
    let mut rng = Rng::new(3);
    let states = [BossState::Fighting, BossState::Warning, BossState::Striking, BossState::Stunned, BossState::Asleep];
    // A minute held still, then one where everything changes at each tick.
    for tick in 0..2 * 60 * 180 {
        let mut moment = everything();
        if tick > 60 * 180 {
            moment.boss = moment.boss.map(|b| Boss { state: rng.pick(&states), ..b });
            moment.scene = rng.pick(&[Scene::Play, Scene::Paused, Scene::Menu, Scene::Lost]);
            moment.enemies = rng.unit();
            moment.level = rng.below(20) as u32;
        }
        music.hear(moment);
        for color in Color::ALL {
            music.accent(Accent::Shot(color));
            music.accent(Accent::Broken(color));
        }
        music.accent(Accent::Hit);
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
fn largest_rise(before: Moment, after: Moment, shots: bool) -> f32 {
    let rise = |seed: u8| {
        // Each seed with another boss.
        let of = |m: Moment| Moment { boss: m.boss.map(|b| Boss { number: 1 + u32::from(seed), ..b }), ..m };
        let (before, after) = (of(before), of(after));
        let mut music = Music::new(u64::from(seed), RATE);
        music.hear(before);
        listen(&mut music, 12.0 + 0.37 * f32::from(seed));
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
    (0..10).map(rise).fold(0.0, f32::max)
}

#[test]
fn no_change_startles() {
    let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let boss = |state| Moment { boss: everything().boss.map(|b| Boss { state, wear: 0.0, ..b }), ..calm };
    let many = Moment { enemies: 1.0, ..calm };
    let fight = Moment { fire: 0.8, enemies: 1.0, ..boss(BossState::Fighting) };
    let paused = Moment { scene: Scene::Paused, ..fight };
    // The calm itself, note by note, goes up by 6 or so.
    let changes = [
        ("a boss wakes", largest_rise(boss(BossState::Asleep), boss(BossState::Fighting), false)),
        ("many enemies at once", largest_rise(calm, many, false)),
        ("a fight goes on after a pause", largest_rise(paused, fight, true)),
    ];
    assert!(changes.iter().all(|c| c.1 < 8.5), "{changes:?} dB in half a second");
}

/// The loudness of these layers alone over the next seconds, in decibels.
fn loudness_of(music: &mut Music, layers: &[Layer], seconds: f32) -> f32 {
    for layer in Layer::ALL {
        music.set_layer(layer, if layers.contains(&layer) { 1.0 } else { 0.0 });
    }
    decibels(power(&listen(music, seconds)))
}

#[test]
fn a_warning_and_a_strike_are_as_loud_at_the_start_of_a_fight_as_later() {
    let play = |state| {
        let boss = Some(Boss { number: 1, state, near: 1.0, wear: 0.0 });
        Moment { scene: Scene::Play, level: 2, boss, ..Moment::default() }
    };
    // How loud they are, so long after `before` gave way to the fight.
    let signals = |seed, before: Moment, after: f32| {
        let mut music = Music::new(seed, RATE);
        let only = [Layer::Signals];
        music.hear(Moment { scene: Scene::Play, ..before });
        loudness_of(&mut music, &only, 9.0);
        music.hear(before);
        loudness_of(&mut music, &only, 3.0);
        music.hear(play(BossState::Fighting));
        loudness_of(&mut music, &only, after);
        music.hear(play(BossState::Warning));
        let warning = loudness_of(&mut music, &only, 0.9);
        music.hear(play(BossState::Striking));
        [warning, loudness_of(&mut music, &only, 0.6)]
    };
    let paused = Moment { scene: Scene::Paused, ..play(BossState::Fighting) };
    for seed in 0..6 {
        let later = signals(seed, play(BossState::Asleep), 20.0);
        for (when, at) in [
            ("2.5 s after it wakes", signals(seed, play(BossState::Asleep), 2.5)),
            ("just after a pause", signals(seed, paused, 0.1)),
        ] {
            let quieter = [later[0] - at[0], later[1] - at[1]];
            assert!(quieter.iter().all(|&q| q < 2.5), "{when}: {quieter:?} dB quieter, seed {seed}");
        }
    }
}

#[test]
fn a_few_enemies_are_heard_within_five_seconds() {
    let calm = Moment { scene: Scene::Play, level: 1, ..Moment::default() };
    let (mut soon, mut settled) = (0.0, 0.0);
    for seed in 0..8u8 {
        let mut music = Music::new(u64::from(seed), RATE);
        music.hear(calm);
        loudness_of(&mut music, &[Layer::Enemies], 8.0 + 0.37 * f32::from(seed));
        // Three far away, their pressure rising as the game tells it.
        for tenth in 0..50u8 {
            let enemies = 0.23 * (1.0 - (-f32::from(tenth) / 5.0).exp());
            music.hear(Moment { enemies, ..calm });
            listen(&mut music, 0.1);
        }
        soon += power(&listen(&mut music, 2.8));
        listen(&mut music, 12.0);
        settled += power(&listen(&mut music, 3.0 * 2.8));
    }
    let short = decibels(settled) - decibels(soon);
    assert!(short < 1.5, "{short} dB under their level");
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
    assert!(near > quiet, "three enemies near: {near}, calm: {quiet}");
    let far = loud(Moment { enemies: 0.23, ..calm }, Some(Layer::Enemies));
    assert!(far > quiet - 10.0, "three enemies far: {far}, calm: {quiet}");
    let heart = loud(Moment { hull: 0.2, ..calm }, Some(Layer::Accents));
    assert!(heart > quiet - 14.0, "the heart: {heart}, calm: {quiet}");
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
            for accent in [Accent::Hit, Accent::Wave, Accent::Completed, Accent::Shot(Color::Red)] {
                music.accent(accent);
            }
        }
        music.hear(calm);
        listen(&mut music, 1.0);
        for layer in Layer::ALL {
            music.set_layer(layer, if matches!(layer, Layer::Pad | Layer::Bass | Layer::Melody) { 0.0 } else { 1.0 });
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
