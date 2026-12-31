// SPDX-License-Identifier: GPL-3.0-or-later
//! What is true of every boss. `BOSS_LEVEL=18 cargo test every_boss` tries one
//! alone.

use super::*;
use crate::path_gen::GiftKind;
use crate::structure::holds;

#[test]
fn a_boss_waits_at_the_end_of_its_level_facing_the_way_in() {
    // Not the Silence: nothing of it stands there, it is the dark of the whole room.
    let all = levels_with_a_boss().filter(|&l| l != 100);
    for (level, kind) in all.filter_map(|l| boss_of(l).map(|k| (l, k))) {
        for seed in 0..60 {
            let a = Adventure::new(seed, level);
            let boss = a.arena.boss().unwrap_or_else(|| panic!("seed {seed}, level {level}: no room for {kind:?}"));
            assert!(!boss.is_awake());
            // In front of it, room to fly.
            let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap();
            let there = boss.every_part().map(|i| &a.arena.structures()[i]).filter(|s| !s.is_broken());
            let boxes = there.map(|s| s.bounds());
            let b = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap();
            let front = match boss.facing() {
                Side::Left => b.0 - end.bounds.0,
                Side::Right => end.bounds.2 - b.2,
                Side::Top => b.1 - end.bounds.1,
                Side::Bottom => end.bounds.3 - b.3,
            };
            // Planted in the middle: room all around it.
            let enough = if kind.is_planted() { 20 } else { 70 };
            assert!(front >= enough, "seed {seed}, level {level}: {front} cells in front");
        }
    }
}

/// From the way in one gets to most of the room: a brook lay before that of the Log Driver, the Dahu slept in
/// its own, a plate hung over that of the Door; whoever is put in the room by hand never sees it.
#[test]
fn nothing_shuts_the_way_in_to_a_boss() {
    const STEP: usize = 4;
    let mut shut: Vec<(u32, u64, usize, usize)> = Vec::new();
    for level in levels_with_a_boss() {
        for seed in 0..16 {
            let mut a = Adventure::new(seed, level);
            assert!(a.go_to_boss());
            let number = a.path.rooms.iter().position(|r| r.kind == RoomKind::End).unwrap();
            let gate = a.path.passages.iter().find(|p| p.to == number).unwrap().gate;
            let (room, from) = (a.path.rooms[number].bounds, middle(gate));
            // A short way between the two; the door is not there for who comes in.
            let far = |at: (f32, f32)| (at.0 - from.0).abs().max((at.1 - from.1).abs());
            let is_free = |at: (f32, f32)| holds(gate, at) || a.arena.fits(at.0, at.1);
            let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
            let mut inside = 0;
            while let Some((i, j)) = todo.pop() {
                let at = (from.0 + (i * STEP as i64) as f32, from.1 + (j * STEP as i64) as f32);
                if !(far(at) < 60.0 || holds(room, at)) || !is_free(at) || !seen.insert((i, j)) {
                    continue;
                }
                inside += holds(room, at) as usize;
                todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
            }
            let all = (room.2 - room.0) * (room.3 - room.1) / (STEP * STEP);
            if inside * 6 <= all {
                shut.push((level, seed, inside, all));
            }
        }
    }
    assert!(shut.is_empty(), "level, seed, places reached of all: {shut:?}");
}

#[test]
fn a_boss_loses_its_limbs_then_its_plate_then_the_fight() {
    // Those that have a plate.
    [2, 4, 6].into_iter().for_each(loses_in_order);
}

fn loses_in_order(level: u32) {
    let (mut a, _) = facing_boss(1, level);
    let from = (a.arena.player().x, a.arena.player().y);
    let standing = |a: &Adventure, role| {
        let boss = a.arena.boss().unwrap();
        boss.parts(role).filter(|&i| !a.arena.structures()[i].is_broken()).count()
    };
    // Worn already: the order is what counts here.
    for role in [Role::Limb, Role::Core] {
        let parts: Vec<usize> = a.arena.boss().unwrap().parts(role).collect();
        parts.into_iter().for_each(|i| a.arena.wound_structure(i, 0.8));
    }
    // Aims at a part, with the color that breaks it.
    let mut stages = vec![(2, 1, 1)];
    for _ in 0..180 * 120 {
        let boss = a.arena.boss().unwrap();
        let target = boss.to_break().find(|&i| !a.arena.structures()[i].is_broken());
        let Some(i) = target else { break };
        let color = a.arena.structures()[i].color().unwrap();
        if a.arena.boss().unwrap().kind() == BossKind::Ammout {
            go_round(&mut a, color);
        }
        let (x, y) = a.arena.structures()[i].center();
        let p = a.arena.player();
        let fire = [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]];
        let input = Input { fire, aim: (x - p.x, y - p.y), ..Input::default() };
        let (_, progress) = a.step(input);
        let stage = (standing(&a, Role::Limb), standing(&a, Role::Plate), standing(&a, Role::Core));
        if stages.last() != Some(&stage) {
            stages.push(stage);
        }
        if progress.completed {
            break;
        }
        // Nobody dodges here: kept alive, and in the room.
        a.arena.add_hull(1);
        if !a.arena.in_the_lair() {
            a.arena.move_player_to(from);
        }
    }
    assert_eq!(stages, [(2, 1, 1), (1, 1, 1), (0, 0, 1), (0, 0, 0)], "level {level}");
    assert!(a.is_completed() && a.arena.boss().unwrap().is_beaten());
    assert_eq!(standing(&a, Role::Armor), 0, "all of it is gone");
}

