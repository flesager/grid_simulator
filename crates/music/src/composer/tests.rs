// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use crate::moment::{Color, Ringing};
use crate::theme::BossTheme;

const PLAY: Moment = Moment {
    scene: Scene::Play,
    level: 1,
    fire: 0.0,
    enemies: 0.0,
    hull: 1.0,
    boss: None,
    ringing: None,
    bomb: false,
    song: [1.0; 4],
};

fn boss(state: BossState) -> Option<Boss> {
    Some(Boss { number: 3, state, near: 1.0, wear: 0.0 })
}

/// All that the next slots ask for, each with its slot.
fn cues(composer: &mut Composer, count: usize) -> Vec<(usize, Cue)> {
    let mut score = Score::new();
    let mut cues = Vec::new();
    for slot in 0..count {
        composer.play(&mut score);
        cues.extend(score.cues().map(|c| (slot, c)));
        score.clear();
    }
    cues
}

fn slots(composer: &mut Composer, count: usize) -> Vec<(usize, Note)> {
    let notes = cues(composer, count).into_iter();
    notes.filter_map(|(slot, c)| if let Cue::Play(note) = c { Some((slot, note)) } else { None }).collect()
}

/// Something happens: what is heard of it at once.
fn happens(composer: &mut Composer, accent: Accent) -> Vec<Note> {
    let mut score = Score::new();
    composer.accent(accent, &mut score);
    score.cues().filter_map(|c| if let Cue::Play(note) = c { Some(note) } else { None }).collect()
}

fn ringing(color: Color, wear: f32) -> Option<Ringing> {
    Some(Ringing { color, strength: 1.0, wear })
}

/// The notes of the next bars, each with its slot since the first.
fn bars(composer: &mut Composer, count: usize) -> Vec<(usize, Note)> {
    slots(composer, count * BAR)
}

/// A composer hearing that.
fn hearing(moment: Moment) -> Composer {
    let mut composer = Composer::new(5);
    composer.hear(moment);
    composer
}

fn is(drum: Drum) -> impl Fn(&(usize, Note)) -> bool {
    move |(_, n)| n.instrument == Instrument::Drum(drum)
}

fn on(layer: Layer) -> impl Fn(&(usize, Note)) -> bool {
    move |(_, n)| n.layer == layer
}

fn count(notes: &[(usize, Note)], what: impl Fn(&(usize, Note)) -> bool) -> usize {
    notes.iter().filter(|n| what(n)).count()
}

#[test]
fn the_calm_has_a_light_pulse_that_never_stops() {
    let mut composer = hearing(PLAY);
    for bar in 0..64 {
        let notes = bars(&mut composer, 1);
        for layer in [Layer::Enemies, Layer::Shots, Layer::Boss, Layer::Accents] {
            assert_eq!(count(&notes, on(layer)), 0, "{layer:?}");
        }
        assert_eq!(count(&notes, is(Drum::Kick)) + count(&notes, is(Drum::Snare)), 0, "too much");
        // In each half of each bar: drums, and notes.
        for half in 0..2 {
            let here = |n: &(usize, Note)| n.0 / (BAR / 2) == half;
            let drums = count(&notes, |n| here(n) && n.1.layer == Layer::Pulse);
            let tune = count(&notes, |n| here(n) && n.1.layer == Layer::Melody);
            assert!(drums >= 3 && tune >= 1, "bar {bar}: {drums} drums, {tune} notes");
        }
    }
}

