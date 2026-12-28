// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the Storm: what is theirs alone.

use super::trial::room_of;
use super::*;
use crate::boss::kit::Laid;
use crate::structure::rects_overlap;

/// All that is told of the room of a boss is there, whichever way one comes in: nothing was in the way.
#[test]
fn rods_horns_and_posts_stand_in_their_rooms() {
    for level in 51..=70 {
        for seed in 1..5 {
            let (a, _) = facing_boss(seed, level);
            let told = a.arena.boss().expect("a boss").kind().storm();
            let count = |laid: fn(Laid) -> bool| told.iter().filter(|s| laid(s.laid)).count();
            let room = room_of(&a);
            let here = |i: usize| rects_overlap(a.arena.structures()[i].bounds(), room);
            let rods = a.arena.rods().filter(|r| here(r.0)).count();
            let horns = a.arena.horns().filter(|h| here(h.0)).count();
            let is_rod = |l| l == Laid::Rod;
            let posts = a.arena.structures().iter().filter(|s| s.is_plain_wall() && rects_overlap(s.bounds(), room));
            assert_eq!(posts.count(), count(|l| l == Laid::Post), "level {level}, seed {seed}");
            assert_eq!(rods, count(is_rod), "level {level}, seed {seed}");
            assert_eq!(horns, count(|l| matches!(l, Laid::Horn(_))), "level {level}, seed {seed}");
        }
    }
}

/// The rods of the room of the boss, by number.
fn rods(a: &Adventure) -> Vec<usize> {
    let room = room_of(a);
    a.arena.rods().map(|r| r.0).filter(|&i| rects_overlap(a.arena.structures()[i].bounds(), room)).collect()
}

/// Lightning falls on that rod, the player there meanwhile: true once it did.
fn call(a: &mut Adventure, rod: usize, at: (f32, f32)) -> bool {
    a.arena.light(rod);
    let falls = |a: &Adventure| a.arena.rods().any(|r| r.0 == rod && r.1.is_some());
    until(a, at, 1, falls).is_some() && until(a, at, 2, |a| !falls(a)).is_some()
}

/// The step its fight is in.
fn step_of(a: &Adventure) -> usize {
    play_of(a).map_or(usize::MAX, |p| p.step)
}

fn spot(a: &Adventure, x: f32, y: f32) -> (f32, f32) {
    a.arena.in_its_frame((x, y))
}

/// Level 51: over a wet gutter the lightning gets to its roots, and its bark flies open.
#[test]
fn the_oak_opens_when_it_is_struck() {
    let opens = |wet: bool| {
        let (mut a, _) = facing_boss(3, 51);
        let at = spot(&a, 0.0, 90.0);
        until(&mut a, at, 5, |a| step_of(a) == 0).expect("it fights");
        a.arena.wet_the_ground(wet, |_| true);
        let rod = rods(&a)[0];
        assert!(call(&mut a, rod, at));
        until(&mut a, at, 1, |a| step_of(a) == 100).is_some() && a.arena.wear_of("left burl") > 0.1
    };
    assert!(opens(true) && !opens(false));
}

/// Level 52: called to a rod, it comes down there, and is held for longer than by itself.
#[test]
fn the_raiju_comes_down_where_it_is_called() {
    let (mut a, _) = facing_boss(3, 52);
    let at = spot(&a, 0.0, 0.0);
    until(&mut a, at, 5, |a| a.arena.glows_at().is_some()).expect("it goes up");
    for rod in rods(&a).into_iter().take(2) {
        until(&mut a, at, 40, |a| step_of(a) == 0 && a.arena.glows_at().is_some()).expect("up again");
        let q = a.arena.structures()[rod].center();
        assert!(call(&mut a, rod, at));
        until(&mut a, at, 1, |a| step_of(a) == 100).expect("caught");
        let b = a.arena.point_of(0);
        assert!((b.0 - q.0).hypot(b.1 - q.1) < 50.0, "{b:?} from {q:?}");
        let bare = until(&mut a, at, 8, |a| step_of(a) != 100).expect("free again");
        assert!(bare > 3.5, "{bare}");
    }
}

