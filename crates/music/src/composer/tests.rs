// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::moment::{Boss, Color};
use crate::synth::Drum;

const PLAY: Moment = Moment { scene: Scene::Play, level: 1, fire: 0.0, enemies: 0.0, hull: 1.0, boss: None };

fn boss(state: BossState) -> Option<Boss> {
    Some(Boss { number: 3, state, near: 1.0, wear: 0.0 })
}

/// The notes of the next bars, each with its slot since the first.
fn bars(composer: &mut Composer, count: usize) -> Vec<(usize, Note)> {
    let mut score = Score::new();
    let mut notes = Vec::new();
    for slot in 0..count * BAR {
        composer.play(&mut score);
        notes.extend(score.cues().filter_map(|c| match c {
            Cue::Play(note) => Some((slot, note)),
            Cue::LetGo(_) => None,
        }));
        score.clear();
    }
    notes
}

fn hearing(moment: Moment) -> Composer {
    let mut composer = Composer::new(5);
    composer.hear(moment);
    composer
}

/// How many notes each layer plays over 16 bars, once settled.
fn counts(moment: Moment) -> [usize; LAYERS] {
    let mut composer = hearing(moment);
    bars(&mut composer, 8);
    let mut counts = [0; LAYERS];
    for (_, note) in bars(&mut composer, 16) {
        counts[note.instrument.layer() as usize] += 1;
    }
    counts
}

#[test]
fn the_calm_has_no_beat_and_more_rests_than_notes() {
    let counts = counts(PLAY);
    for layer in [Layer::Enemies, Layer::Shots, Layer::Boss, Layer::Accents] {
        assert_eq!(counts[layer as usize], 0, "{layer:?}");
    }
    assert!((16..100).contains(&counts[Layer::Melody as usize]), "{counts:?}");
}

#[test]
fn enemies_thicken_the_beat_step_by_step() {
    let played: Vec<usize> = [0.0, 0.1, 0.3, 0.5, 0.7, 1.0]
        .map(|enemies| counts(Moment { enemies, ..PLAY })[Layer::Enemies as usize])
        .to_vec();
    assert_eq!(played[0], 0);
    assert!(played.windows(2).all(|w| w[1] > w[0] + 10), "{played:?}");
}

#[test]
fn the_beat_goes_with_the_last_enemy() {
    let mut composer = hearing(Moment { enemies: 1.0, ..PLAY });
    bars(&mut composer, 4);
    composer.hear(PLAY);
    let left = bars(&mut composer, 4);
    assert!(left.iter().all(|(_, n)| n.instrument.layer() != Layer::Enemies));
}

#[test]
fn each_source_is_heard_on_its_own_layer() {
    let calm = counts(PLAY);
    let enemies = counts(Moment { enemies: 0.8, ..PLAY });
    let fight = counts(Moment { boss: boss(BossState::Fighting), ..PLAY });
    let only = |c: [usize; LAYERS], layer: Layer| c[layer as usize] > 0 && calm[layer as usize] == 0;
    assert!(only(enemies, Layer::Enemies) && !only(enemies, Layer::Boss) && !only(enemies, Layer::Shots));
    assert!(only(fight, Layer::Boss) && !only(fight, Layer::Enemies) && !only(fight, Layer::Shots));
}

#[test]
fn a_shot_plays_its_color_on_the_next_sixteenth_from_high_to_low() {
    let mut lowest = [0; 4];
    for (k, color) in Color::ALL.into_iter().enumerate() {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 4);
        let mut pitches = Vec::new();
        for _ in 0..200 {
            composer.accent(Accent::Shot(color));
            let mut score = Score::new();
            (0..2).for_each(|_| composer.play(&mut score));
            let notes: Vec<Note> =
                score.cues().filter_map(|c| if let Cue::Play(n) = c { Some(n) } else { None }).collect();
            let shot = notes.iter().find(|n| n.instrument == Instrument::Shot(color));
            // A long burst drops some, but never the first.
            assert!(shot.is_some() || !pitches.is_empty(), "{color:?} not heard at once");
            pitches.extend(shot.map(|n| n.pitch));
        }
        assert!(pitches.len() > 100, "{color:?}: {} notes", pitches.len());
        lowest[k] = *pitches.iter().min().unwrap();
    }
    assert!(lowest.windows(2).all(|w| w[0] > w[1]), "{lowest:?}");
}

