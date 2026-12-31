// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the country of the Silence, levels 91 to 100: the rule each stands on.

use super::*;
use crate::arena::SilenceSight;

/// The first step aside is where the trick of each leads; the Ship and the Silence have none of their own, and
/// the Candle has nothing to lay bare.
fn is_open(a: &Adventure) -> bool {
    play_of(a).is_some_and(|p| p.aside() == Some(0))
}

/// Who knows how to do it gets each of them open within a few turns of its fight.
#[test]
fn the_trick_of_each_opens_it() {
    for level in (91..=99).filter(|&l| l != 95) {
        let (mut a, _) = facing_boss(2, level);
        let mut fighter = super::trial::Fighter::new(2, 60);
        let when = (0..180 * 45).find(|&t| {
            let input = fighter.input(&a, t);
            a.step(input);
            a.arena.add_hull(1);
            is_open(&a)
        });
        println!("level {level}: open after {:?} s", when.map(|t| t as f32 / 180.0));
        assert!(when.is_some(), "level {level}: never open");
    }
}

/// Who stands there and holds one key, or both, gets none of them open.
#[test]
fn holding_the_keys_opens_none_of_them() {
    // But for the Candle: from the right side, red is all it takes. And red dries the washing that goes by: it is
    // how one finds out.
    for level in (91..=99).filter(|l| ![94, 95].contains(l)) {
        // Both, sung at nobody, are what the Other Echo has to be seen doing; the Mosquito only minds one's noise.
        for fire in [[true, false], [false, true], [true, true]] {
            // Nor green at the Debris Ring, which has a wreck broken beside its like sooner or later: by accident.
            let is_both = fire == [true, true];
            if level == 91 && fire[1] || [93, 99].contains(&level) && is_both {
                continue;
            }
            let (mut a, _) = facing_boss(2, level);
            let at = (a.arena.player().x, a.arena.player().y);
            let when = (0..180 * 25).find(|_| {
                let (c, p) = (a.arena.boss_body(0).map_or((0.0, 0.0), |b| b.0), a.arena.player());
                let back = (at.0 - p.x, at.1 - p.y);
                let move_dir = if back.0.hypot(back.1) > 4.0 { back } else { (0.0, 0.0) };
                a.step(Input { move_dir, fire, aim: (c.0 - p.x, c.1 - p.y), ..Input::default() });
                a.arena.add_hull(1);
                is_open(&a)
            });
            assert_eq!(when, None, "level {level}, {fire:?}");
        }
    }
}

/// Alone, a voice lights no heart, however long; its answer lights the one it is sung at.
#[test]
fn the_silence_swallows_a_voice_and_lets_its_answer_by() {
    let lit = |a: &Adventure| match a.arena.silence_sight() {
        Some(SilenceSight::Dark { hearts, .. }) => hearts.map(|h| h.is_lit),
        _ => [false; 4],
    };
    let heart = |a: &Adventure, n: usize| match a.arena.silence_sight() {
        Some(SilenceSight::Dark { hearts, .. }) => Some(hearts[n].at),
        _ => None,
    };
    for (keys, n) in [([true, false], 0), ([false, true], 1)] {
        let (mut a, _) = facing_boss(1, 100);
        let middle = a.arena.middle_of_the_lair();
        a.arena.move_player_to(middle);
        let sings = |a: &mut Adventure, fire: [bool; 2], ticks: usize| {
            for _ in 0..ticks {
                let p = (a.arena.player().x, a.arena.player().y);
                let at = heart(a, n).unwrap_or((p.0 + 1.0, p.1));
                let back = (middle.0 - p.0, middle.1 - p.1);
                let move_dir = if back.0.hypot(back.1) > 4.0 { back } else { (0.0, 0.0) };
                a.step(Input { move_dir, fire, aim: (at.0 - p.0, at.1 - p.1), ..Input::default() });
                a.arena.add_hull(1);
            }
        };
        // Before its strokes hang loose for the first time, that is for whoever does not answer.
        sings(&mut a, keys, 180 * 4);
        assert_eq!(lit(&a), [false; 4], "{keys:?} alone");
        sings(&mut a, [keys[1], keys[0]], 60);
        sings(&mut a, keys, 180 * 3);
        assert!(lit(&a)[n], "{keys:?}, as an answer");
    }
}

