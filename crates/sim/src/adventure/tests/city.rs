// SPDX-License-Identifier: GPL-3.0-or-later
//! The bosses of the City under the Sand: what each one is about.

use super::*;
use crate::arena::{Dust, SandState};
use crate::tuning::SHOT_LEVELS;

/// The keys that fire that color.
fn keys(color: f32) -> [bool; 2] {
    [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]]
}

/// Fires that color from there at what `at` tells, alive, until this is so or so many seconds.
fn fire_until(
    a: &mut Adventure,
    from: impl Fn(&Adventure) -> (f32, f32),
    color: f32,
    at: impl Fn(&Adventure) -> (f32, f32),
    seconds: u64,
    so: impl Fn(&Adventure) -> bool,
) -> Option<f32> {
    (0..180 * seconds).find_map(|t| {
        let (from, to) = (from(a), at(a));
        a.arena.move_player_to(from);
        a.step(Input { fire: keys(color), aim: (to.0 - from.0, to.1 - from.1), ..Input::default() });
        a.arena.add_hull(1);
        so(a).then_some(t as f32 / 180.0)
    })
}

/// The step its fight is in.
fn step_of(a: &Adventure) -> usize {
    play_of(a).map_or(usize::MAX, |p| p.step)
}

/// Level 41: the ring round its hole smothers all that is fired at it; a window does not.
#[test]
fn the_ring_of_the_ant_lion_is_its_shield() {
    let [_, green, _] = SHOT_LEVELS;
    let worn = |glass: bool| {
        let (mut a, _) = facing_boss(3, 41);
        let c = middle(lair(&a));
        // In its hole, up again.
        until(&mut a, c, 12, |a| step_of(a) == 2);
        if glass {
            a.arena.turn_the_sand(SandState::Glass, |_| true);
        }
        let hump = |a: &Adventure| a.arena.boss_body(0).unwrap().0;
        fire_until(&mut a, |_| c, green, hump, 1, |_| false);
        ["left hump", "right hump"].map(|h| a.arena.wear_of(h)).into_iter().fold(0.0, f32::max)
    };
    let (sand, glass) = (worn(false), worn(true));
    println!("{sand} through sand, {glass} through glass");
    assert!(glass > 0.01 && sand < 0.2 * glass, "{sand} through sand, {glass} through glass");
}

/// Level 42: red on the heap round its sting holds it; else it is out again soon.
#[test]
fn a_sting_in_glass_is_caught() {
    let caught = |color: f32| {
        let (mut a, _) = facing_boss(3, 42);
        let c = middle(lair(&a));
        until(&mut a, c, 15, |a| a.arena.heap_round_the_sting().is_some()).expect("it stings");
        let sting = |a: &Adventure| a.arena.heap_round_the_sting().map_or(c, |h| h.0);
        // On the other side of it than its body.
        let from = move |a: &Adventure| {
            let (s, b) = (sting(a), a.arena.boss_body(0).unwrap().0);
            let far = (s.0 - b.0).hypot(s.1 - b.1).max(1.0);
            (s.0 + 55.0 * (s.0 - b.0) / far, s.1 + 55.0 * (s.1 - b.1) / far)
        };
        fire_until(&mut a, from, color, sting, 3, |a| a.arena.heap_round_the_sting().is_some_and(|h| h.2))
    };
    let (red, blue) = (caught(SHOT_LEVELS[2]), caught(SHOT_LEVELS[0]));
    println!("red {red:?}, blue {blue:?}");
    assert!(red.is_some_and(|s| s < 2.5) && blue.is_none(), "{red:?}, {blue:?}");
}

/// Level 43: its head takes no harm; the end of its tail gone, it bursts, a second later.
#[test]
fn a_tear_bursts_from_its_tail() {
    let (mut a, _) = facing_boss(3, 43);
    let c = middle(lair(&a));
    until(&mut a, c, 5, |a| a.arena.is_a_whole_tear(0)).expect("the first one");
    let head = |a: &Adventure| a.arena.boss_body(0).unwrap().0;
    break_named(&mut a, &["first end"]);
    let gone = until(&mut a, c, 4, |a| !a.arena.has_a_body(0));
    println!("{gone:?}, at {:?}", head(&a));
    assert!(gone.is_some_and(|s| s > 0.7 && s < 1.6), "{gone:?}");
    assert!(until(&mut a, c, 8, |a| a.arena.is_a_whole_tear(1) && a.arena.is_a_whole_tear(2)).is_some());
}