#[test]
fn a_strike_wounds_throws_and_death_heals_the_boss() {
    let (mut a, out) = facing_carcinos(2);
    let hull = a.arena.player().hull();
    let struck = (0..180 * 30).find(|_| a.step(Input::default()).0.hit).expect("never struck");
    assert!(struck > 180, "without a warning");
    assert_eq!(a.arena.player().hull(), hull - 1);
    let v = a.arena.player().velocity();
    assert!(v.0 * out.0 + v.1 * out.1 > 1.0, "thrown the wrong way: {v:?}");
    // Wounded, the boss is whole again once the player is back.
    let claw = a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
    a.arena.wound_structure(claw, 0.5);
    assert!(a.arena.structures()[claw].damage() > 0.4);
    let before =
        a.arena.boss().unwrap().parts(Role::Limb).map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>();
    // It mends while the player is out of its room.
    let boss_room = a.arena.player();
    let inside = (boss_room.x, boss_room.y);
    let start = a.path.map.start;
    a.arena.move_player_to(start);
    (0..180).for_each(|_| drop(a.step(Input::default())));
    assert!((0.3..0.42).contains(&a.arena.structures()[claw].damage()), "a tenth in a second");
    a.arena.move_player_to(inside);
    a.come_back();
    assert_eq!(a.arena.structures()[claw].damage(), 0.0);
    assert!(!a.arena.boss().unwrap().is_awake());
    let after = a.arena.boss().unwrap().parts(Role::Limb).map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>();
    assert_ne!(before, after, "it went back to its place");
}

/// What runs through the room gets to the end of the way it showed, wherever the player is but
/// right in it: no wall stops it.
#[test]
fn a_boss_gets_where_it_shows_it_will_run() {
    for level in levels_with_a_boss() {
        for (k, seed) in (0..3).map(|k| (k, 5 + k)) {
            let (mut a, _) = facing_boss(seed, level);
            a.arena.still_the_waves();
            let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let corner = [(room.0 as f32 + 6.0, room.1 as f32 + 6.0), (room.2 as f32 - 6.0, room.1 as f32 + 40.0)];
            let (mut last, mut ways, mut short) = (None, 0, 0);
            for t in 0..180 * 40 {
                // In a corner, along a wall, or here and there.
                let to = if k < 2 {
                    corner[k as usize]
                } else {
                    (room.0 as f32 + 20.0 + (t / 9 % 200) as f32, room.3 as f32 - 8.0)
                };
                let p = a.arena.player();
                a.step(Input { move_dir: (to.0 - p.x, to.1 - p.y), ..Input::default() });
                a.arena.add_hull(1);
                let now = a.arena.runs();
                if let (Some((at, to, _)), true) = (last, now.is_none()) {
                    let (at, to): ((f32, f32), (f32, f32)) = (at, to);
                    ways += 1;
                    // But for who falls in on the way.
                    let stops = a.arena.is_held() || a.arena.is_in_open_water(at);
                    // The halves of the Mountain run to each other: they stop where they touch.
                    let near = if level == 36 { 46.0 } else { 14.0 };
                    short += usize::from((to.0 - at.0).hypot(to.1 - at.1) > near && !stops);
                }
                last = now;
            }
            assert!(short * 5 <= ways, "level {level}, seed {seed}: {short} of {ways} ways not gone to the end");
        }
    }
}