/// Parted, the big voice is across the room and aims the other way; nothing of it is left once the fight is over,
/// or once one flees.
#[test]
fn the_two_voices_are_one_again_for_the_next_fight() {
    let (mut a, _) = facing_boss(1, 100);
    let m = a.arena.middle_of_the_lair();
    a.arena.part_the_voices(Some(m));
    let p = (a.arena.player().x, a.arena.player().y);
    let ((x, y), aim) = a.arena.other_half().expect("the other half");
    assert!((x - (2.0 * m.0 - p.0)).abs() < 1e-3 && (y - (2.0 * m.1 - p.1)).abs() < 1e-3);
    assert_eq!(aim, (-a.arena.player().aim().0, -a.arena.player().aim().1));
    a.come_back();
    assert!(a.arena.other_half().is_none());
}

/// Both keys at once are no answer, however far the heart: neither before a voice was heard nor after.
#[test]
fn both_keys_light_no_heart_of_the_silence() {
    let (mut a, _) = facing_boss(1, 100);
    let middle = a.arena.middle_of_the_lair();
    a.arena.move_player_to((middle.0 + 40.0, middle.1 + 40.0));
    for _ in 0..180 * 12 {
        let p = (a.arena.player().x, a.arena.player().y);
        a.step(Input { fire: [true, true], aim: (middle.0 - 130.0 - p.0, middle.1 - 84.0 - p.1), ..Input::default() });
        a.arena.add_hull(1);
        assert!(a.arena.hushes().filter(|h| h.is_the_dark).all(|h| h.open.is_none()));
    }
}

/// Out of the room for so long, and back.
fn flees(a: &mut Adventure, ticks: usize) {
    let inside = (a.arena.player().x, a.arena.player().y);
    let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
    for (at, ticks) in [(away, ticks), (inside, 400)] {
        a.arena.move_player_to(at);
        waits(a, ticks);
    }
}

fn waits(a: &mut Adventure, ticks: usize) {
    (0..ticks).for_each(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
    });
}

/// Whoever flees finds them as they left them: what is broken is not shown again, what is not is not worn for
/// having fled.
#[test]
fn whoever_flees_finds_them_as_they_were() {
    for away in [120, 180 * 12] {
        let (mut a, _) = facing_boss(1, 95);
        waits(&mut a, 60);
        let planks: Vec<usize> = a.arena.boss().unwrap().to_break().take(3).collect();
        planks.into_iter().for_each(|i| a.arena.break_part(i));
        flees(&mut a, away);
        let Some(SilenceSight::Ships { planks, .. }) = a.arena.silence_sight() else { panic!("two ships") };
        assert_eq!(planks.len(), 3, "away for {away}");

        let (mut a, _) = facing_boss(1, 98);
        waits(&mut a, 60);
        let first = a.arena.boss().unwrap().to_break().next().unwrap();
        a.arena.break_part(first);
        waits(&mut a, 200);
        for _ in 0..3 {
            flees(&mut a, away);
        }
        let toad = a.arena.boss().unwrap().to_break().last().unwrap();
        let worn = a.arena.structures()[toad].damage();
        assert!((worn - 1.0 / 3.0).abs() < 0.05, "away for {away}: the toad is worn by {worn}");

        let (mut a, _) = facing_boss(1, 100);
        waits(&mut a, 60);
        let acts: Vec<usize> = a.arena.boss().unwrap().to_break().collect();
        acts[..2].iter().for_each(|&act| a.arena.break_part(act));
        flees(&mut a, away);
        assert!(a.arena.other_half().is_some(), "away for {away}: the voices are parted again");
        a.arena.break_part(acts[2]);
        flees(&mut a, away);
        assert!(a.arena.other_half().is_none());
        assert!(matches!(a.arena.silence_sight(), Some(SilenceSight::Dark { small: Some(_), .. })));
    }
}

/// A bomb lights a heart, and nothing more: however many, the last note only hears both voices.
#[test]
fn a_bomb_lights_a_heart_and_bombs_never_beat_the_silence() {
    let (mut a, _) = facing_boss(1, 100);
    waits(&mut a, 60);
    let mut seen = Vec::new();
    for _ in 0..14 {
        a.arena.set_bombs(10);
        a.step(Input { bomb: true, ..Input::default() });
        waits(&mut a, 180 * 3);
        if let Some(SilenceSight::Dark { hearts, .. }) = a.arena.silence_sight() {
            seen.push(hearts.iter().filter(|h| h.is_lit).count());
        }
    }
    assert_eq!(seen[..3], [1, 2, 3]);
    assert!(!a.arena.boss().unwrap().is_beaten());
}