/// Level 53: a gap dried before a message sends it back, sooner than it would have arrived.
#[test]
fn a_message_that_finds_no_way_burns_back() {
    let bursts = |cut: bool| {
        let (mut a, _) = facing_boss(3, 53);
        let at = spot(&a, 30.0, 95.0);
        until(&mut a, at, 6, |a| step_of(a) == 1).expect("it sends one");
        if cut {
            a.arena.wet_the_ground(false, |_| true);
        }
        let opened = until(&mut a, at, 9, |a| play_of(a).is_some_and(|p| p.acts.iter().any(|&t| t > 0)));
        let worn = ["blue drum", "green drum", "red drum"].map(|d| a.arena.wear_of(d)).into_iter().fold(0.0, f32::max);
        (opened.expect("one drum opens"), worn)
    };
    let ((soon, burnt), (late, whole)) = (bursts(true), bursts(false));
    assert!(soon + 2.0 < late && burnt > 0.2 && whole == 0.0, "{soon} {burnt}, {late} {whole}");
}

/// Level 54: a ball that comes by wet ground rolls down it to the earth, and lies flat there.
#[test]
fn a_ball_rolls_down_wet_ground_to_the_earth() {
    let flat = |wet: bool| {
        let (mut a, _) = facing_boss(3, 54);
        // Beyond the stake on the left: they have to come along that road.
        let at = spot(&a, -128.0, 0.0);
        until(&mut a, at, 5, |a| step_of(a) == 0).expect("they come");
        (0..180 * 14).any(|_| {
            a.arena.wet_the_ground(wet, |_| true);
            stay(&mut a, at);
            play_of(&a).is_some_and(|p| p.each.iter().any(|d| d.what == 3))
        })
    };
    assert!(flat(true) && !flat(false));
}

/// Level 55: one bolt goes through as many arms as stand in the water that is joined.
#[test]
fn one_bolt_goes_through_all_the_arms_in_one_water() {
    let struck = |wet: bool| {
        let (mut a, _) = facing_boss(3, 55);
        let at = spot(&a, 60.0, 38.0);
        until(&mut a, at, 5, |a| step_of(a) == 0).expect("it fights");
        a.arena.wet_the_ground(wet, |_| true);
        let upper = rods(&a)[0];
        assert!(call(&mut a, upper, at));
        stay(&mut a, at);
        stay(&mut a, at);
        let arms = [
            "first blue suckers",
            "blue suckers",
            "first green suckers",
            "green suckers",
            "first red suckers",
            "red suckers",
        ];
        arms.iter().filter(|s| a.arena.wear_of(s) > 0.4).count()
    };
    assert_eq!((struck(true), struck(false)), (3, 0));
}

/// Level 56: he comes out over a wet yard, she over a dry one; neither in between.
#[test]
fn he_comes_out_when_it_rains_and_she_when_it_does_not() {
    let (mut a, _) = facing_boss(3, 56);
    let at = spot(&a, 0.0, 90.0);
    let out = |a: &mut Adventure, share: f32| {
        for _ in 0..200 {
            let c = middle(room_of(a));
            a.arena.wet_the_ground(true, |p| p.0 - c.0 < -72.0 + 144.0 * share);
            a.arena.wet_the_ground(false, |p| p.0 - c.0 >= -72.0 + 144.0 * share);
            stay(a, at);
        }
        ["his coat", "her dress"].map(|p| a.arena.boss_part_is_bare(p))
    };
    until(&mut a, at, 5, |a| step_of(a) == 0).expect("it wakes");
    assert_eq!(out(&mut a, 0.0), [false, true]);
    assert_eq!(out(&mut a, 0.4), [false, false]);
    assert_eq!(out(&mut a, 1.0), [true, false]);
}