#[test]
fn nobody_hides_from_a_boss_in_a_niche_of_its_room() {
    // On the sides the way in does not come from, wherever the player can
    // be is in its room.
    for (level, seed) in levels_with_a_boss().flat_map(|l| (0..15).map(move |s| (l, s))) {
        let mut a = Adventure::new(seed, level);
        let (number, end) = a.path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).unwrap();
        let facing = way_in(end, a.path.passages.iter().find(|p| p.to == number).unwrap().gate);
        let (left, top, right, bottom) = end.bounds;
        // Flown to from the middle of the room, never through the way in.
        let start = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
        let mut todo = vec![(start.0 as usize, start.1 as usize)];
        let mut seen = std::collections::BTreeSet::new();
        while let Some((x, y)) = todo.pop() {
            let way_in = match facing {
                Side::Left => x < left,
                Side::Right => x >= right,
                Side::Top => y < top,
                Side::Bottom => y >= bottom,
            };
            // The boss asleep there is no wall.
            let on_the_boss = (left..right).contains(&x) && (top..bottom).contains(&y);
            if way_in || !(on_the_boss || a.arena.fits(x as f32, y as f32)) || !seen.insert((x, y)) {
                continue;
            }
            a.arena.move_player_to((x as f32, y as f32));
            assert!(a.arena.in_the_lair(), "level {level}, seed {seed}: ({x}, {y})");
            todo.extend([(x + 2, y), (x - 2, y), (x, y + 2), (x, y - 2)]);
        }
        assert!(seen.len() > 5000, "{} places", seen.len());
    }
}

#[test]
fn a_boss_cannot_be_hurt_from_out_of_its_room() {
    // Blue held on it from the way in, for longer than its claws take.
    let mut a = Adventure::new(1, 4);
    a.go_to_boss();
    let facing = a.arena.boss().unwrap().facing();
    let (out_x, out_y) = outward(facing);
    let p = *a.arena.player();
    let outside = (1..60).map(|k| (p.x + out_x * k as f32, p.y + out_y * k as f32)).find(|&(x, y)| {
        a.arena.move_player_to((x, y));
        !a.arena.in_the_lair() && a.arena.fits(x, y)
    });
    a.arena.put_player(outside.expect("a way in"));
    for _ in 0..180 * 9 {
        let input = Input { fire: [true, false], aim: (-out_x, -out_y), ..Input::default() };
        let events = a.step(input).0;
        assert!(!events.boss_woke && events.broken.is_empty());
    }
    assert!(a.arena.boss().unwrap().parts(Role::Limb).all(|i| a.arena.structures()[i].damage() == 0.0));
}

#[test]
fn a_boss_stays_whole_as_it_moves_and_never_walls_the_player_in() {
    // The player flies into it at random: parts keep together, walls go
    // with them, and the player is never in one.
    for (seed, level) in [(0, 2), (1, 4), (1, 6)] {
        let mut rng = crate::rng::Rng::new(seed);
        let mut a = Adventure::new(seed, level);
        a.go_to_boss();
        let places = |a: &Adventure| {
            let boss = a.arena.boss().unwrap();
            let parts = boss.every_part();
            parts.map(|i| a.arena.structures()[i].position()).collect::<Vec<_>>()
        };
        let (mut first, mut facing) = (places(&a), a.arena.boss().unwrap().facing());
        let mut dir = (0.0, 0.0);
        for t in 0..180 * 8 {
            if t % 60 == 0 {
                dir = (rng.unit() * 2.0 - 1.0, rng.unit() * 2.0 - 1.0);
            }
            a.step(Input { move_dir: dir, ..Input::default() });
            a.arena.add_hull(1);
            let now = places(&a);
            if a.arena.boss().unwrap().facing() != facing {
                // It turned: from now on, as it is now.
                (first, facing) = (now.clone(), a.arena.boss().unwrap().facing());
            }
            let shift = |k: usize| (now[k].0 as i64 - first[k].0 as i64, now[k].1 as i64 - first[k].1 as i64);
            assert!((0..now.len()).all(|k| shift(k) == shift(0)), "seed {seed}, tick {t}: it came apart");
            let p = a.arena.player();
            assert!(a.arena.fits(p.x, p.y), "seed {seed}, tick {t}: the player is in a wall");
            if t % 90 == 0 {
                let boss = a.arena.boss().unwrap();
                let cells = boss.every_part().flat_map(|i| a.arena.structures()[i].cells());
                assert!(cells.into_iter().all(|(x, y)| a.arena.is_wall(x, y)), "seed {seed}, tick {t}");
            }
        }
    }
}