#[test]
fn each_step_of_the_enemies_adds_a_part() {
    let mut before: Vec<Instrument> = Vec::new();
    let mut hits = 0;
    for (step, enemies) in [0.0, 0.08, 0.21, 0.38, 0.52, 0.85].into_iter().enumerate() {
        let mut composer = Composer::new(5);
        composer.hear(Moment { enemies, ..PLAY });
        bars(&mut composer, 8);
        // Between the fills, which have drums of their own.
        let notes = bars(&mut composer, 16);
        let notes: Vec<_> = notes.into_iter().filter(|n| n.0 / BAR % 4 != 3).collect();
        let mut parts: Vec<Instrument> = Vec::new();
        for (_, n) in notes.iter().filter(|n| on(Layer::Enemies)(n)) {
            if !parts.contains(&n.instrument) {
                parts.push(n.instrument);
            }
        }
        let now = count(&notes, on(Layer::Enemies)) + count(&notes, on(Layer::Bass));
        assert!(now > hits, "step {step}: {now} notes, {hits} before");
        assert!(parts.len() > before.len() || step == 0, "step {step}: {before:?}, then {parts:?}");
        (before, hits) = (parts, now);
    }
    assert!(before.contains(&Instrument::Lead) && before.contains(&Instrument::Stab), "{before:?}");
}

#[test]
fn the_first_enemy_brings_the_kick_at_the_next_beat() {
    for late in 0..BAR {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 4);
        slots(&mut composer, late);
        composer.hear(Moment { enemies: 0.08, ..PLAY });
        let notes = slots(&mut composer, BAR + BEAT);
        let first = notes.iter().find(|n| on(Layer::Enemies)(n)).expect("something").0;
        assert_eq!(first, (BEAT - late % BEAT) % BEAT, "on the next beat");
        assert!(count(&notes, is(Drum::Kick)) >= 2, "the beat is there within a bar");
    }
}

#[test]
fn the_beat_goes_with_the_last_enemy() {
    let mut composer = hearing(Moment { enemies: 1.0, ..PLAY });
    bars(&mut composer, 4);
    slots(&mut composer, 5);
    composer.hear(PLAY);
    slots(&mut composer, BAR - 5);
    let left = bars(&mut composer, 4);
    assert_eq!(count(&left, on(Layer::Enemies)), 0, "within a bar");
    assert!(count(&left, on(Layer::Pulse)) > 0, "the calm's pulse takes over");
}

#[test]
fn many_enemies_at_once_come_in_beat_after_beat() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 2);
    composer.hear(Moment { enemies: 1.0, ..PLAY });
    let steps: Vec<usize> = (0..6)
        .map(|_| {
            slots(&mut composer, BEAT);
            composer.enemies.step()
        })
        .collect();
    assert_eq!(steps, [1, 2, 3, 4, 5, 5]);
}

#[test]
fn each_source_is_heard_on_its_own_layer() {
    let counts = |moment: Moment| {
        let mut composer = hearing(moment);
        bars(&mut composer, 8);
        let notes = bars(&mut composer, 16);
        Layer::ALL.map(|layer| count(&notes, on(layer)))
    };
    let only = |c: [usize; LAYERS], layer: Layer| {
        [Layer::Enemies, Layer::Shots, Layer::Boss].into_iter().all(|l| (c[l as usize] > 0) == (l == layer))
    };
    assert!(only(counts(Moment { enemies: 0.8, ..PLAY }), Layer::Enemies));
    assert!(only(counts(Moment { boss: boss(BossState::Fighting), ..PLAY }), Layer::Boss));
}

#[test]
fn a_single_shot_plays_its_color_on_the_next_sixteenth_from_high_to_low() {
    let mut lowest = [0; 4];
    for (k, color) in Color::ALL.into_iter().enumerate() {
        let mut composer = Composer::new(5);
        composer.hear(PLAY);
        bars(&mut composer, 4);
        let mut pitches = Vec::new();
        for shot in 0..60 {
            // Now on a sixteenth, now between two; far apart.
            happens(&mut composer, Accent::Shot(color));
            let notes = slots(&mut composer, SIXTEENTH);
            let notes: Vec<i32> =
                notes.iter().filter(|(_, n)| n.instrument == Instrument::Shot(color)).map(|(_, n)| n.pitch).collect();
            assert_eq!(notes.len(), 1, "{color:?}, shot {shot}");
            pitches.extend(notes);
            let after = slots(&mut composer, 2 * BAR + 1);
            assert_eq!(count(&after, on(Layer::Shots)), 0, "a shot alone is a note alone");
        }
        lowest[k] = *pitches.iter().min().unwrap();
    }
    assert!(lowest.windows(2).all(|w| w[0] > w[1]), "{lowest:?}");
}

