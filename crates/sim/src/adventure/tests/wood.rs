// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the Unseen Wood, levels 71 to 80: the rule each stands on.

use super::trial::room_of;
use super::*;
use crate::arena::{ForgottenKind, Zone};
use crate::boss::kit::Laid;
use crate::structure::rects_overlap;

/// All that is told is laid, whichever way their room is turned: what does not fit would be left out
/// without a word.
#[test]
fn trunks_logs_and_lanterns_are_in_their_rooms() {
    for level in levels_with_a_boss().filter(|&l| l > 70) {
        for seed in 1..5 {
            let (a, _) = facing_boss(seed, level);
            let told = a.arena.boss().expect("a boss").kind().storm();
            let count = |laid: Laid| told.iter().filter(|s| s.laid == laid).count();
            let room = room_of(&a);
            let there = |kind: ForgottenKind| {
                let here = a.arena.forgotten().filter(|f| f.kind == kind);
                here.filter(|f| rects_overlap(a.arena.structures()[f.body].bounds(), room)).count()
            };
            assert_eq!(there(ForgottenKind::Trunk), count(Laid::Trunk), "level {level}, seed {seed}");
            assert_eq!(there(ForgottenKind::Log), count(Laid::Log), "level {level}, seed {seed}");
            let is_here = |(x, y): (f32, f32)| {
                (room.0 as f32..room.2 as f32).contains(&x) && (room.1 as f32..room.3 as f32).contains(&y)
            };
            let lamps = a.arena.hand_lamps().filter(|l| is_here(l.hook)).count();
            assert_eq!(lamps, count(Laid::Hook), "level {level}, seed {seed}");
            let (x, y) = middle(room);
            let hill = a.arena.boss().unwrap().kind().hill().is_some();
            assert!(!hill || a.arena.is_wall(x as usize, y as usize), "level {level}, seed {seed}: no hill");
        }
    }
}

/// The step aside each trick leads to, all that is left bare then.
const OPENS: [(u32, usize); 10] =
    [(71, 0), (72, 0), (73, 0), (74, 3), (75, 2), (76, 1), (77, 3), (78, 1), (79, 1), (80, 0)];

/// When its trick opened it, of so many seconds, played as `plays` says.
fn opened(level: u32, aside: usize, seconds: u64, mut plays: impl FnMut(&Adventure, u64) -> Input) -> Option<f32> {
    let (mut a, _) = facing_boss(2, level);
    (0..180 * seconds).find_map(|t| {
        let input = plays(&a, t);
        a.step(input);
        a.arena.add_hull(1);
        let is_open = play_of(&a).is_some_and(|p| p.aside() == Some(aside) && p.bare.iter().any(|&b| b > 0));
        is_open.then_some(t as f32 / 180.0)
    })
}

/// Who knows how to do it gets each of them open within a few turns of its fight.
#[test]
fn the_trick_of_each_opens_it() {
    for (level, aside) in OPENS {
        let mut fighter = super::trial::Fighter::new(2, 60);
        let when = opened(level, aside, 45, |a, t| fighter.input(a, t));
        println!("level {level}: open after {when:?} s");
        assert!(when.is_some(), "level {level}: never open");
    }
}

/// Who stands there and holds both keys gets none of them open. Most cannot be opened so by their very
/// rule, that asks for a silence, a count or the lantern: a guard for who changes it. By accident from
/// other places, with other keys: see `trial::duels`, with `PLAIN=1`.
#[test]
fn holding_the_keys_opens_none_of_them() {
    // But for the Boitata: a lamp hangs by a tree from the start, and one may stand behind it. And from far
    // enough the crown of the pine lies between the ship and its stump: it is heard, and falls on her. The Mole
    // bumps its nose whoever fires at its hole: what one has to do is to be at the other one.
    for (level, aside) in OPENS.into_iter().filter(|o| ![71, 77, 80].contains(&o.0)) {
        let mut stood = None;
        let when = opened(level, aside, 40, |a, _| {
            let (c, p) = (a.arena.boss_body(0).map_or((0.0, 0.0), |b| b.0), a.arena.player());
            // Back where she was, whatever blew her away.
            let at = *stood.get_or_insert((p.x, p.y));
            let move_dir = if (at.0 - p.x).hypot(at.1 - p.y) > 4.0 { (at.0 - p.x, at.1 - p.y) } else { (0.0, 0.0) };
            Input { move_dir, fire: [true; 2], aim: (c.0 - p.x, c.1 - p.y), ..Input::default() }
        });
        assert_eq!(when, None, "level {level}");
    }
}

/// A lamp the snake swallowed is on its hook again for the next fight, and those it gave back are its own.
#[test]
fn the_lamps_are_as_at_first_for_the_next_fight() {
    let (mut a, _) = facing_boss(1, 80);
    let lamps = |a: &Adventure| a.arena.hand_lamps().map(|l| l.at).collect::<Vec<_>>();
    let first = lamps(&a);
    let hook = a.arena.nearest_lamp(a.arena.middle_of_the_lair()).expect("a lamp from the start");
    let middle = a.arena.middle_of_the_lair();
    a.arena.drop_a_lamp((middle.0 + 60.0, middle.1));
    assert!(a.arena.swallow_a_lamp(hook, 5.0) && !lamps(&a).contains(&hook));
    a.arena.cough_the_lamps_up();
    assert!(lamps(&a).contains(&hook) && lamps(&a).len() == first.len() + 1);
    assert!(a.arena.swallow_a_lamp(hook, 5.0));
    a.come_back();
    a.go_to_boss();
    assert_eq!(lamps(&a), first);
}