#[test]
fn a_boss_turns_to_the_player_instead_of_shutting_them_in() {
    for (seed, level) in [(0, 2), (0, 4), (1, 4), (1, 6), (1, 8), (1, 10)] {
        for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
            let mut a = Adventure::new(seed, level);
            a.go_to_boss();
            a.step(Input::default());
            let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap();
            // Next to it on that side, or in a corner between its legs.
            let boxes = |a: &Adventure| {
                let boss = a.arena.boss().unwrap();
                let parts = boss.every_part().map(|i| a.arena.structures()[i].bounds());
                parts.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap()
            };
            let (x0, y0, x1, y1) = boxes(&a);
            let inside = |(x, y): (usize, usize)| {
                (end.bounds.0..end.bounds.2).contains(&x) && (end.bounds.1..end.bounds.3).contains(&y)
            };
            let near = (x0.saturating_sub(12)..x1 + 12).step_by(3);
            let mut places: Vec<_> =
                near.flat_map(|x| (y0.saturating_sub(12)..y1 + 12).step_by(3).map(move |y| (x, y))).collect();
            places.retain(|&(x, y)| inside((x, y)) && a.arena.fits(x as f32, y as f32));
            let far = |&(x, y): &(usize, usize)| match side {
                Side::Left => x as i64,
                Side::Right => -(x as i64),
                Side::Top => y as i64,
                Side::Bottom => -(y as i64),
            };
            let Some(&(x, y)) = places.iter().min_by_key(|p| far(p)) else { continue };
            a.arena.move_player_to((x as f32, y as f32));
            // The player waits there: it turns to their side within a few seconds, and leaves
            // them a way to the door.
            let front = |a: &Adventure| {
                let ((x0, y0, x1, y1), p) = (boxes(a), a.arena.player());
                match a.arena.boss().unwrap().facing() {
                    Side::Left => 2.0 * p.x < (x0 + x1) as f32,
                    Side::Right => 2.0 * p.x > (x0 + x1) as f32,
                    Side::Top => 2.0 * p.y < (y0 + y1) as f32,
                    Side::Bottom => 2.0 * p.y > (y0 + y1) as f32,
                }
            };
            let has_a_way = |a: &Adventure| {
                let p = (a.arena.player().x, a.arena.player().y);
                places_from_the_door(a).iter().any(|q| (q.0 - p.0).hypot(q.1 - p.1) < 3.0)
            };
            let faced = (0..180 * 8).find(|_| {
                a.step(Input::default());
                a.arena.add_hull(1);
                front(&a) && has_a_way(&a)
            });
            assert!(faced.is_some(), "level {level}, seed {seed}, from the {side:?} at ({x}, {y}): never faced");
        }
    }
}

#[test]
fn a_boss_goes_home_when_the_player_leaves() {
    for seed in 0..4 {
        let (mut a, _) = facing_carcinos(seed);
        let places = |a: &Adventure| {
            let claws = a.arena.boss().unwrap().parts(Role::Limb);
            claws.map(|i| a.arena.structures()[i].bounds()).collect::<Vec<_>>()
        };
        let home = (places(&a), a.arena.boss().unwrap().facing());
        // Struck out of the room, or out of it after a while.
        let moved = (0..180 * 6).filter(|_| {
            a.step(Input::default());
            places(&a) != home.0
        });
        assert!(moved.count() > 0, "seed {seed}: it never moved");
        a.arena.move_player_to(a.path.map.start);
        (0..180 * 12).for_each(|_| drop(a.step(Input::default())));
        assert_eq!((places(&a), a.arena.boss().unwrap().facing()), home, "seed {seed}");
    }
}

#[test]
fn no_place_in_front_of_a_boss_is_safe_for_ever() {
    // Along each side wall of its room, and in the middle, some way in
    // front of it: struck within half a minute.
    for seed in [1, 8] {
        for across in [0.03, 0.5, 0.97] {
            let (mut a, out) = facing_carcinos(seed);
            a.step(Input::default());
            let (left, top, right, bottom) = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
            let claw = a.arena.boss().unwrap().parts(Role::Limb).next().unwrap();
            let (cx, cy) = a.arena.structures()[claw].center();
            let far = 70.0;
            let along = |lo: usize, hi: usize| lo as f32 + (hi - lo) as f32 * across;
            let mut at = if out.0 == 0.0 {
                (along(left, right), cy + out.1 * far)
            } else {
                (cx + out.0 * far, along(top, bottom))
            };
            // Off the rock.
            let room = middle((left, top, right, bottom));
            while !a.arena.fits(at.0, at.1) {
                at = (at.0 + (room.0 - at.0) * 0.03, at.1 + (room.1 - at.1) * 0.03);
            }
            a.arena.move_player_to(at);
            let struck = (0..180 * 30).find(|_| {
                let hit = a.step(Input::default()).0.hit;
                a.arena.move_player_to(if hit { (a.arena.player().x, a.arena.player().y) } else { at });
                hit
            });
            assert!(struck.is_some(), "seed {seed}, {across} across at {at:?}");
        }
    }
}