/// Level 57: who stays in the middle of the road is only run at by the hounds; who does not is ridden
/// over.
#[test]
fn the_hunt_goes_by_on_both_sides_of_the_road() {
    let (mut a, _) = facing_boss(3, 57);
    let road = |a: &Adventure| match a.arena.storm_sight() {
        Some(crate::arena::StormSight::Road { from, to, .. }) => Some((from, to)),
        _ => None,
    };
    let at = spot(&a, 0.0, 0.0);
    for on_it in [true, false] {
        until(&mut a, at, 25, |a| step_of(a) == 0 && road(a).is_some()).expect("a horn");
        let (from, to) = road(&a).unwrap();
        let (x, y) = middle_of(from, to);
        let c = middle(room_of(&a));
        // Beside it: on the side where there is more room.
        let (far, long) = ((c.0 - x, c.1 - y), (c.0 - x).hypot(c.1 - y).max(1.0));
        let aside = if on_it { 0.0 } else { 50.0 };
        let there = (x + aside * far.0 / long, y + aside * far.1 / long);
        until(&mut a, there, 3, |a| step_of(a) == 1).expect("they come");
        let mut hits = 0;
        let hounds = 170;
        for t in 0..460 {
            a.arena.move_player_to(there);
            // Before the hounds only.
            let hit = a.step(Input::default()).0.hit;
            hits += u32::from(hit && (t < hounds || !on_it));
            a.arena.add_hull(1);
        }
        assert_eq!(hits > 0, !on_it, "{hits} hits, on the road {on_it}");
        until(&mut a, at, 20, |a| step_of(a) == 0);
    }
}