/// Those that never fight on the ground go on to their next ways all the same.
#[test]
fn who_flies_changes_its_ways_too() {
    for (level, parts) in [(74, &["left ear", "right ear"][..]), (78, &["left wing"][..])] {
        let mut fighter = super::trial::Fighter::new(2, 60);
        let (mut a, _) = facing_boss(2, level);
        let mut broken = false;
        let changed = (0..180 * 40).any(|t| {
            let input = fighter.input(&a, t);
            a.step(input);
            a.arena.add_hull(1);
            if !broken && play_of(&a).is_some_and(|p| p.aside().is_some() && p.bare[0] > 0) {
                break_named(&mut a, parts);
                broken = true;
            }
            play_of(&a).is_some_and(|p| p.aside().is_none() && p.stage > 0)
        });
        assert!(broken && changed, "level {level}: broken {broken}, changed {changed}");
    }
}

/// A tree a lamp lights stops the snake's dash, drawing and blow; one that was only called does not, and is
/// gone round its head whatever wave there is.
#[test]
fn behind_a_lit_tree_the_dash_does_not_wound() {
    for is_lit in [true, false] {
        let (mut a, _) = facing_boss(1, 80);
        let lamp = a.arena.nearest_lamp(a.arena.middle_of_the_lair()).expect("a lamp from the start");
        // The tree by the lamp, and its shade from the head.
        let trunks: Vec<(f32, f32)> = a.arena.forgotten().map(|f| a.arena.structures()[f.body].center()).collect();
        let far = |p: &(f32, f32)| (p.0 - lamp.0).hypot(p.1 - lamp.1);
        let tree = trunks.into_iter().min_by(|p, q| far(p).total_cmp(&far(q))).expect("a tree");
        if !is_lit {
            a.arena.swallow_a_lamp(lamp, 5.0);
        }
        let (mut dashes, mut hurt) = (0, false);
        for _ in 0..180 * 14 {
            let head = play_of(&a).map(|p| (p.runs[0].at, p.step));
            let hull = a.arena.player().hull();
            if let Some((c, _)) = head.filter(|h| h.0 != (0.0, 0.0)) {
                let off = (tree.0 - c.0).hypot(tree.1 - c.1).max(1.0);
                a.arena.move_player_to((tree.0 + 26.0 * (tree.0 - c.0) / off, tree.1 + 26.0 * (tree.1 - c.1) / off));
            }
            a.step(Input::default());
            if head.is_some_and(|h| h.1 == 1) {
                dashes += 1;
                hurt |= a.arena.player().hull() < hull;
            }
        }
        assert!(dashes > 100, "it never dashed");
        assert_eq!(hurt, !is_lit, "lit {is_lit}");
    }
}

/// Who fires nothing, however long, finds the Huldra gone again and again.
#[test]
fn the_huldra_goes_again_for_who_waits() {
    let (mut a, _) = facing_boss(1, 72);
    let (mut went, mut was) = (0, false);
    for _ in 0..180 * 30 {
        a.step(Input::default());
        a.arena.add_hull(1);
        let gone = play_of(&a).is_some_and(|p| p.each[0].from > 0);
        went += u32::from(gone && !was);
        was = gone;
    }
    assert!(went >= 3, "gone {went} times");
}

/// Nobody sees it, but it goes through who stays there, from wall to wall.
#[test]
fn the_herd_goes_across_the_room() {
    let (mut a, _) = facing_boss(1, 72);
    let lane = |a: &Adventure| {
        a.arena.strikes().iter().find_map(|s| match s.zone {
            Zone::Lane { from, to, .. } => Some((to.0 - from.0).hypot(to.1 - from.1)),
            _ => None,
        })
    };
    let long = (0..180 * 20).find_map(|_| (a.step(Input::default()), lane(&a)).1).expect("no herd");
    let room = a.path.rooms.last().unwrap().bounds;
    let least = (room.2 - room.0).min(room.3 - room.1) as f32;
    assert!(long > 0.9 * least, "{long} of {least}");
    assert!((0..200).any(|_| a.step(Input::default()).0.hit), "it hits nobody");
}

