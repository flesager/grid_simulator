// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the Borrowed Garden, levels 81 to 90: the rule each stands on.

use super::trial::room_of;
use super::*;
use crate::boss::kit::Laid;

const LEVELS_THERE: std::ops::RangeInclusive<u32> = 81..=90;

/// All that is told is laid, whichever way their room is turned: what does not fit would be left out
/// without a word.
#[test]
fn the_trees_are_in_their_rooms() {
    for level in LEVELS_THERE {
        for seed in 1..5 {
            let (a, _) = facing_boss(seed, level);
            let told = a.arena.boss().expect("a boss").kind().laid();
            let is_a_tree = |laid: Laid| matches!(laid, Laid::Loose(_) | Laid::Clipped(_) | Laid::Tub(_));
            let count = told.iter().filter(|s| is_a_tree(s.laid)).count();
            assert_eq!(a.arena.lair_trees().len(), count, "level {level}, seed {seed}");
            let room = room_of(&a);
            for tree in a.arena.lair_trees() {
                let (x, y) = tree.at;
                let is_here =
                    (room.0 as f32..room.2 as f32).contains(&x) && (room.1 as f32..room.3 as f32).contains(&y);
                assert!(is_here, "level {level}, seed {seed}: a tree at {:?} of {room:?}", tree.at);
            }
        }
    }
}

/// When its trick opened it, of so many seconds, played as `plays` says.
fn opened(level: u32, seconds: u64, mut plays: impl FnMut(&Adventure, u64) -> Input) -> Option<f32> {
    let (mut a, _) = facing_boss(2, level);
    (0..180 * seconds).find_map(|t| {
        let input = plays(&a, t);
        a.step(input);
        a.arena.add_hull(1);
        let is_open = play_of(&a).is_some_and(|p| p.aside() == Some(0) && p.bare.iter().any(|&b| b > 0));
        is_open.then_some(t as f32 / 180.0)
    })
}

/// Who knows how to do it gets each of them open within a few turns of its fight. The Hive never opens: its
/// hole is always there.
#[test]
fn the_trick_of_each_opens_it() {
    for level in LEVELS_THERE.filter(|&l| l != 87) {
        let mut fighter = super::trial::Fighter::new(2, 60);
        let when = opened(level, 45, |a, t| fighter.input(a, t));
        println!("level {level}: open after {when:?} s");
        assert!(when.is_some(), "level {level}: never open");
    }
}

/// Who stands there and holds both keys gets none of them open: a guard for who changes a rule.
#[test]
fn holding_the_keys_opens_none_of_them() {
    let mut open = Vec::new();
    // But for the Chameleon, whose first tree learns the green of both: it is how one finds out. The Wolf, for
    // the one that is aimed at here is always he. And the Fig: one stands behind its arbour from the start.
    for level in LEVELS_THERE.filter(|l| ![81, 82, 84, 87].contains(l)) {
        let mut stood = None;
        let when = opened(level, 40, |a, _| {
            let (c, p) = (a.arena.boss_body(0).map_or((0.0, 0.0), |b| b.0), a.arena.player());
            let at = *stood.get_or_insert((p.x, p.y));
            let move_dir = if (at.0 - p.x).hypot(at.1 - p.y) > 4.0 { (at.0 - p.x, at.1 - p.y) } else { (0.0, 0.0) };
            Input { move_dir, fire: [true; 2], aim: (c.0 - p.x, c.1 - p.y), ..Input::default() }
        });
        open.extend(when.map(|s| (level, s)));
    }
    assert!(open.is_empty(), "{open:?}");
}

/// The trees have their first color, and the ship both its voices, for the next fight.
#[test]
fn all_is_as_at_first_for_the_next_fight() {
    for level in [83, 89] {
        let (mut a, _) = facing_boss(1, level);
        let colors = |a: &Adventure| a.arena.lair_trees().iter().map(|t| t.color).collect::<Vec<_>>();
        let first = colors(&a);
        let mut fighter = super::trial::Fighter::new(1, 60);
        let has_changed = (0..180 * 40).any(|t| {
            let input = fighter.input(&a, t);
            a.step(input);
            a.arena.add_hull(1);
            colors(&a) != first || a.arena.is_silent(0) || a.arena.is_silent(1)
        });
        assert!(has_changed, "level {level}: nothing ever changed");
        a.come_back();
        a.go_to_boss();
        assert_eq!(colors(&a), first, "level {level}");
        assert!(!a.arena.is_silent(0) && !a.arena.is_silent(1), "level {level}: a voice is still gone");
    }
}