/// Level 44: a heart is only hit through a pane that lets its color by.
#[test]
fn a_heart_is_hit_through_its_own_pane() {
    let (mut a, _) = facing_boss(3, 44);
    let mut by_pane = std::collections::BTreeMap::new();
    let angle = a.arena.front_of(0);
    let heart = named(&a, "blue heart")[0];
    for _ in 0..180 * 40 {
        let q = a.arena.structures()[heart].center();
        let from = (q.0 + 62.0 * angle.cos(), q.1 + 62.0 * angle.sin());
        let was = a.arena.wear_of("blue heart");
        a.arena.move_player_to(from);
        a.step(Input { fire: [true, false], aim: (q.0 - from.0, q.1 - from.1), ..Input::default() });
        a.arena.add_hull(1);
        if let Some(play) = play_of(&a).filter(|p| p.step != usize::MAX) {
            // Not while what came through the last one is still about.
            if a.arena.tick() - play.from > 90 {
                let pane = crate::arena::pane_before(0, play.notes[0] as usize);
                *by_pane.entry(format!("{pane:?}")).or_insert(0.0) += a.arena.wear_of("blue heart") - was;
            }
            a.arena.mend_it("blue heart");
        }
    }
    println!("{by_pane:?}");
    let of = |dust: Dust| by_pane.get(&format!("{dust:?}")).copied().unwrap_or(0.0);
    assert!(of(Dust::Blue) > 0.2 && of(Dust::Red) < 0.05 * of(Dust::Blue), "{by_pane:?}");
}

/// Level 45: the song breaks a seal through its own glass, and through no other.
#[test]
fn a_song_breaks_the_seal_of_its_glass() {
    for (dust, seal) in [(None, None), (Some(Dust::Red), Some("hot seal")), (Some(Dust::Blue), Some("cold seal"))] {
        let (mut a, _) = facing_boss(3, 45);
        let room = lair(&a);
        let corner = (room.0 as f32 + 10.0, room.1 as f32 + 10.0);
        // Kept as glass, whatever the wind does.
        for _ in 0..180 * 30 {
            if let Some(dust) = dust {
                a.arena.melt_the_dust(dust);
            }
            a.arena.move_player_to(corner);
            a.step(Input::default());
            a.arena.add_hull(1);
        }
        let worn = ["hot seal", "cold seal"].map(|s| (s, a.arena.wear_of(s) > 0.3));
        println!("{dust:?}: {worn:?}");
        assert!(worn.iter().all(|&(name, is)| is == (Some(name) == seal)), "{dust:?}: {worn:?}");
    }
}

/// Level 46: red turns its ball to glass, and it falls on its back.
#[test]
fn a_ball_of_glass_throws_the_beetle() {
    let falls = |color: f32| {
        let (mut a, _) = facing_boss(3, 46);
        let c = middle(lair(&a));
        until(&mut a, c, 4, |a| step_of(a) != usize::MAX);
        let ball = |a: &Adventure| a.arena.ball().map_or(c, |b| b.0);
        let from = move |a: &Adventure| {
            let (b, me) = (ball(a), c);
            let far = (me.0 - b.0).hypot(me.1 - b.1).max(1.0);
            if far > 30.0 {
                (b.0 + 62.0 * (me.0 - b.0) / far, b.1 + 62.0 * (me.1 - b.1) / far)
            } else {
                (b.0, b.1 + 62.0)
            }
        };
        fire_until(&mut a, from, color, ball, 8, |a| step_of(a) == 100)
    };
    let (red, blue) = (falls(SHOT_LEVELS[2]), falls(SHOT_LEVELS[0]));
    println!("red {red:?}, blue {blue:?}");
    assert!(red.is_some() && blue.is_none(), "{red:?}, {blue:?}");
}