/// What she shows, she does, even to who is quiet: she never goes on the very tick she calls it.
#[test]
fn the_huldra_calls_all_that_she_shows() {
    for gone in 0..3 {
        let (mut a, _) = facing_boss(1, 72);
        a.step(Input::default());
        let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).take(gone).collect();
        limbs.into_iter().for_each(|i| a.arena.break_part(i));
        let (mut called, mut there, mut rounds) = (0, 0, 0);
        let mut was = None;
        for _ in 0..180 * 90 {
            a.step(Input::default());
            a.arena.add_hull(1);
            let now = a.arena.strikes().len();
            called += now.saturating_sub(there);
            there = now;
            let Some(play) = play_of(&a) else { continue };
            // She curtsies after a herd, or two, and after a sweep of her tail.
            if play.aside() == Some(1) && was != Some(1) {
                assert!(called >= 1, "{gone} gone: she showed something, and nothing came");
                rounds += 1;
                called = 0;
            }
            was = play.aside();
        }
        assert!(rounds >= 4, "{gone} gone: {rounds}");
    }
}

/// Next to the stump, where no cone comes: never in peace for long, whatever is left of it. The longest
/// is while its pine falls three times in the last stage, unheard, and it strains.
#[test]
fn the_foot_of_the_stump_is_no_shelter() {
    for gone in 0..3 {
        let (mut a, _) = facing_boss(1, 71);
        a.step(Input::default());
        let limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).take(gone).collect();
        limbs.into_iter().for_each(|i| a.arena.break_part(i));
        let (mut quiet, mut most) = (0, 0);
        for t in 0..180 * 60 {
            let b = boss_box(&a);
            let at = (middle(b).0, b.3 as f32 + 8.0);
            if (a.arena.player().x - at.0).hypot(a.arena.player().y - at.1) > 20.0 && a.arena.fits(at.0, at.1) {
                a.arena.move_player_to(at);
            }
            quiet = if a.step(Input::default()).0.hit { 0 } else { quiet + 1 };
            a.arena.add_hull(1);
            most = most.max(if t > 180 * 16 { quiet } else { 0 });
        }
        assert!(most < 180 * 16, "{gone} gone: {} s in peace", most / 180);
    }
}

/// Under the ground it feels no bomb; out of it, it does.
#[test]
fn a_bomb_hurts_the_mole_that_is_out() {
    let (mut a, _) = facing_boss(1, 77);
    a.step(Input::default());
    let is_out = |a: &Adventure| play_of(a).is_some_and(|p| p.aside() == Some(1));
    assert!((0..180 * 30).any(|_| (a.step(Input::default()), a.arena.add_hull(1), is_out(&a)).2), "it never comes out");
    a.arena.set_bombs(1);
    a.step(Input { bomb: true, ..Input::default() });
    for _ in 0..180 * 2 {
        a.step(Input::default());
        a.arena.add_hull(1);
    }
    let hurt = |i: usize| a.arena.structures()[i].damage();
    let most = a.arena.boss().unwrap().to_break().map(hurt).fold(0.0, f32::max);
    assert!(most > 0.05, "{most}");
    assert_eq!(a.arena.bombs(), 0);
}

/// Under the ground, or gone while nobody calls, it lost nothing but what one broke; and it gets better
/// too while nobody fights it.
#[test]
fn what_is_away_is_not_lost() {
    for (level, parts) in [(72, ["rim of her hollow", "pith"]), (77, ["left hand", "right hand"])] {
        let (mut a, _) = facing_boss(1, level);
        let limb = |a: &Adventure| a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
        let is_away = |a: &Adventure| {
            let boss = a.arena.boss().unwrap();
            boss.to_break()
                .filter(|&i| !a.arena.structures()[i].is_destroyed())
                .all(|i| a.arena.structures()[i].is_away())
        };
        let goes =
            |a: &mut Adventure| (0..180 * 20).any(|_| (a.step(Input::default()), a.arena.add_hull(1), is_away(a)).2);
        assert!(goes(&mut a), "level {level}: it never goes");
        assert_eq!(a.arena.first_left(&parts), 0, "level {level}, whole");
        assert!(
            (0..180 * 20).any(|_| (a.step(Input::default()), a.arena.add_hull(1), !is_away(&a)).2),
            "{level}: gone"
        );
        let first = limb(&a);
        a.arena.break_part(first);
        assert!(goes(&mut a), "level {level}: it does not go again");
        assert_eq!(a.arena.first_left(&parts), 1, "level {level}, its first part gone");
    }
}

/// Once her first hand is gone she feints, for who stays there: on to the next hole; then she comes up all
/// the same, and shows it as long as ever.
#[test]
fn the_mole_feints_and_then_warns_again() {
    let (mut a, _) = facing_boss(1, 77);
    a.step(Input::default());
    let hand = a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
    a.arena.break_part(hand);
    let wait = |a: &mut Adventure, until: &dyn Fn(&Adventure) -> bool| {
        (0..180 * 40).any(|_| (a.step(Input::default()), a.arena.add_hull(1), until(a)).2)
    };
    assert!(wait(&mut a, &|a| play_of(a).is_some_and(|p| p.notes[2] == 1)), "she never feints");
    assert!(a.arena.strikes().is_empty(), "what she showed there is called off");
    assert!(wait(&mut a, &|a| !a.arena.strikes().is_empty()), "she shows nothing any more");
    let shown = a.arena.tick();
    assert!(wait(&mut a, &|a| play_of(a).is_some_and(|p| p.aside() == Some(1))), "she does not come out");
    assert!(a.arena.tick() - shown >= 170, "after {}", a.arena.tick() - shown);
}
