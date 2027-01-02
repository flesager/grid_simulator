// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the Fair: what each one is about.

use super::*;
use crate::arena::Events;
use crate::boss::kit::ASIDE;
use crate::tuning::LATE_BY;

fn spot(a: &Adventure, x: f32, y: f32) -> (f32, f32) {
    a.arena.in_its_frame((x, y))
}

/// The step its fight is in.
fn step_of(a: &Adventure) -> usize {
    play_of(a).map_or(usize::MAX, |p| p.step)
}

fn wear(a: &mut Adventure, name: &'static str, by: f32) {
    a.arena.wear_down(name, by, &mut Events::default());
}

/// Alive there for a tick, wherever one was.
fn stand(a: &mut Adventure, at: (f32, f32)) {
    a.arena.move_player_to(at);
    a.step(Input::default());
    a.arena.add_hull(1);
}

/// The same, blue fired that way.
fn fires(a: &mut Adventure, at: (f32, f32), aim: (f32, f32)) {
    a.arena.move_player_to(at);
    a.step(Input { fire: [true, false], aim, ..Input::default() });
    a.arena.add_hull(1);
}

/// All that is told of the room of a boss is there, whichever way one comes in.
#[test]
fn glass_brakes_and_pool_stand_in_their_rooms() {
    for seed in 1..9 {
        let (mut a, _) = facing_boss(seed, 65);
        let inside = spot(&a, 0.0, 70.0);
        until(&mut a, inside, 1, |_| false);
        assert!(a.arena.glass_here().is_some(), "seed {seed}: no glass");
        let (a, _) = facing_boss(seed, 69);
        assert_eq!(a.arena.steps().filter(|(s, _)| s.room == lair(&a)).count(), 2, "seed {seed}");
        let (a, _) = facing_boss(seed, 70);
        let c = middle(lair(&a));
        let pool = |s: &Structure| {
            s.is_ditch() && s.covers_any((c.0 as usize, c.1 as usize, c.0 as usize + 1, c.1 as usize + 1))
        };
        assert!(a.arena.structures().iter().any(pool), "seed {seed}: no pool");
    }
}

/// Level 61: a duck that is hit while they mind nobody jams the chain; not one hit while they lie.
#[test]
fn a_duck_hit_unawares_jams_the_chain() {
    let jams = |fires_first: bool| {
        let (mut a, _) = facing_boss(3, 61);
        let at = spot(&a, 0.0, 80.0);
        until(&mut a, at, 6, |_| false);
        let up = spot(&a, 0.0, 0.0);
        if fires_first {
            (0..60).for_each(|_| fires(&mut a, at, (up.0 - at.0, up.1 - at.1)));
        }
        wear(&mut a, "blue duck", 0.05);
        stand(&mut a, at);
        play_of(&a).is_some_and(|p| p.notes[1] > a.arena.tick() as i32)
    };
    assert!(jams(false) && !jams(true), "{} {}", jams(false), jams(true));
}

/// Level 62: they crash where the late one stands; for who never stands still they run into nothing.
#[test]
fn the_dodgems_crash_into_each_other() {
    let worn = |stands: bool| {
        let (mut a, _) = facing_boss(3, 62);
        let (one, other) = (spot(&a, -40.0, 20.0), spot(&a, 100.0, -10.0));
        for t in 0..180 * 60 {
            // Off just before they choose: the late one is still there as they come.
            let soon = play_of(&a).is_some_and(|p| match p.step {
                0 => p.until < a.arena.tick() + 20,
                step => step < 3,
            });
            let there = if stands { !soon } else { t / 60 % 2 == 0 };
            stand(&mut a, if there { one } else { other });
        }
        let motors = ["blue motor", "green motor", "red motor", "second green motor"];
        motors.iter().map(|m| a.arena.wear_of(m)).sum::<f32>()
    };
    let (stood, moved) = (worn(true), worn(false));
    assert!(stood > 0.2 && moved < 0.2 * stood, "{stood} for who stood there, {moved} for who did not");
}