fn middle_of(a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

/// Level 58: with all of it over one water it empties; lightning does nothing but fill it.
#[test]
fn a_jar_empties_through_its_own_chain() {
    let (mut a, _) = facing_boss(3, 58);
    let at = spot(&a, 168.0, 0.0);
    let emptied = |a: &Adventure| step_of(a) == 100;
    until(&mut a, at, 5, |a| step_of(a) == 0).expect("it walks");
    assert!(until(&mut a, at, 14, emptied).is_none(), "over dry ground");
    a.arena.wet_the_ground(true, |_| true);
    until(&mut a, at, 20, emptied).expect("over water");
    assert!(a.arena.wear_of("blue spark") > 0.3);
}

/// Level 59: a bolt goes up the water of a gate that is open, and wears its bar.
#[test]
fn a_bolt_goes_up_the_water_of_a_gate() {
    let (mut a, _) = facing_boss(3, 59);
    let at = spot(&a, 40.0, 95.0);
    let bars = ["green bar", "blue bar", "red bar"];
    let pours = |a: &Adventure| play_of(a).and_then(|p| p.each.iter().position(|d| d.what == 2));
    until(&mut a, at, 12, |a| pours(a).is_some()).expect("one opens");
    let k = pours(&a).unwrap();
    // From left to right, as its gates.
    let mut rods = rods(&a);
    rods.sort_by(|&i, &j| {
        let x = |i: usize| a.arena.as_in_its_frame(a.arena.structures()[i].center()).0;
        x(i).total_cmp(&x(j))
    });
    until(&mut a, at, 1, |_| false);
    assert!(call(&mut a, rods[k], at));
    stay(&mut a, at);
    assert!(a.arena.wear_of(bars[k]) > 0.2, "{k}");
}

/// Level 60: nothing one fires hurts the cloud; a horn under it does, and its heart comes last.
#[test]
fn only_its_own_lightning_hurts_the_cloud() {
    let (mut a, _) = facing_boss(3, 60);
    let lights = ["first light", "second light", "last light"];
    let worn = |a: &Adventure| lights.iter().map(|l| a.arena.wear_of(l)).sum::<f32>();
    // By a horn whose line is wet: it comes over it.
    let at = spot(&a, 108.0, -40.0);
    until(&mut a, at, 5, |a| step_of(a) == 0).expect("it wakes");
    for t in 0..180 * 6u64 {
        a.arena.move_player_to(at);
        let q = a.arena.point_of(0);
        // One key, then the other: both would call it.
        let fire = [t % 360 < 180, t % 360 >= 180];
        a.step(Input { fire, aim: (q.0 - at.0, q.1 - at.1), ..Input::default() });
        a.arena.add_hull(1);
    }
    assert_eq!(worn(&a), 0.0);
    let rod = rods(&a)[0];
    let opened = (0..40).any(|_| {
        a.arena.wet_the_ground(true, |_| true);
        call(&mut a, rod, at);
        until(&mut a, at, 2, |_| false);
        play_of(&a).is_some_and(|p| p.each[1].what == 1)
    });
    assert!(opened && worn(&a) >= 2.0, "{}", worn(&a));
    until(&mut a, at, 3, |a| a.arena.boss_part_is_bare("heart")).expect("in its eye");
}

/// Whatever is broken, one who leaves its room and comes back finds something to fight, that ends.
#[test]
fn a_fight_goes_on_for_who_comes_back() {
    for level in 51..=60 {
        for (seed, gone) in [(3, 0), (4, 1), (5, 2), (6, 3), (7, 4), (8, 5)] {
            let (mut a, _) = facing_boss(seed, level);
            let inside = spot(&a, 0.0, 95.0);
            let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
            until(&mut a, inside, 6 + seed, |_| false);
            // Those that come first in the fight, but one.
            let breaks: Vec<usize> = a.arena.boss().unwrap().to_break().collect();
            let mut limbs: Vec<usize> = a.arena.boss().unwrap().parts(Role::Limb).collect();
            limbs.extend(breaks.iter().filter(|i| !limbs.contains(i)).copied().collect::<Vec<_>>());
            let count = gone.min(limbs.len() - 1);
            limbs.into_iter().take(count).for_each(|i| a.arena.break_part(i));
            until(&mut a, inside, seed, |_| false);
            until(&mut a, away, 3, |_| false);
            until(&mut a, inside, 45, |a| {
                let boss = a.arena.boss().unwrap();
                // The cloud is only hurt by its horns.
                a.arena.boss_has("first light")
                    || a.arena.boss_has("second light")
                    || boss.to_break().any(|i| {
                        let s = &a.arena.structures()[i];
                        !s.is_broken() && !s.is_aloft() && !a.arena.is_sheltered(i)
                    })
            })
            .unwrap_or_else(|| panic!("level {level}, {gone} gone: nothing to fight any more"));
        }
    }
}

/// To the end of the fight, each does all it is told to: a step too short for what it does is cut.
#[test]
fn no_step_ends_before_what_its_rule_does() {
    // The last one left of the Weather House still opens his umbrella.
    let (mut a, _) = facing_boss(3, 56);
    let at = spot(&a, 0.0, 90.0);
    until(&mut a, at, 5, |a| step_of(a) == 0);
    break_named(&mut a, &["her dress"]);
    let drops = |a: &Adventure| a.arena.projectiles().len() > 4;
    let rained = (0..180 * 30).any(|_| {
        a.arena.wet_the_ground(true, |_| true);
        stay(&mut a, at);
        drops(&a)
    });
    assert!(rained, "his umbrella");
    // The Raiju, its belly bare, still comes down by itself.
    let (mut a, _) = facing_boss(3, 52);
    let at = spot(&a, 0.0, 0.0);
    until(&mut a, at, 5, |a| a.arena.glows_at().is_some());
    break_named(&mut a, &["back", "underfur"]);
    let pants = |a: &Adventure| step_of(a) == 2 && a.arena.boss_part_is_bare("belly");
    until(&mut a, at, 30, pants).expect("down by itself");
}