/// A season whose mask is broken is over: he does not go on wearing it, nor lie bare of what is gone.
#[test]
fn a_season_ends_with_its_mask() {
    let (mut a, _) = facing_boss(1, 90);
    let season = |a: &Adventure| play_of(a).map_or(0, |p| p.notes[0]);
    break_named(&mut a, &["spring"]);
    // He wears the winter, and it breaks as it slips.
    let slips = (0..180 * 30).any(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
        season(&a) == 0 && play_of(&a).is_some_and(|p| p.aside() == Some(1) && p.bare[0] > 0)
    });
    assert!(slips, "his mask never slips");
    break_named(&mut a, &["winter"]);
    let over = (0..180 * 5).any(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
        season(&a) == 2
    });
    assert!(over, "the winter goes on without its mask");
    (0..180 * 20).for_each(|_| {
        a.step(Input::default());
        a.arena.add_hull(1);
        assert_eq!(season(&a), 2);
    });
}

/// Whoever flees from her has both voices again: she forgets what she took.
#[test]
fn a_voice_is_not_gone_out_of_her_room() {
    let (mut a, _) = facing_boss(1, 89);
    let mut fighter = super::trial::Fighter::new(1, 60);
    let is_robbed = |a: &Adventure| a.arena.is_silent(0) || a.arena.is_silent(1);
    let robbed = (0..180 * 40).any(|t| {
        let input = fighter.input(&a, t);
        a.step(input);
        a.arena.add_hull(1);
        is_robbed(&a)
    });
    assert!(robbed, "she never took one");
    let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
    a.arena.move_player_to(away);
    let back = (0..180 * 3).position(|_| {
        a.step(Input::default());
        !is_robbed(&a)
    });
    println!("back after {back:?} ticks");
    assert!(back.is_some_and(|t| t < 180 * 2), "{back:?}");
}

/// They sing for whoever listens: a wave goes out before each, whichever way it looks, broad from the wolf and
/// narrow from a sheep. A mouth inside a body would sing nothing.
#[test]
fn what_they_sing_is_heard() {
    for seed in 1..4 {
        // From the middle of the room: far from the ship no wave lives.
        let (mut a, _) = facing_boss(seed, 82);
        let middle = a.arena.middle_of_the_lair();
        a.arena.move_player_to(middle);
        let mut told = Vec::new();
        // The one that sang last, where it stood then, and the loudest place round there since.
        type Sang = (usize, (f32, f32), u64, f32, bool);
        let mut last: Option<Sang> = None;
        for _ in 0..180 * 6 {
            a.step(Input::default());
            let tick = a.arena.tick();
            let Some(play) = play_of(&a) else { continue };
            if let Some(b) = (0..4).find(|&b| play.each[b].from > 0 && play.each[b].from + 1 == tick) {
                told.extend(last.take());
                last = Some((b, play.runs[b].at, tick, 0.0, false));
            }
            let Some((_, at, _, loud, broad)) = last.as_mut().filter(|l| l.2 + 70 > tick) else { continue };
            for k in 0..12 {
                let way = k as f32 * std::f32::consts::TAU / 12.0;
                let p = (at.0 + 56.0 * way.cos(), at.1 + 56.0 * way.sin());
                let high = a.arena.sung_there(p, (5.0, 5.0), SHOT_LEVELS[0]);
                if a.arena.is_in_the_room(p) && high > *loud {
                    (*loud, *broad) = (high, a.arena.is_broad_there(p, (5.0, 5.0)));
                }
            }
        }
        let told: Vec<_> = told.into_iter().map(|t| (t.0, t.3, t.4)).collect();
        println!("seed {seed}: {told:?}");
        assert!(told.iter().any(|t| t.0 == 0) && told.len() >= 3, "seed {seed}: {told:?}");
        assert!(told.iter().all(|&(b, loud, broad)| loud > 0.002 && broad == (b == 0)), "seed {seed}: {told:?}");
        // The Piper, too: his tune crosses the room.
        let (mut a, _) = facing_boss(seed, 88);
        let heard = (0..180 * 14).any(|_| {
            a.step(Input::default());
            a.arena.add_hull(1);
            let p = a.arena.player();
            a.arena.sung_there((p.x, p.y), (12.0, 12.0), SHOT_LEVELS[0]) > 1e-4
                || a.arena.sung_there((p.x, p.y), (12.0, 12.0), SHOT_LEVELS[2]) > 1e-4
        });
        assert!(heard, "seed {seed}: his tune is not heard");
    }
}