/// Level 63: its crank slips while it listens to the late one, not to the ship.
#[test]
fn a_crank_slips_for_who_is_quiet() {
    let (mut a, _) = facing_boss(3, 63);
    let one = spot(&a, 0.0, 85.0);
    until(&mut a, one, 6, |_| false);
    let away = (one.0 - a.arena.point_of(0).0, one.1 - a.arena.point_of(0).1);
    (0..90).for_each(|_| fires(&mut a, one, away));
    wear(&mut a, "crank", 0.05);
    stand(&mut a, one);
    assert!(step_of(&a) < ASIDE, "it hears the ship");
    let aside = spot(&a, 100.0, 60.0);
    until(&mut a, aside, 10, |a| a.arena.late().is_some_and(|l| l.0.fired[0])).expect("the late one speaks");
    (0..60).for_each(|_| stand(&mut a, aside));
    wear(&mut a, "crank", 0.05);
    stand(&mut a, aside);
    assert!(step_of(&a) >= ASIDE, "it hears the late one");
}

/// Level 64: blue blows its lamp out; once it is beaten the lamps burn again.
#[test]
fn the_lamp_goes_out_and_burns_again_in_the_end() {
    let (mut a, _) = facing_boss(3, 64);
    let at = spot(&a, 0.0, 60.0);
    until(&mut a, at, 6, |a| step_of(a) == 0).expect("it fights");
    let lit = |a: &Adventure| a.arena.fairs().find(|f| f.0 == lair(a)).expect("its room").1;
    assert!(lit(&a));
    let out = (0..180 * 30).any(|_| {
        let lamp = a.arena.point_of(0);
        fires(&mut a, (lamp.0, lamp.1 + 60.0), (0.0, -1.0));
        !lit(&a)
    });
    assert!(out, "blue blows it out");
    break_named(&mut a, &["seam of the left glove", "seam of the right glove", "back of the left glove"]);
    break_named(&mut a, &["back of the right glove"]);
    until(&mut a, at, 1, |a| a.arena.boss().unwrap().is_beaten()).expect("it is beaten");
    assert!(lit(&a));
}

/// Level 65: one of its backs breaks while it shows it: it does not stay so.
#[test]
fn the_glass_turns_round_again() {
    let (mut a, _) = facing_boss(3, 65);
    let at = spot(&a, 0.0, 70.0);
    let front = a.arena.front_of(0);
    until(&mut a, at, 60, |a| play_of(a).is_some_and(|p| p.each[0].what == 1)).expect("it shows its back");
    break_named(&mut a, &["blue back"]);
    let off = |a: &Adventure| crate::boss::drawing::turn(a.arena.front_of(0), front).abs();
    until(&mut a, at, 2, |a| off(a) < 0.1).expect("it turns round");
    assert!(play_of(&a).is_some_and(|p| p.each[0].what == 0));
}

/// Level 65: only for the last of them is the image late.
#[test]
fn the_glass_cracks_for_the_last_back() {
    let (mut a, _) = facing_boss(3, 65);
    let at = spot(&a, 0.0, 70.0);
    until(&mut a, at, 6, |a| step_of(a) == 0).expect("it fights");
    assert!(!a.arena.is_the_glass_cracked() && a.arena.image().is_some());
    break_named(&mut a, &["blue back"]);
    break_named(&mut a, &["green back"]);
    until(&mut a, at, 2, |a| a.arena.is_the_glass_cracked()).expect("a crack");
    assert!(a.arena.image().is_none(), "nothing to do again yet");
    until(&mut a, at, 5, |a| a.arena.image().is_some()).expect("it is late");
}

/// Level 66: both palms at once, and it swoons; worn enough, its hands have changed places after.
#[test]
fn the_hands_change_places() {
    let (mut a, _) = facing_boss(3, 66);
    let at = spot(&a, 0.0, 60.0);
    until(&mut a, at, 6, |a| step_of(a) == 1).expect("it fights");
    let swoons = |a: &mut Adventure, palms: [&'static str; 2]| {
        // On one side, then on the other: the late one is where one was.
        let sides = [spot(a, -80.0, 60.0), spot(a, 80.0, 60.0)];
        (0..180 * 40).any(|t| {
            palms.into_iter().for_each(|palm| wear(a, palm, 0.01));
            stand(a, sides[t / LATE_BY % 2]);
            step_of(a) == ASIDE
        })
    };
    assert!(swoons(&mut a, ["left flame", "right flake"]));
    wear(&mut a, "heart", 0.6);
    until(&mut a, at, 8, |a| step_of(a) != ASIDE).expect("it comes to");
    (0..8).for_each(|_| stand(&mut a, at));
    let there: Vec<usize> = (1..5).filter(|&b| a.arena.has_a_body(b)).collect();
    assert_eq!(there, [2, 4], "the other two");
    assert!(swoons(&mut a, ["left flake", "right flame"]));
}