/// On its back, its cases gone, its belly is there to be hit; left and met again, it has a ball.
#[test]
fn the_beetle_on_its_back_shows_its_belly() {
    let (mut a, _) = facing_boss(3, 46);
    let c = middle(lair(&a));
    until(&mut a, c, 4, |a| step_of(a) != usize::MAX);
    break_named(&mut a, &["left case", "right case"]);
    // It falls by itself after its next kick.
    let corner = (c.0 + 150.0, c.1 + 115.0);
    until(&mut a, corner, 40, |a| step_of(a) == 100).expect("it falls");
    until(&mut a, corner, 1, |a| a.arena.tick() % 60 == 0);
    let belly = named(&a, "belly")[0];
    let at = |a: &Adventure| a.arena.structures()[belly].center();
    let b = a.arena.structures()[belly].bounds();
    assert!((b.2 - b.0) * (b.3 - b.1) > 300, "all of it shows: {b:?}");
    let from = |a: &Adventure| {
        // From behind, where nothing covers it.
        let (q, angle) = (at(a), a.arena.front_of(0));
        let there = |off: f32| (q.0 - 55.0 * (angle + off).cos(), q.1 - 55.0 * (angle + off).sin());
        [0.0, 0.4, -0.4, 0.8, -0.8].map(there).into_iter().find(|p| a.arena.fits(p.0, p.1)).unwrap_or(there(0.0))
    };
    let worn = fire_until(&mut a, from, SHOT_LEVELS[2], at, 3, |a| a.arena.wear_of("belly") > 0.1);
    assert!(
        worn.is_some(),
        "red hurts it: {}, step {}, ball {:?}, belly {b:?}, from {:?}",
        a.arena.wear_of("belly"),
        step_of(&a),
        a.arena.ball(),
        from(&a)
    );
    // Gone, and back: whatever became of its ball, there is one.
    let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
    until(&mut a, away, 2, |_| false);
    until(&mut a, c, 8, |a| step_of(a) < 100 && a.arena.ball().is_some()).expect("its ball");
}

/// Level 41: who comes too near has it throw itself out of its hole, and lie there.
#[test]
fn the_ant_lion_lies_there_after_it_snapped() {
    let (mut a, _) = facing_boss(3, 41);
    let c = middle(lair(&a));
    until(&mut a, c, 12, |a| step_of(a) == 2).expect("in its hole");
    let was = a.arena.boss_body(0).unwrap().0;
    let far = (c.0 - was.0).hypot(c.1 - was.1);
    // Through a breach of its ring.
    a.arena.turn_the_sand(SandState::Bare, |_| true);
    let near = (was.0 + 50.0 * (c.0 - was.0) / far, was.1 + 50.0 * (c.1 - was.1) / far);
    until(&mut a, near, 12, |a| step_of(a) == 101).expect("it snaps");
    until(&mut a, c, 1, |_| false);
    let now = a.arena.boss_body(0).unwrap().0;
    assert!((now.0 - was.0).hypot(now.1 - was.1) > 40.0, "{was:?}, then {now:?}");
    assert!(until(&mut a, c, 5, |a| step_of(a) != 101).is_some_and(|s| s > 1.0));
}

/// Level 47: red on its neck, and what flies hangs in the air; then goes on.
#[test]
fn time_stands_still_once_the_trickle_is_set() {
    let (mut a, _) = facing_boss(3, 47);
    let c = middle(lair(&a));
    let away = (c.0, c.1 + 90.0);
    until(&mut a, away, 8, |a| a.arena.projectiles().iter().any(|p| !p.is_waiting())).expect("grains");
    let neck = named(&a, "neck")[0];
    a.arena.wound_structure(neck, 0.7);
    until(&mut a, away, 1, |a| step_of(a) == 100).expect("it sets");
    let places = |a: &Adventure| a.arena.projectiles().iter().map(|p| p.at).collect::<Vec<_>>();
    let was = places(&a);
    until(&mut a, away, 2, |_| false);
    assert!(!was.is_empty() && places(&a) == was, "they hang");
    assert!(a.arena.boss_part_is_bare("left hinge"));
    until(&mut a, away, 4, |a| step_of(a) != 100).expect("it cracks");
    until(&mut a, away, 1, |_| false);
    assert_ne!(places(&a), was, "they go on");
}

/// Level 48: ships and waves go through what is not there, and what it throws hurts nobody.
#[test]
fn nothing_meets_a_mirage() {
    let (mut a, _) = facing_boss(3, 48);
    let c = middle(lair(&a));
    until(&mut a, c, 12, |a| step_of(a) == 2).expect("they stand");
    let there = a.arena.where_they_are();
    assert_eq!(there.len(), 2, "one of them is false");
    let is_solid = |at: (f32, f32)| {
        (0..12)
            .any(|k| (0..12).any(|j| a.arena.is_wall((at.0 - 30.0) as usize + 5 * k, (at.1 - 28.0) as usize + 5 * j)))
    };
    assert!(is_solid(there[0]) && !is_solid(there[1]));
    until(&mut a, c, 3, |a| a.arena.projectiles().iter().any(|p| p.is_air())).expect("it throws air");
}