#[test]
fn held_fire_gets_softer() {
    let mut composer = hearing(PLAY);
    let mut loudness = |bars: usize| {
        let mut total = 0.0;
        for _ in 0..bars * BAR / 2 {
            composer.accent(Accent::Shot(Color::Blue));
            let mut score = Score::new();
            (0..2).for_each(|_| composer.play(&mut score));
            total += score
                .cues()
                .filter_map(|c| match c {
                    Cue::Play(n) if n.instrument == Instrument::Shot(Color::Blue) => Some(n.velocity),
                    _ => None,
                })
                .sum::<f32>();
        }
        total / bars as f32
    };
    let first = loudness(1);
    loudness(8);
    let later = loudness(4);
    assert!(later < 0.7 * first && later > 0.25 * first, "{first} then {later}");
}

#[test]
fn a_boss_brings_its_scale_and_its_theme_at_the_next_bar() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 3);
    composer.hear(Moment { boss: boss(BossState::Fighting), ..PLAY });
    let notes = bars(&mut composer, 5);
    assert_eq!(composer.now.key.scale, crate::theme::BossTheme::new(3).scale);
    let first = |f: fn(&Instrument) -> bool| notes.iter().find(|(_, n)| f(&n.instrument)).map(|(slot, _)| slot / BAR);
    assert_eq!(first(|i| *i == Instrument::Drum(Drum::Boom)), Some(0));
    assert_eq!(first(|i| matches!(i, Instrument::Lead(_))), Some(1), "after a bar of drums");
}

#[test]
fn a_warning_climbs_a_strike_falls_once_and_a_stun_stops_the_drum() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 2);
    composer.hear(Moment { boss: boss(BossState::Warning), ..PLAY });
    let climb: Vec<i32> = bars(&mut composer, 1)
        .iter()
        .filter(|(_, n)| n.instrument == Instrument::Tremolo)
        .map(|(_, n)| n.pitch)
        .collect();
    assert!(climb.len() == 16 && climb[..8].windows(2).all(|w| w[1] > w[0]), "{climb:?}");
    composer.hear(Moment { boss: boss(BossState::Striking), ..PLAY });
    let stabs = bars(&mut composer, 1);
    let stabs = stabs.iter().filter(|(_, n)| n.instrument == Instrument::Stab);
    assert!(stabs.clone().count() == 3 && stabs.clone().all(|(slot, _)| *slot == 0), "one chord, at once");
    composer.hear(Moment { boss: boss(BossState::Stunned), ..PLAY });
    let stun = bars(&mut composer, 1);
    assert!(stun.iter().all(|(_, n)| n.instrument != Instrument::Drum(Drum::Boom)));
    assert!(stun.iter().any(|(_, n)| n.instrument == Instrument::Trill));
}

#[test]
fn a_boss_beaten_leaves_a_bright_calm() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 6);
    composer.hear(Moment { boss: boss(BossState::Beaten), ..PLAY });
    let after = bars(&mut composer, 6);
    assert_eq!(composer.now.key.scale, IONIAN);
    assert!(after.iter().all(|(_, n)| n.instrument.layer() != Layer::Boss));
    bars(&mut composer, RELIEF_BARS as usize);
    assert_eq!(composer.now.mood, Mood::Calm);
}