/// Left alone at any moment of its fight, or once the player fell, it is where it was at first,
/// turned and drawn as it was: those that would meet what stands in their room.
#[test]
fn one_among_masts_or_on_a_net_goes_home_as_it_was() {
    for level in [28, 29] {
        for after in [300, 700, 1000, 1400, 2100] {
            for falls in [false, true] {
                let (mut a, _) = facing_boss(2, level);
                a.arena.still_the_waves();
                let place = |a: &Adventure| {
                    let all = a.arena.boss().unwrap().every_part().map(|i| a.arena.structures()[i].bounds());
                    all.collect::<Vec<_>>()
                };
                let home = place(&a);
                for t in 0..after {
                    a.arena.add_hull(1);
                    a.step(Input::default());
                    if t + 200 == after {
                        let at = a.arena.boss_body(0).unwrap().0;
                        let under: Vec<usize> = a.arena.knots_round(at).map(|k| k.body).take(2).collect();
                        under.into_iter().for_each(|i| a.arena.break_part(i));
                    }
                }
                let away = middle(a.path.rooms.iter().rev().find(|r| r.kind != RoomKind::End).unwrap().bounds);
                if falls {
                    a.arena.put_player(away);
                } else {
                    a.arena.move_player_to(away);
                }
                (0..400).for_each(|_| drop(a.step(Input::default())));
                assert_eq!(place(&a), home, "level {level}, after {after} ticks, falls {falls}");
                assert!(a.arena.net().0.iter().all(|k| !a.arena.structures()[k.body].is_broken()));
            }
        }
    }
}

/// What stands has all its cells, and no cell is a wall that nothing stands on: nothing that
/// moved, flew over or broke left a hole or a ghost.
#[test]
fn the_walls_are_those_of_what_stands() {
    for level in levels_with_a_boss() {
        let (mut a, _) = facing_boss(2, level);
        a.arena.still_the_waves();
        let room = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        for t in 0..180 * 60u64 {
            a.arena.add_hull(1);
            // One part breaks now and then, but for the last ones.
            if t % 1800 == 1700 {
                let standing = |a: &Adventure| {
                    let all = a.arena.boss().unwrap().to_break();
                    all.filter(|&i| !a.arena.structures()[i].is_broken()).collect::<Vec<_>>()
                };
                if let [i, _, ..] = standing(&a)[..] {
                    a.arena.break_part(i);
                }
            }
            // Or what one walks on.
            if t % 1800 == 900 {
                let at = a.arena.boss_body(0).unwrap().0;
                let under: Vec<usize> = a.arena.knots_round(at).map(|k| k.body).take(2).collect();
                under.into_iter().for_each(|i| a.arena.break_part(i));
            }
            a.step(Input::default());
            if t % 97 != 0 {
                continue;
            }
            let all = a.arena.structures().iter().filter(|s| !s.is_broken() && s.stops_waves());
            let mut stands = std::collections::HashSet::new();
            for s in all.filter(|s| crate::structure::rects_overlap(s.bounds(), room)) {
                stands.extend(s.cells().filter(|&(x, y)| x >= room.0 && x < room.2 && y >= room.1 && y < room.3));
            }
            let mut wrong = (room.0..room.2).flat_map(|x| (room.1..room.3).map(move |y| (x, y)));
            let wrong = wrong.find(|&(x, y)| a.arena.is_wall(x, y) != stands.contains(&(x, y)));
            assert!(
                wrong.is_none(),
                "level {level}, tick {t}: {wrong:?}, stands {}",
                wrong.is_some_and(|w| stands.contains(&w))
            );
        }
    }
}