/// Level 67: he comes for his knives if one stood still, else he only takes others.
#[test]
fn knives_stand_round_who_does_not_move() {
    let fetches = |still: bool| {
        let (mut a, _) = facing_boss(3, 67);
        let places = [-80.0, -40.0, 0.0, 40.0, 80.0].map(|x| spot(&a, x, 60.0));
        (0..180 * 30).find_map(|t| {
            stand(&mut a, places[if still { 2 } else { t / 40 % 5 }]);
            (step_of(&a) >= ASIDE && step_of(&a) != usize::MAX).then(|| step_of(&a) == ASIDE)
        })
    };
    assert_eq!((fetches(true), fetches(false)), (Some(true), Some(false)));
}

/// Level 68: two in the picture, and its plate cracks; one alone, never.
#[test]
fn two_on_a_plate_crack_it() {
    let cracks = |two: bool| {
        let (mut a, _) = facing_boss(3, 68);
        let places = [spot(&a, 0.0, 62.0), spot(&a, 0.0, 98.0)];
        (0..180 * 40).any(|t| {
            stand(&mut a, places[if two { t / LATE_BY % 2 } else { 0 }]);
            step_of(&a) == ASIDE
        })
    };
    assert!(cracks(true) && !cracks(false), "{} {}", cracks(true), cracks(false));
}

/// Level 68: from the frame to its back, late by two seconds, and in blue alone: one cracked plate is enough.
#[test]
fn one_cracked_plate_is_enough_for_the_blue() {
    let (mut a, _) = facing_boss(3, 68);
    let places = [spot(&a, 0.0, 62.0), spot(&a, 0.0, 98.0)];
    stand(&mut a, places[0]);
    wear(&mut a, "plate holder", 1.0);
    let cracked = (0..180 * 60).find(|t| (stand(&mut a, places[t / LATE_BY % 2]), step_of(&a) == ASIDE).1);
    assert!(cracked.is_some());
    (0..360).for_each(|_| stand(&mut a, places[0]));
    let (c, front) = (a.arena.point_of(0), a.arena.front_of(0));
    let behind = (c.0 - 72.0 * front.cos(), c.1 - 72.0 * front.sin());
    while step_of(&a) == ASIDE && a.arena.stands("shutter") {
        fires(&mut a, behind, (front.cos(), front.sin()));
    }
    assert!(!a.arena.stands("shutter"));
}

/// Level 69: it stops for who stands on a brake, and for the late one once one left.
#[test]
fn the_late_one_stops_the_carousel() {
    let (mut a, _) = facing_boss(3, 69);
    let (brake, away) = (spot(&a, 104.0, 0.0), spot(&a, 0.0, 100.0));
    until(&mut a, away, 6, |a| step_of(a) == 0).expect("it turns");
    let stopped = |a: &Adventure| play_of(a).is_some_and(|p| p.notes[1] == 1);
    assert!(!stopped(&a));
    until(&mut a, brake, 2, stopped).expect("the ship stops it");
    until(&mut a, brake, 2, |_| false);
    until(&mut a, away, 2, |a| !stopped(a)).expect("it turns again");
    until(&mut a, away, 5, stopped).expect("the late one stops it");
}