#[test]
fn the_tempo_never_jumps_and_rises_with_each_danger() {
    let settled = |moment| {
        let mut composer = hearing(moment);
        for _ in 0..30 {
            let before = composer.tempo;
            bars(&mut composer, 1);
            assert!((composer.tempo / before).max(before / composer.tempo) <= TEMPO_CHANGE + 1e-4);
        }
        composer.tempo
    };
    let (calm, enemies) = (settled(PLAY), settled(Moment { enemies: 1.0, ..PLAY }));
    let fight = settled(Moment { boss: boss(BossState::Fighting), ..PLAY });
    assert!(enemies > calm + 10.0 && fight > calm + 10.0, "{calm}, {enemies}, {fight}");
}

#[test]
fn every_note_is_in_the_key_of_its_bar() {
    let mut composer = hearing(PLAY);
    for bar in 0..600u32 {
        let enemies = (bar % 7) as f32 / 6.0;
        let state = [None, boss(BossState::Fighting), boss(BossState::Warning), None][bar as usize / 9 % 4];
        composer.hear(Moment { enemies, boss: state, level: bar / 40, ..PLAY });
        composer.accent(Accent::Shot(Color::ALL[bar as usize % 4]));
        composer.accent(Accent::Broken(Color::Green));
        for (_, note) in bars(&mut composer, 1) {
            let key = composer.now.key;
            // Drums have no key; a held chord is that of its own bar.
            if !matches!(note.instrument, Instrument::Drum(_)) {
                let above = (note.pitch - key.root).rem_euclid(12);
                assert!(key.scale.contains(&above) || note.instrument == Instrument::Bass, "bar {bar}: {note:?}");
                assert!((28..100).contains(&note.pitch), "bar {bar}: {note:?}");
            }
        }
    }
}

#[test]
fn an_hour_of_calm_never_plays_the_same_eight_bars_twice() {
    let mut composer = hearing(PLAY);
    let mut seen = std::collections::HashSet::new();
    // 1260 bars at 84 beats a minute.
    for part in 0..157 {
        let notes: Vec<(usize, i32)> = bars(&mut composer, 8)
            .into_iter()
            .filter(|(_, n)| n.instrument.layer() == Layer::Melody)
            .map(|(slot, n)| (slot, n.pitch))
            .collect();
        assert!(seen.insert(notes), "bars {} and on came back", 8 * part);
    }
}

#[test]
fn the_melody_brings_its_motifs_back() {
    // Not drawn anew for ever: the same rhythm is heard several times.
    let mut composer = hearing(PLAY);
    let mut rhythms = std::collections::HashMap::new();
    for _ in 0..32 {
        let loud = bars(&mut composer, 2).into_iter().filter(|(_, n)| {
            n.instrument.layer() == Layer::Melody && n.velocity > 0.4 // not the chord's stray notes
        });
        *rhythms.entry(loud.map(|(slot, _)| slot).collect::<Vec<_>>()).or_insert(0) += 1;
    }
    rhythms.remove(&vec![]);
    assert!(rhythms.values().any(|&times| times >= 4), "{rhythms:?}");
}

#[test]
fn a_state_that_changes_all_the_time_floods_nothing() {
    let mut composer = Composer::new(9);
    let mut rng = Rng::new(9);
    let states = [
        BossState::Asleep,
        BossState::Fighting,
        BossState::Warning,
        BossState::Striking,
        BossState::Stunned,
        BossState::Beaten,
    ];
    let mut score = Score::new();
    let mut notes = 0;
    for _ in 0..50 * BAR {
        composer.hear(Moment {
            scene: rng.pick(&[Scene::Play, Scene::Play, Scene::Menu, Scene::Paused, Scene::Lost]),
            level: rng.below(1000) as u32,
            fire: f32::NAN,
            enemies: rng.around() * 3.0,
            hull: rng.unit(),
            boss: Some(Boss { number: rng.below(4) as u32, state: rng.pick(&states), near: f32::INFINITY, wear: -1.0 }),
        });
        for color in Color::ALL {
            composer.accent(Accent::Shot(color));
            composer.accent(Accent::Broken(color));
        }
        composer.accent(Accent::Hit);
        composer.play(&mut score);
        let count = score.cues().count();
        assert!(count < 40, "{count} at once");
        notes += count;
        score.clear();
    }
    assert!(notes / 50 < 250, "{} a bar", notes / 50);
}