/// Fires that color as held in the game for so many bars: what it plays.
fn hold(composer: &mut Composer, color: Color, every: f32, count: usize) -> Vec<(usize, Note)> {
    let (mut time, mut next) = (0.0, 0.0);
    let mut notes = Vec::new();
    for slot in 0..count * BAR {
        if time >= next {
            happens(composer, Accent::Shot(color));
            next += every;
        }
        notes.extend(slots(composer, 1).into_iter().map(|(_, n)| (slot, n)).filter(on(Layer::Shots)));
        time += composer.slot_seconds();
    }
    notes
}

#[test]
fn held_fire_is_a_sequence_in_time_with_the_beat() {
    for (color, every) in [(Color::Blue, 1.0 / 6.0), (Color::Green, 1.0 / 6.0), (Color::Red, 0.49)] {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 4);
        // Two bars of the same sequence, whatever the cannon's own pace.
        let notes = hold(&mut composer, color, every, 3);
        let bar = |k| notes.iter().filter(|n| n.0 / BAR == k).map(|n| n.0 % BAR).collect::<Vec<_>>();
        assert_eq!(bar(1), bar(2), "{color:?}");
        assert!(bar(1).len() >= 6 && bar(1).iter().all(|n| n.is_multiple_of(SIXTEENTH)), "{color:?}");
        // Released, it stops within three beats.
        slots(&mut composer, 3 * BEAT);
        assert_eq!(count(&bars(&mut composer, 2), on(Layer::Shots)), 0, "{color:?}");
    }
}

#[test]
fn held_fire_gets_softer() {
    let mut composer = hearing(PLAY);
    let mut loudness = |bars: usize| {
        let notes = hold(&mut composer, Color::Blue, 1.0 / 6.0, bars);
        notes.iter().map(|(_, n)| n.velocity).sum::<f32>() / bars as f32
    };
    let first = loudness(1);
    loudness(12);
    let later = loudness(4);
    assert!(later < 0.9 * first && later > 0.5 * first, "{first} then {later}");
}

#[test]
fn a_boss_wakes_with_a_blow_then_its_beat_drops_a_bar_later() {
    for late in [0, 3, 17, 31] {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 3);
        slots(&mut composer, late);
        composer.hear(Moment { boss: boss(BossState::Fighting), ..PLAY });
        let breath = bars(&mut composer, 1);
        assert_eq!(count(&breath[..1.max(breath.len())], is(Drum::Impact)), 1);
        assert_eq!(count(&breath, is(Drum::Riser)), 1, "something rises");
        let beats = |n: &(usize, Note)| is(Drum::Kick)(n) || is(Drum::Thump)(n) || on(Layer::Bass)(n);
        assert_eq!(count(&breath, beats), 0, "the beat holds its breath");
        let fight = bars(&mut composer, 4);
        assert_eq!(composer.now.key.scale, BossTheme::new(3).scale);
        for drum in [Drum::Kick, Drum::Crash] {
            let first = fight.iter().find(|n| is(drum)(n)).map(|n| n.0);
            assert_eq!(first, Some(0), "{drum:?} on the drop, {late} slots late");
        }
        assert!(fight.iter().any(|(_, n)| n.instrument == Instrument::BossRiff));
        let sings = |(slot, n): &(usize, Note)| *slot >= 2 * BAR && n.instrument == Instrument::BossLead(0);
        assert!(count(&fight, sings) > 0, "the theme, after two bars");
    }
}