/// Level 70: hit at his back while he listens to the late one, he stays open; not while to the ship.
#[test]
fn narcissus_listens_to_who_called_last() {
    let (mut a, _) = facing_boss(3, 70);
    let at = spot(&a, 0.0, 110.0);
    until(&mut a, at, 6, |a| step_of(a) == 0).expect("he looks at himself");
    let c = middle(lair(&a));
    (0..60).for_each(|_| fires(&mut a, at, (at.0 - c.0, at.1 - c.1)));
    wear(&mut a, "clasp of his cloak", 0.05);
    stand(&mut a, at);
    assert!(step_of(&a) != ASIDE, "he listens to the ship");
    let aside = spot(&a, 80.0, 100.0);
    until(&mut a, aside, 6, |a| play_of(a).is_some_and(|p| p.each[0].what == 2)).expect("the late one calls");
    wear(&mut a, "clasp of his cloak", 0.05);
    stand(&mut a, aside);
    assert_eq!(step_of(&a), ASIDE);
}

/// Level 70: both his ears gone, the other one gets up, and it has his heart.
#[test]
fn the_other_one_has_his_heart() {
    let (mut a, _) = facing_boss(3, 70);
    let at = spot(&a, 0.0, 110.0);
    until(&mut a, at, 6, |a| step_of(a) == 0).expect("he looks at himself");
    assert!(!a.arena.has_a_body(1));
    for name in ["clasp of his cloak", "red ear", "blue ear"] {
        break_named(&mut a, &[name]);
    }
    until(&mut a, at, 6, |a| a.arena.has_a_body(1)).expect("it gets up");
    assert!(!a.arena.boss().unwrap().is_beaten());
    break_named(&mut a, &["heart"]);
    until(&mut a, at, 1, |a| a.arena.boss().unwrap().is_beaten()).expect("that was his heart");
}

/// Whoever leaves the room and comes back finds the fight as it goes on, whatever is broken.
#[test]
fn a_fight_goes_on_at_the_fair() {
    for (seed, level) in (3..).zip(61..=70) {
        let (mut a, _) = facing_boss(seed, level);
        let inside = spot(&a, 0.0, 95.0);
        let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
        until(&mut a, inside, 8, |_| false);
        let limb = a.arena.boss().unwrap().parts(Role::Limb).next();
        limb.into_iter().for_each(|i| a.arena.break_part(i));
        until(&mut a, away, 4, |_| false);
        until(&mut a, inside, 12, |_| false);
        assert!(!a.arena.boss().unwrap().is_beaten(), "level {level}");
        assert!(play_of(&a).is_some(), "level {level}: it fights again");
    }
}

/// Level 66: one alone, whichever place they fire from, never has both palms at once.
#[test]
fn nobody_holds_both_hands_alone() {
    let mut held = Vec::new();
    for (x, y) in [(98.0, 60.0), (0.0, 60.0), (-60.0, 40.0)] {
        for (red, blue) in [(88, 60), (176, 90)] {
            let (mut a, _) = facing_boss(1, 66);
            let at = spot(&a, x, y);
            let both = (0..180 * 6).any(|t| {
                // Nobody is late: no lamp.
                a.arena.light_the_fair(false);
                a.arena.move_player_to(at);
                let is_red = t % (red + blue) < red;
                let to = spot(&a, if is_red { -66.0 } else { 66.0 }, -62.0);
                a.step(Input { fire: [!is_red, is_red], aim: (to.0 - at.0, to.1 - at.1), ..Input::default() });
                a.arena.add_hull(1);
                step_of(&a) == ASIDE
            });
            held.extend(both.then_some((x, y, red, blue)));
        }
    }
    assert!(held.is_empty(), "{held:?}");
}

/// Level 67: led aside by each outline, he still gets to all he does: who never moves is hit too.
#[test]
fn he_gets_to_all_his_throws() {
    let (mut a, _) = facing_boss(3, 67);
    let at = spot(&a, 0.0, 60.0);
    let mut seen = std::collections::BTreeSet::new();
    let hit = (0..180 * 40).filter(|_| {
        a.arena.move_player_to(at);
        let hit = a.step(Input::default()).0.hit;
        a.arena.add_hull(1);
        seen.insert(step_of(&a));
        hit
    });
    let hits = hit.count();
    assert!(hits > 0 && [1, 3, 5].iter().all(|step| seen.contains(step)), "{hits} hits, {seen:?}");
}