#[test]
fn many_enemies_at_once_come_in_over_a_few_bars() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 2);
    composer.hear(Moment { enemies: 1.0, ..PLAY });
    let mut played = Vec::new();
    for _ in 0..4 {
        let notes = bars(&mut composer, 1);
        played.push(notes.iter().filter(|(_, n)| n.instrument.layer() == Layer::Enemies).count());
    }
    assert!(played[0] > 0 && played[0] < played[1] && played[1] < played[2], "{played:?}");
}

#[test]
fn a_boss_left_behind_falls_silent_and_sings_again() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 7);
    let near = |state, near| Moment { boss: boss(state).map(|b| Boss { near, ..b }), ..PLAY };
    let fights = |notes: &[(usize, Note)]| {
        notes.iter().any(|(_, n)| matches!(n.instrument, Instrument::Lead(_) | Instrument::Drum(Drum::Boom)))
    };
    composer.hear(near(BossState::Asleep, 0.0));
    assert_eq!(composer.levels()[Layer::Boss as usize], 0.0, "its layer goes down at once");
    bars(&mut composer, 1);
    assert!(!fights(&bars(&mut composer, 8)));
    assert_eq!(composer.now.mood, Mood::Calm);
    composer.hear(near(BossState::Fighting, 1.0));
    assert!(fights(&bars(&mut composer, 3)));
}

#[test]
fn the_fall_of_the_lost_ends_before_the_player_is_back() {
    for danger in [0.0, 1.0] {
        for late in 0..BAR {
            let mut composer = hearing(Moment { enemies: danger, ..PLAY });
            bars(&mut composer, 12);
            let mut score = Score::new();
            (0..late).for_each(|_| composer.play(&mut score));
            score.clear();
            composer.hear(Moment { scene: Scene::Lost, hull: 0.0, ..PLAY });
            let (mut time, mut last, mut notes) = (0.0, 0.0, 0);
            while time < 6.0 {
                composer.play(&mut score);
                let chimes = |c| matches!(c, Cue::Play(n) if n.instrument == Instrument::Chime);
                if score.cues().any(chimes) {
                    (last, notes) = (time, notes + 1);
                }
                score.clear();
                time += composer.slot_seconds();
            }
            assert!(notes == 4 && last < 1.5, "{notes} notes, the last after {last} s");
        }
    }
}

#[test]
fn the_player_back_hears_nothing_more_of_its_loss() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 4);
    composer.hear(Moment { scene: Scene::Lost, hull: 0.0, ..PLAY });
    let mut score = Score::new();
    (0..6).for_each(|_| composer.play(&mut score));
    composer.hear(PLAY);
    assert!(bars(&mut composer, 4).iter().all(|(_, n)| n.instrument.layer() != Layer::Accents));
}

#[test]
fn a_pause_during_the_loss_does_not_play_it_again() {
    let lost = Moment { scene: Scene::Lost, hull: 0.0, ..PLAY };
    let falls = |notes: &[(usize, Note)]| notes.iter().filter(|(_, n)| n.instrument.layer() == Layer::Accents).count();
    for screen in [Scene::Paused, Scene::Menu] {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 4);
        composer.hear(lost);
        assert!(falls(&bars(&mut composer, 1)) > 0);
        composer.hear(Moment { scene: screen, ..lost });
        bars(&mut composer, 1);
        composer.hear(lost);
        assert_eq!(falls(&bars(&mut composer, 2)), 0, "after {screen:?}");
        // Back, then lost again: that is another loss.
        composer.hear(PLAY);
        bars(&mut composer, 1);
        composer.hear(lost);
        assert!(falls(&bars(&mut composer, 1)) > 0);
    }
}