/// Level 49: glass shelters from the great gust; sand is blown off, and does not.
#[test]
fn glass_shelters_from_the_wind_and_sand_does_not() {
    let hit = |glass: bool| {
        let (mut a, _) = facing_boss(3, 49);
        let c = middle(lair(&a));
        until(&mut a, c, 12, |a| step_of(a) == 1).expect("it gathers");
        if glass {
            a.arena.turn_the_sand(SandState::Glass, |_| true);
        }
        let way = a.arena.wall_of_wind().unwrap().way;
        // Behind the heap in the middle of the second row the wind meets.
        let behind = (c.0 + way * (66.0 + 16.0), c.1);
        let mut hit = false;
        for _ in 0..180 * 5 {
            a.arena.move_player_to(behind);
            hit |= a.step(Input::default()).0.hit;
            a.arena.add_hull(1);
        }
        hit
    };
    assert_eq!((hit(false), hit(true)), (true, false));
}

/// Level 50: blue breaks his bell while it glows, and leaves him stunned; red does not.
#[test]
fn blue_breaks_a_bell_that_glows() {
    let breaks = |color: f32| {
        let (mut a, _) = facing_boss(3, 50);
        let c = middle(lair(&a));
        let away = (c.0, c.1 + 85.0);
        until(&mut a, away, 8, |a| step_of(a) == 1).expect("his bell");
        let him = |a: &Adventure| a.arena.boss_body(0).unwrap().0;
        fire_until(&mut a, |_| away, color, him, 4, |a| step_of(a) == 100)
    };
    let (blue, red) = (breaks(SHOT_LEVELS[0]), breaks(SHOT_LEVELS[2]));
    println!("blue {blue:?}, red {red:?}");
    assert!(blue.is_some_and(|s| s < 3.0) && red.is_none(), "{blue:?}, {red:?}");
}

/// Shut in a bell of their own, blue lets them out; who does nothing loses one point, and is out.
#[test]
fn blue_lets_one_out_of_a_bell() {
    for fires in [true, false] {
        let (mut a, _) = facing_boss(3, 50);
        let c = middle(lair(&a));
        let at = (c.0, c.1 + 100.0);
        break_named(&mut a, &["pipe"]);
        let is_shut = |a: &Adventure| play_of(a).is_some_and(|p| p.bare[0] > 0);
        until(&mut a, at, 40, is_shut).expect("shut in");
        let (mut hits, mut out) = (0, None);
        for t in 0..180 * 5 {
            let e = a.step(Input { fire: [fires, false], ..Input::default() }).0;
            hits += e.hit as u32;
            if !is_shut(&a) {
                out = Some(t as f32 / 180.0);
                break;
            }
        }
        println!("fires {fires}: out after {out:?}, {hits} hits");
        assert_eq!(hits, u32::from(!fires));
        assert!(out.is_some_and(|s| if fires { s < 1.5 } else { s > 3.5 }), "{out:?}");
    }
}

/// Level 49: however often one heats it, its great gust comes; and running at it is no way through.
#[test]
fn the_simoom_blows_whoever_heats_it() {
    let (mut a, _) = facing_boss(2, 49);
    let room = lair(&a);
    let c = middle(room);
    let foot = (c.0, room.3 as f32 - 40.0);
    until(&mut a, foot, 12, |a| step_of(a) == 0).expect("it wanders");
    let whirl = |a: &Adventure| a.arena.whirl_of_sand().unwrap().at;
    fire_until(&mut a, |_| foot, SHOT_LEVELS[2], whirl, 30, |a| step_of(a) == 100).expect("heated");
    until(&mut a, foot, 12, |a| step_of(a) != 100).unwrap();
    assert_eq!(step_of(&a), 1, "it gathers its wind");
    until(&mut a, foot, 12, |a| step_of(a) == 2).expect("it blows");
    a.arena.turn_the_sand(SandState::Bare, |_| true);
    let gust = a.arena.wall_of_wind().unwrap();
    let y = if gust.gap.0 > c.1 { room.1 as f32 + 40.0 } else { room.3 as f32 - 40.0 };
    a.arena.move_player_to((c.0 + 60.0 * gust.way, y));
    let hit = (0..330).any(|_| a.step(Input { move_dir: (-gust.way, 0.0), ..Input::default() }).0.hit);
    assert!(hit, "one went through it");
}