#[test]
fn a_boss_does_not_let_the_player_lean_on_it() {
    // Kept against its flank: shoved off within a few seconds.
    // Not the Mirage, that is elsewhere a moment later, nor what the Simoom holds, that goes round;
    // nor the Spirit Photographer: between the legs that stick out of it one is not against it yet;
    // nor the Bat, that is overhead; nor the Chord, whose four frogs sit all round.
    for level in levels_with_a_boss().filter(|l| ![48, 49, 68, 74, 98].contains(l)) {
        let (mut a, _) = facing_boss(1, level);
        a.step(Input::default());
        let (x0, y0, x1, y1) = boss_box(&a);
        let sides = [(x0 as f32 - 4.0, (y0 + y1) as f32 / 2.0), ((x0 + x1) as f32 / 2.0, y0 as f32 - 4.0)];
        let facing = a.arena.boss().unwrap().facing();
        let at = if matches!(facing, Side::Top | Side::Bottom) { sides[0] } else { sides[1] };
        if !a.arena.fits(at.0, at.1) {
            continue;
        }
        a.arena.move_player_to(at);
        // The Eagle first ends its gust, then flies off.
        let seconds = if level == 10 { 8 } else { 4 };
        let shoved = (0..180 * seconds).any(|_| {
            a.step(Input::default());
            let v = a.arena.player().velocity();
            // Or it is gone, as the bell goes, or the cart of the Ankou, or carries them off.
            if a.arena.boss().unwrap().every_part().all(|i| a.arena.structures()[i].is_broken()) {
                return true;
            }
            let (b, p) = (boss_box(&a), a.arena.player());
            let aside = (b.0 as f32 - p.x).max(p.x - b.2 as f32);
            let far = aside.max(b.1 as f32 - p.y).max(p.y - b.3 as f32);
            v.0.hypot(v.1) > 1.5 || far > 25.0 || a.arena.is_held() || a.arena.boss().unwrap().facing() != facing
        });
        assert!(shoved, "level {level}");
    }
}

#[test]
fn one_can_fly_all_round_a_boss_that_never_moves() {
    for (level, seed) in [12, 14, 16].into_iter().flat_map(|l| (0..25).map(move |s| (l, s))) {
        let mut a = Adventure::new(seed, level);
        assert!(a.go_to_boss(), "level {level}, seed {seed}");
        let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
        let boxes = a.arena.boss().unwrap().every_part().map(|i| a.arena.structures()[i].bounds());
        let b = boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))).unwrap();
        // Everywhere they can fly to in the room, from where they are.
        let p = a.arena.player();
        let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
        let (mut left, mut right, mut above, mut below) = (false, false, false, false);
        while let Some((i, j)) = todo.pop() {
            let (x, y) = (p.x + 2.0 * i as f32, p.y + 2.0 * j as f32);
            let inside = (end.0 as f32..end.2 as f32).contains(&x) && (end.1 as f32..end.3 as f32).contains(&y);
            if inside && a.arena.fits(x, y) && seen.insert((i, j)) {
                left |= x < b.0 as f32;
                right |= x > b.2 as f32;
                above |= y < b.1 as f32;
                below |= y > b.3 as f32;
                todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
            }
        }
        assert!(left && right && above && below, "level {level}, seed {seed}: {left} {right} {above} {below}");
    }
}

#[test]
fn a_bomb_takes_a_good_part_of_a_boss_and_a_boss_gives_one() {
    for level in levels_with_a_boss() {
        let (mut a, _) = facing_boss(1, level);
        a.step(Input::default());
        // Beside it, where its electricity goes all round.
        let room = a.path.rooms.last().unwrap().bounds;
        let is_inside = |at: &(f32, f32)| {
            (room.0..room.2).contains(&(at.0 as usize)) && (room.1..room.3).contains(&(at.1 as usize))
        };
        let holds = |at: &(f32, f32)| is_inside(at) && a.arena.fits(at.0, at.1) && !a.arena.is_in_open_water(*at);
        // Aside, if there is water before it.
        let beside = [(75.0, 0.0), (45.0, 60.0), (45.0, -60.0), (0.0, 75.0), (0.0, -75.0)];
        if let Some(at) = beside.map(|(far, aside)| before_the_core(&a, far, aside)).into_iter().find(holds) {
            a.arena.move_player_to(at);
        }
        let before = a.arena.bombs();
        a.step(Input { bomb: true, ..Input::default() });
        for _ in 0..180 * 2 {
            a.step(Input::default());
            a.arena.add_hull(1);
        }
        let boss = a.arena.boss().unwrap();
        let hurt = |i: usize| a.arena.structures()[i].damage();
        let parts: Vec<f32> = boss.to_break().map(hurt).collect();
        let most = parts.iter().copied().fold(0.0, f32::max);
        // On her net nothing hurts Arachne: it is her knots that a bomb wears.
        let knots = a.arena.net().0.iter().map(|k| hurt(k.body)).fold(0.0, f32::max);
        // And the Ankou's cart is not there yet, nor the first tail of glass, nor the Mole, that
        // is under the ground, nor the Hunt. It calls the lightning too, that goes through an arm of the Kraken.
        assert!(
            (0.2..0.45).contains(&most) || knots > 0.25 || [30, 43, 55, 57, 77].contains(&level),
            "level {level}: {parts:?}, its knots {knots}"
        );
        // Gone off in the mist, there, or over the Mole, it is given back.
        let left = a.arena.bombs();
        assert_eq!(left, if [30, 57, 77].contains(&level) { before } else { before - 1 }, "level {level}");
        // Beaten: one more, unless the way there held one.
        let cores: Vec<usize> = a.arena.boss().unwrap().parts(Role::Core).collect();
        for i in cores {
            if !a.arena.structures()[i].is_broken() || a.arena.structures()[i].is_away() {
                a.arena.break_part(i);
            }
        }
        a.step(Input::default());
        assert!(a.arena.boss().unwrap().is_beaten());
        let on_the_way = a.gifts().any(|g| g.kind == GiftKind::Bomb);
        assert_eq!(a.arena.bombs(), left + 1 - on_the_way as u32, "level {level}");
    }
}