#[test]
fn a_strike_is_the_first_beat_of_a_bar_whenever_it_falls() {
    for warning in [20, 37, 50, 90] {
        let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
        bars(&mut composer, 4);
        composer.hear(Moment { boss: boss(BossState::Warning), ..PLAY });
        let climb = slots(&mut composer, warning);
        assert_eq!(count(&climb, is(Drum::Kick)), 0, "the beat waits");
        let roll: Vec<f32> = climb.iter().filter(|n| is(Drum::Snare)(n)).map(|(_, n)| n.velocity).collect();
        assert!(roll.len() >= 8 && roll[0] < 0.7 * roll[roll.len() - 2], "louder: {roll:?}");
        let siren = climb.iter().find(|(_, n)| n.instrument == Instrument::Siren).expect("a siren").1;
        assert!(siren.from < siren.pitch, "it climbs");
        composer.hear(Moment { boss: boss(BossState::Striking), ..PLAY });
        let blow = bars(&mut composer, 1);
        for drum in [Drum::Impact, Drum::Crash, Drum::Kick] {
            assert!(blow.iter().any(|n| n.0 == 0 && is(drum)(n)), "{drum:?} at once");
        }
        assert_eq!(composer.now.slot, 0, "the bar started with it");
    }
}

#[test]
fn stunned_a_boss_is_half_as_fast() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 4);
    let fight = count(&bars(&mut composer, 2), is(Drum::Kick));
    composer.hear(Moment { boss: boss(BossState::Stunned), ..PLAY });
    let stun = bars(&mut composer, 2);
    let kicks = count(&stun, is(Drum::Kick));
    assert!(kicks > 0 && 2 * kicks <= fight, "{kicks} kicks, {fight} before");
    assert!(stun.iter().any(|(_, n)| n.instrument == Instrument::Trill));
}

#[test]
fn bosses_that_follow_each_other_share_neither_drums_nor_riff() {
    let played = |number| {
        let mut composer = Composer::new(5);
        let boss = Some(Boss { number, state: BossState::Fighting, near: 1.0, wear: 0.0 });
        composer.hear(Moment { boss, ..PLAY });
        bars(&mut composer, 2);
        let notes = bars(&mut composer, 1);
        let places =
            |what: &dyn Fn(&(usize, Note)) -> bool| notes.iter().filter(|n| what(n)).map(|n| n.0).collect::<Vec<_>>();
        (places(&is(Drum::Kick)), places(&|(_, n)| n.instrument == Instrument::BossRiff))
    };
    for number in 1..10 {
        let (one, next) = (played(number), played(number + 1));
        assert!(one.0 != next.0 && one.1 != next.1, "bosses {number} and {}", number + 1);
    }
}

#[test]
fn a_boss_beaten_leaves_a_bright_calm() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 6);
    composer.hear(Moment { boss: boss(BossState::Beaten), ..PLAY });
    let after = bars(&mut composer, 6);
    assert_eq!(count(&after, is(Drum::Impact)), 1, "a last blow");
    assert_eq!(composer.now.key.scale, RELIEF_SCALE);
    assert_eq!(count(&after, on(Layer::Boss)), 0);
    bars(&mut composer, RELIEF_BARS as usize);
    assert_eq!(composer.now.mood, Mood::Calm);
}

#[test]
fn the_tempo_never_jumps_and_rises_with_each_danger() {
    let settled = |moment| {
        let mut composer = Composer::new(5);
        composer.hear(moment);
        for _ in 0..30 {
            let before = composer.tempo;
            bars(&mut composer, 1);
            assert!((composer.tempo / before).max(before / composer.tempo) <= TEMPO_CHANGE + 1e-4);
        }
        composer.tempo
    };
    let (calm, enemies) = (settled(PLAY), settled(Moment { enemies: 1.0, ..PLAY }));
    let fight = settled(Moment { boss: boss(BossState::Fighting), ..PLAY });
    assert!(enemies > calm + 4.0 && fight > calm + 4.0, "{calm}, {enemies}, {fight}");
}