#[test]
fn nobody_is_left_in_peace_next_to_a_boss() {
    // Between its limbs, or 12 cells from its flank: within twelve seconds
    // (the Bell takes ten or so to come back to the end it left) it hits the player, shoves them off, or turns to them.
    for level in levels_with_a_boss() {
        for beside in [true, false] {
            let (mut a, _) = facing_boss(1, level);
            a.step(Input::default());
            let boss = a.arena.boss().unwrap();
            let ((x, y), (w, h), facing) = (boss.corner(), boss.kind().size(boss.facing()), boss.facing());
            let places: Vec<(f32, f32)> = (x.saturating_sub(13)..x + w + 13)
                .step_by(3)
                .flat_map(|px| (y.saturating_sub(13)..y + h + 13).step_by(3).map(move |py| (px as f32, py as f32)))
                .filter(|&(px, py)| {
                    let inside = |v: f32, from: usize, size: usize| v > from as f32 && v < (from + size) as f32;
                    let (in_x, in_y) = (inside(px, x, w), inside(py, y, h));
                    let along = if matches!(facing, Side::Top | Side::Bottom) { in_y && !in_x } else { in_x && !in_y };
                    (if beside { along } else { in_x && in_y }) && a.arena.fits(px, py)
                })
                .collect();
            let Some(&at) = places.get(places.len() / 2) else { continue };
            a.arena.move_player_to(at);
            let left_in_peace = (0..180 * 12).all(|_| {
                let hit = a.step(Input::default()).0.hit;
                let v = a.arena.player().velocity();
                !hit && v.0.hypot(v.1) < 1.5 && a.arena.boss().unwrap().facing() == facing
            });
            assert!(!left_in_peace, "level {level}, beside: {beside}, at {at:?}");
        }
    }
}

#[test]
fn ten_bombs_do_not_beat_a_boss() {
    // But for the Gates: in the time that takes, the lightning that falls by itself welds them. And one lights a
    // heart of the Silence, but its last note only hears both voices, held.
    for level in levels_with_a_boss().filter(|l| ![59, 100].contains(l)) {
        let (mut a, _) = facing_boss(1, level);
        a.step(Input::default());
        let mut taken = 0;
        // Ten that it felt: only one that gallops, crosses its room, has necks in the way or is
        // gone in the mist is missed by some; and those of the North run, sink and swim.
        let boss = a.arena.boss().unwrap();
        let many = boss.bursts() || boss.has_necks() || [22, 30].contains(&level) || level > 30;
        // Up in its tree the Chameleon feels none.
        let most = if level == 81 { 40 } else { 10 + 10 * u32::from(many) };
        while a.arena.boss().unwrap().bombed < 10 || a.arena.bomb().is_some() {
            // The last one may still be striking.
            assert!(
                taken < most || a.arena.bomb().is_some(),
                "level {level}: {taken}, felt {}",
                a.arena.boss().unwrap().bombed
            );
            a.arena.set_bombs(10);
            // Beside it, where a pool is before it.
            let round = [(75.0, 0.0), (0.0, 75.0), (0.0, -75.0)].map(|(far, aside)| before_the_core(&a, far, aside));
            let was = (a.arena.player().x, a.arena.player().y);
            if let Some(at) = round.into_iter().find(|at| a.arena.fits(at.0, at.1)) {
                a.arena.move_player_to(at);
                // Some fly near the walls: not out of the room.
                if !a.arena.in_the_lair() {
                    a.arena.move_player_to(was);
                }
            }
            taken += a.step(Input { bomb: true, ..Input::default() }).0.bomb_burst as u32;
            a.arena.add_hull(1);
        }
        assert!(!a.arena.boss().unwrap().is_beaten(), "level {level}");
        // Dead, it all starts again.
        a.come_back();
        assert_eq!(a.arena.boss().unwrap().bombed, 0);
    }
}

#[test]
fn a_boss_met_for_the_first_time_wakes_up_before_it_fights() {
    for level in levels_with_a_boss() {
        let mut a = Adventure::new(1, level);
        assert!(a.go_to_boss());
        let parts: Vec<usize> = a.arena.boss().unwrap().every_part().collect();
        let corner = a.arena.boss().unwrap().corner();
        let first = a.step(Input::default()).0;
        assert!(first.boss_met && !first.boss_woke, "level {level}");
        let mut waking = 1;
        loop {
            let core = a.arena.structures()[a.arena.boss().unwrap().parts(Role::Core).next().unwrap()].center();
            let p = *a.arena.player();
            let events = a.step(Input { fire: [true, true], aim: (core.0 - p.x, core.1 - p.y), ..Input::default() }).0;
            assert!(!events.hit, "level {level}: hit while it wakes");
            if events.boss_woke {
                break;
            }
            waking += 1;
            assert!(parts.iter().all(|&i| a.arena.structures()[i].damage() == 0.0), "level {level}: hurt as it wakes");
            assert_eq!(a.arena.boss().unwrap().corner(), corner);
        }
        assert_eq!(waking, crate::tuning::BOSS_WAKES, "level {level}");
        // Known: the next time, it fights at once.
        a.come_back();
        a.go_to_boss();
        let again = a.step(Input::default()).0;
        assert!(again.boss_woke && !again.boss_met, "level {level}");
    }
}

#[test]
fn a_bomb_is_counted_even_if_the_player_steps_out_as_it_goes_off() {
    let (mut a, _) = facing_boss(1, 18);
    a.step(Input::default());
    let inside = before_the_core(&a, 75.0, 0.0);
    let outside = a.path.rooms[0].center;
    a.arena.move_player_to(inside);
    a.step(Input { bomb: true, ..Input::default() });
    for _ in 0..180 * 3 {
        let there =
            if a.arena.bomb().is_some_and(|b| b.discharge(a.arena.tick() + 1) == Some(0.0)) { outside } else { inside };
        a.arena.move_player_to(there);
        a.step(Input::default());
        a.arena.add_hull(1);
    }
    let boss = a.arena.boss().unwrap();
    let hurt = boss.parts(Role::Limb).any(|i| a.arena.structures()[i].damage() > 0.01);
    assert_eq!(boss.bombed, hurt as usize);
    assert!(hurt);
}

#[test]
fn no_bomb_is_lost_on_a_boss_that_wakes_up() {
    let mut a = Adventure::new(1, 18);
    assert!(a.go_to_boss());
    a.step(Input::default());
    let had = a.arena.bombs();
    for _ in 0..180 {
        a.step(Input { bomb: true, ..Input::default() });
    }
    assert!(a.arena.boss().unwrap().waking(a.arena.tick()).is_some());
    assert_eq!((a.arena.bombs(), a.arena.bomb().is_some()), (had, false));
}

#[test]
fn no_wave_grows_by_itself_round_a_boss() {
    for level in levels_with_a_boss() {
        let (mut a, _) = facing_boss(1, level);
        // Some shots, then none: the water calms down whatever the boss does.
        for t in 0..180 * 3 {
            a.step(Input { fire: [t % 90 < 45, true], aim: (0.3, -1.0), ..Input::default() });
            a.arena.add_hull(1);
        }
        let highest = |a: &Adventure| {
            let (p, w, h) = (a.arena.player(), a.arena.width(), a.arena.height());
            let (x, y) = (p.x as usize, p.y as usize);
            let rows = y.saturating_sub(150)..(y + 150).min(h);
            let cells = rows.flat_map(|y| (x.saturating_sub(240)..(x + 240).min(w)).map(move |x| (x, y)));
            cells.map(|(x, y)| a.arena.value(x, y).abs()).fold(0.0, f32::max)
        };
        for _ in 0..180 * 27 {
            a.step(Input::default());
            a.arena.add_hull(1);
        }
        let left = highest(&a);
        // The rings of the Serpent close in on what is left of a wave, and keep it up a while: no
        // higher, half a minute later.
        // And the Colossi sing.
        let most = match level {
            35 => 0.025,
            45 => 0.6,
            _ => 0.01,
        };
        assert!(left < most, "level {level}: {left} after 27 s without a shot");
        if level == 35 {
            for _ in 0..180 * 30 {
                a.step(Input::default());
                a.arena.add_hull(1);
            }
            let later = highest(&a);
            assert!(later <= left, "level {level}: {left}, then {later} half a minute later");
        }
    }
}