#[test]
fn swing_moves_the_second_sixteenth_and_keeps_the_time() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 8);
    let lengths: Vec<f32> = (0..BAR)
        .map(|_| {
            slots(&mut composer, 1);
            composer.slot_seconds()
        })
        .collect();
    let (bar, even) = (lengths.iter().sum::<f32>(), 240.0 / composer.tempo);
    assert!((bar - even).abs() < 1e-3, "a bar of {bar} s, not {even}");
    assert!((lengths[0] / lengths[2] - (1.0 + SWING) / (1.0 - SWING)).abs() < 1e-3);
}

#[test]
fn every_note_is_in_the_key_of_its_bar() {
    let mut composer = hearing(PLAY);
    for bar in 0..600u32 {
        let enemies = (bar % 7) as f32 / 6.0;
        let state = [None, boss(BossState::Fighting), boss(BossState::Stunned), None][bar as usize / 9 % 4];
        composer.hear(Moment { enemies, boss: state, level: bar / 40, ringing: ringing(Color::Red, 0.8), ..PLAY });
        happens(&mut composer, Accent::Shot(Color::ALL[bar as usize % 4]));
        let color = Color::ALL[bar as usize / 3 % 4];
        let events = [
            Accent::Broken { color, size: 0.9 },
            Accent::Destroyed(color),
            Accent::ShotDown(color),
            Accent::Exchanged { from: Color::Blue, to: color },
            Accent::Torn(color),
            Accent::Trigger,
            Accent::Opened,
            Accent::Checkpoint,
        ];
        happens(&mut composer, events[bar as usize % 8]);
        for (_, note) in bars(&mut composer, 1) {
            let key = composer.now.key;
            // Drums have no key, a siren goes from one note to another.
            if !matches!(note.instrument, Instrument::Drum(_)) {
                let above = (note.pitch - key.root).rem_euclid(12);
                // The boss's drop starts a bar in the middle of ours.
                let old = composer.now.bar == 1 || composer.now.waking;
                assert!(old || key.scale.contains(&above), "bar {bar}: {note:?}, {key:?}");
                assert!((28..100).contains(&note.pitch), "bar {bar}: {note:?}");
            }
        }
    }
}

#[test]
fn an_hour_of_calm_never_plays_the_same_eight_bars_twice() {
    let mut composer = hearing(PLAY);
    let mut seen = std::collections::HashSet::new();
    // As many bars as in an hour at 170 beats a minute.
    for part in 0..2550 / 8 {
        let notes: Vec<(usize, i32)> = bars(&mut composer, 8)
            .into_iter()
            .filter(|n| on(Layer::Melody)(n))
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
        let bell = bars(&mut composer, 2).into_iter().filter(|(_, n)| n.instrument == Instrument::Bell);
        *rhythms.entry(bell.map(|(slot, _)| slot).collect::<Vec<_>>()).or_insert(0) += 1;
    }
    rhythms.remove(&vec![]);
    assert!(rhythms.values().any(|&times| times >= 3), "{rhythms:?}");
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
            ringing: Some(Ringing { color: Color::Blue, strength: f32::NAN, wear: rng.around() * 2.0 }),
            boss: Some(Boss { number: rng.below(4) as u32, state: rng.pick(&states), near: f32::INFINITY, wear: -1.0 }),
            bomb: rng.chance(0.5),
            song: [1.0; 4],
        });
        for color in Color::ALL {
            happens(&mut composer, Accent::Shot(color));
            happens(&mut composer, Accent::Broken { color, size: 1.0 });
        }
        happens(&mut composer, Accent::Hit);
        if rng.chance(0.02) {
            happens(&mut composer, Accent::Bomb { lands_in: rng.around() });
            happens(&mut composer, Accent::BombBurst);
        }
        composer.play(&mut score);
        let count = score.cues().count();
        // The most, when a bomb goes off among all the rest.
        assert!(count < 48, "{count} at once");
        notes += count;
        score.clear();
    }
    assert!(notes / 50 < 300, "{} a bar", notes / 50);
}

#[test]
fn a_pause_keeps_the_beat_and_no_suspense() {
    let mut composer = hearing(Moment { boss: boss(BossState::Warning), ..PLAY });
    bars(&mut composer, 3);
    composer.hear(Moment { scene: Scene::Paused, boss: boss(BossState::Warning), ..PLAY });
    let notes = bars(&mut composer, 2);
    assert!(count(&notes, is(Drum::Kick)) > 2, "the beat goes on");
    assert_eq!(count(&notes, |(_, n)| n.instrument == Instrument::Siren), 0);
}

#[test]
fn a_boss_left_behind_falls_silent_and_plays_again() {
    let mut composer = hearing(Moment { boss: boss(BossState::Fighting), ..PLAY });
    bars(&mut composer, 7);
    let near = |state, near| Moment { boss: boss(state).map(|b| Boss { near, ..b }), ..PLAY };
    let fights = |notes: &[(usize, Note)]| {
        notes.iter().any(|(_, n)| matches!(n.instrument, Instrument::BossLead(_) | Instrument::BossRiff))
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
fn a_loss_stops_the_music_like_a_tape_once() {
    let lost = Moment { scene: Scene::Lost, hull: 0.0, ..PLAY };
    let stops = |composer: &mut Composer, count| {
        cues(composer, count * BAR).iter().filter(|(_, c)| matches!(c, Cue::StopTape(_))).count()
    };
    for screen in [Scene::Paused, Scene::Menu] {
        let mut composer = hearing(PLAY);
        bars(&mut composer, 4);
        composer.hear(lost);
        assert_eq!(stops(&mut composer, 1), 1);
        // A pause during the loss does not play it again.
        composer.hear(Moment { scene: screen, ..lost });
        bars(&mut composer, 1);
        composer.hear(lost);
        assert_eq!(stops(&mut composer, 2), 0, "after {screen:?}");
        // Back, then lost again: that is another loss.
        composer.hear(PLAY);
        assert_eq!(count(&bars(&mut composer, 2), on(Layer::Accents)), 0, "nothing of it is left");
        composer.hear(lost);
        assert_eq!(stops(&mut composer, 1), 1);
    }
}

#[test]
fn a_gesture_has_a_touch_now_and_a_body_on_the_next_sixteenth() {
    for accent in [
        Accent::Destroyed(Color::Green),
        Accent::Broken { color: Color::Red, size: 0.5 },
        Accent::ShotDown(Color::Blue),
        Accent::Torn(Color::Blue),
        Accent::Trigger,
        Accent::Checkpoint,
    ] {
        for late in 0..8 {
            let mut composer = hearing(PLAY);
            slots(&mut composer, 2 * BAR + late);
            let touch = happens(&mut composer, accent);
            assert!(!touch.is_empty() && touch.iter().all(|n| n.layer == Layer::Touch), "{accent:?}");
            let body = slots(&mut composer, BEAT);
            let first = body.iter().find(|n| on(Layer::Accents)(n)).map(|n| n.0);
            assert_eq!(first, Some(late % SIXTEENTH), "{accent:?}, {late} slots late");
        }
    }
}

#[test]
fn enemies_destroyed_in_a_row_are_a_roll_that_climbs_and_ends() {
    let mut composer = hearing(PLAY);
    bars(&mut composer, 4);
    for _ in 0..30 {
        happens(&mut composer, Accent::Destroyed(Color::Green));
    }
    let notes = bars(&mut composer, 1);
    let roll: Vec<(usize, i32)> =
        notes.iter().filter(|(_, n)| n.instrument == Instrument::Zap).map(|(slot, n)| (*slot, n.pitch)).collect();
    assert_eq!(roll.len(), crate::tuning::ROLL, "no more than a roll: {roll:?}");
    assert!(roll.windows(2).all(|w| w[1].1 > w[0].1 && w[1].0 > w[0].0), "one at a time, higher: {roll:?}");
    // Later, it starts again from the bottom.
    bars(&mut composer, 1);
    composer.now.chord = 0;
    happens(&mut composer, Accent::Destroyed(Color::Green));
    let later = slots(&mut composer, BEAT);
    let zap = later.iter().find(|(_, n)| n.instrument == Instrument::Zap).expect("one more").1;
    assert!(zap.pitch < roll[2].1, "{} after {roll:?}", zap.pitch);
}

#[test]
fn riffs_leave_their_place_to_what_happens() {
    for moment in [Moment { enemies: 0.9, ..PLAY }, Moment { boss: boss(BossState::Fighting), ..PLAY }] {
        let mut composer = hearing(moment);
        bars(&mut composer, 4);
        for _ in 0..40 {
            slots(&mut composer, BEAT + SIXTEENTH);
            happens(&mut composer, Accent::Destroyed(Color::Blue));
            let notes = slots(&mut composer, SIXTEENTH);
            let riffs = |(_, n): &(usize, Note)| matches!(n.instrument, Instrument::Riff | Instrument::BossRiff);
            assert_eq!(count(&notes, riffs), 0);
            assert_eq!(count(&notes, |(_, n)| n.instrument == Instrument::Zap), 1);
        }
    }
}

#[test]
fn what_rings_climbs_and_thickens_until_it_gives_way() {
    let played = |wear| {
        let mut composer = hearing(Moment { ringing: ringing(Color::Green, wear), ..PLAY });
        let notes = bars(&mut composer, 2);
        let rings: Vec<i32> =
            notes.iter().filter(|(_, n)| n.instrument == Instrument::Ring).map(|(_, n)| n.pitch).collect();
        (rings.len(), rings[0])
    };
    let steps = [0.0, 0.5, 0.7, 0.95].map(played);
    assert!(steps.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 > w[0].1), "{steps:?}");
}

#[test]
fn a_blow_muffles_the_music_and_makes_it_stutter_once_a_bar() {
    let mut composer = hearing(Moment { enemies: 0.5, ..PLAY });
    bars(&mut composer, 4);
    let open = composer.music_veil();
    happens(&mut composer, Accent::Hit);
    let muffled = composer.music_veil();
    assert!(muffled.to < 700.0 && muffled.seconds < 0.02 && open.to > 15_000.0, "{open:?}, then {muffled:?}");
    let repeats = |cues: Vec<(usize, Cue)>| cues.iter().filter(|(_, c)| matches!(c, Cue::Repeat { .. })).count();
    assert_eq!(repeats(cues(&mut composer, SIXTEENTH)), 1);
    happens(&mut composer, Accent::Hit);
    assert_eq!(repeats(cues(&mut composer, SIXTEENTH)), 0, "not again");
    bars(&mut composer, 1);
    assert!(composer.music_veil().to > 15_000.0, "open again within a bar");
}

#[test]
fn the_last_point_of_the_hull_thins_the_music() {
    let from = |hull| hearing(Moment { hull, ..PLAY }).music_veil().from;
    assert_eq!(from(0.4), WIDE_OPEN.from);
    assert_eq!(from(0.2), THIN);
}

#[test]
fn a_checkpoint_brings_the_chord_home() {
    for seed in 0..20 {
        let mut composer = Composer::new(seed);
        composer.hear(PLAY);
        // Until the chord is away.
        while composer.now.chord == 0 {
            slots(&mut composer, 5);
        }
        happens(&mut composer, Accent::Checkpoint);
        slots(&mut composer, BEAT);
        assert_eq!(composer.now.chord, 0, "at the next beat");
    }
}

/// How many slots until something, and the seconds they last.
fn until(composer: &mut Composer, what: impl Fn(&(usize, Note)) -> bool) -> (usize, f32) {
    let (mut count, mut seconds) = (0, 0.0);
    while !slots(composer, 1).iter().any(&what) {
        seconds += composer.slot_seconds();
        count += 1;
        assert!(count < 1000, "never");
    }
    (count, seconds)
}

#[test]
fn a_bomb_sucks_the_beat_away_then_drops_it_with_every_color() {
    for (late, enemies) in [(0, 0.0), (5, 0.0), (17, 0.9), (30, 0.4)] {
        for state in [None, boss(BossState::Fighting)] {
            let mut composer = hearing(Moment { enemies, boss: state, ..PLAY });
            slots(&mut composer, 4 * BAR + late);
            assert!(!happens(&mut composer, Accent::Bomb { lands_in: 0.9 }).iter().any(|n| n.length > 1.0));
            let of = composer.bomb.slot_seconds().map(|s| (0.9 / s).round() as usize).expect("it gathers");
            let build = slots(&mut composer, of);
            assert_eq!(count(&build, is(Drum::Kick)) + count(&build, is(Drum::Thump)), 0, "no beat");
            for color in Color::ALL {
                let first = build.iter().find(|(_, n)| n.instrument == Instrument::Shot(color)).map(|n| n.0);
                // From the lowest to the highest.
                let gone = first.expect("every color") as f32 / of as f32;
                let quarter = 0.25 * (3 - color as usize) as f32;
                assert!((quarter - 0.02..quarter + 0.2).contains(&gone), "{color:?}: {gone}");
            }
            assert!(composer.holds_its_breath());
            assert!(composer.music_veil().from > 1000.0, "its lows are gone");
            let drop = bars(&mut composer, 2);
            for drum in [Drum::Impact, Drum::Crash, Drum::Kick] {
                assert!(drop.iter().any(|n| n.0 == 0 && is(drum)(n)), "{drum:?} at once");
            }
            assert!(count(&drop, is(Drum::Kick)) >= 7 && count(&drop, is(Drum::Ride)) > 8, "the whole beat");
            assert_eq!(composer.now.slot, 0);
            composer.hear(PLAY);
            bars(&mut composer, 1);
            assert_eq!(count(&bars(&mut composer, 2), on(Layer::Enemies)), 0, "then as things are");
        }
    }
}

#[test]
fn a_bomb_goes_off_in_time() {
    for lands_in in [0.3, 0.9, 1.234, 3.0] {
        let mut composer = hearing(PLAY);
        slots(&mut composer, 45);
        happens(&mut composer, Accent::Bomb { lands_in });
        let (_, seconds) = until(&mut composer, |(_, n)| n.layer == Layer::Signals && is(Drum::Impact)(&(0, *n)));
        assert!((seconds - lands_in).abs() < 1e-3, "{seconds} s for {lands_in}");
    }
}

#[test]
fn a_bomb_waits_during_a_pause_and_is_forgotten_with_the_ship() {
    let bombed = || {
        let mut composer = hearing(PLAY);
        slots(&mut composer, 45);
        happens(&mut composer, Accent::Bomb { lands_in: 0.9 });
        slots(&mut composer, 4);
        composer
    };
    let mut composer = bombed();
    composer.hear(Moment { scene: Scene::Paused, ..PLAY });
    assert!(slots(&mut composer, 200).is_empty());
    composer.hear(PLAY);
    let left = until(&mut composer, is(Drum::Impact)).0;
    assert!((8..16).contains(&left), "{left} slots left");
    let mut composer = bombed();
    composer.hear(Moment { scene: Scene::Lost, ..PLAY });
    composer.hear(PLAY);
    assert_eq!(count(&bars(&mut composer, 3), is(Drum::Impact)), 0);
    // Not in a menu, and one at a time.
    let mut score = Score::new();
    let mut menu = hearing(Moment { scene: Scene::Menu, ..PLAY });
    assert!(!menu.accent(Accent::Bomb { lands_in: 0.9 }, &mut score) && !menu.bomb.charges());
    assert!(!bombed().accent(Accent::Bomb { lands_in: 0.9 }, &mut score));
}
