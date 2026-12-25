// SPDX-License-Identifier: GPL-3.0-or-later
//! The levels whose rooms are drawn by hand, played from the start to the boss's door.

use super::*;
use crate::arena::{Gusts, Load};
use crate::path_gen::GiftKind;

/// Fires at what is there from here, with the cannon of this color, until `done`.
fn fire_at(a: &mut Adventure, at: (f32, f32), color: f32, mut done: impl FnMut(&Adventure, &Events) -> bool) -> bool {
    let p = a.arena.player();
    let input = Input {
        fire: [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]],
        aim: (at.0 - p.x, at.1 - p.y),
        ..Input::default()
    };
    (0..2400).any(|_| {
        let events = a.step(input).0;
        done(a, &events)
    })
}

/// Fights those who live here until they are all dead, from where it stands: back there if
/// it was blown away, they wait for whoever is out of the room.
fn fight(a: &mut Adventure, door: usize) {
    let from = (a.arena.player().x, a.arena.player().y);
    for _ in 0..180 * 60 {
        let p = a.arena.player();
        let near = |s: &&Structure| (s.center().0 - p.x).hypot(s.center().1 - p.y);
        let alive = a.arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken());
        let nearest = alive.min_by(|s, o| near(s).total_cmp(&near(o))).map(|s| (s.center(), s.color().unwrap()));
        let away = (from.0 - p.x, from.1 - p.y);
        let move_dir = if away.0.hypot(away.1) > 12.0 { away } else { (0.0, 0.0) };
        let input = nearest.map_or(Input { move_dir, ..Input::default() }, |((x, y), color)| Input {
            move_dir,
            fire: [color != SHOT_LEVELS[2], color != SHOT_LEVELS[0]],
            aim: (x - p.x, y - p.y),
            ..Input::default()
        });
        if a.step(input).0.opened.contains(&door) {
            return;
        }
    }
    let alive: Vec<_> =
        a.arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken()).map(|s| s.bounds()).collect();
    let p = a.arena.player();
    let lock = a.arena.structures()[door].door_lock().map(|l| a.arena.lock(l).collect::<Vec<_>>());
    panic!(
        "seed {}, level {}: door {door} never opened: {lock:?}, player {:?}, alive {alive:?}",
        a.seed,
        a.level,
        (p.x, p.y)
    );
}

/// Chokes the furnaces of a room, stops its train, mixes what its vat waits for: as one
/// who knows how, put at the right place at once.
fn work_the_machines(a: &mut Adventure, room: usize) {
    let bounds = a.path.rooms[room].bounds;
    let here = |b: Rect| b.0 >= bounds.0 && b.0 < bounds.2 && b.1 >= bounds.1 && b.1 < bounds.3;
    let toward = |a: &Adventure, at: (f32, f32)| (at.0 - a.arena.player().x, at.1 - a.arena.player().y);
    let fires = |color: Option<f32>| [color == Some(SHOT_LEVELS[0]), color == Some(SHOT_LEVELS[2])];
    a.add_hull(30);
    let furnaces: Vec<_> = a.path.map.furnaces.iter().enumerate().filter(|(_, f)| f.room == bounds).collect();
    for (k, furnace) in furnaces.into_iter().map(|(k, f)| (k, f.clone())).collect::<Vec<_>>() {
        let (mouth, (ux, uy)) = (a.arena.structures()[furnace.body].center(), outward(furnace.spits));
        let stand = (mouth.0 + 125.0 * ux, mouth.1 + 125.0 * uy);
        let mut left = 180 * 60;
        while a.arena.furnaces().nth(k).unwrap().lit < furnace.colors.len() {
            a.arena.move_player_to(stand);
            let ball = a.arena.projectiles().iter().find(|p| p.of_a_furnace() == Some(k)).map(|p| p.color);
            // Who comes near first: they would be in the way of the waves.
            let far = |s: &Structure| (s.center().0 - stand.0).hypot(s.center().1 - stand.1);
            let alive = a.arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken() && far(s) < 100.0);
            let near = alive.min_by(|s, o| far(s).total_cmp(&far(o))).map(|s| (s.center(), s.color()));
            let input = match near {
                Some((at, color)) if color == Some(SHOT_LEVELS[1]) => {
                    Input { fire: [true; 2], aim: toward(a, at), ..Input::default() }
                }
                Some((at, color)) => Input { fire: fires(color), aim: toward(a, at), ..Input::default() },
                None => Input { fire: fires(ball), aim: (-ux, -uy), ..Input::default() },
            };
            a.step(input);
            left -= 1;
            assert!(left > 0, "seed {}, level {}: a furnace never chokes", a.seed, a.level);
        }
    }
    for k in (0..a.path.map.trains.len()).filter(|&k| a.path.map.trains[k].room == bounds).collect::<Vec<_>>() {
        for _ in 0..180 * 60 {
            let look = a.arena.trains().nth(k).unwrap();
            let Some(&((x, y), way)) = look.wagons.first() else { break };
            let gone = a.path.map.trains[k].wagons.len() - look.wagons.len();
            let color = a.arena.structures()[a.path.map.trains[k].wagons[gone].trigger].as_trigger().map(|t| t.color);
            let behind = (x - 46.0 * way.cos(), y - 46.0 * way.sin());
            if a.arena.fits(behind.0, behind.1) {
                a.arena.move_player_to(behind);
            }
            a.step(Input { fire: fires(color), aim: toward(a, (x, y)), ..Input::default() });
        }
        assert!(!a.arena.trains().nth(k).unwrap().runs, "seed {}, level {}: a train never stops", a.seed, a.level);
    }
    for k in (0..a.path.map.cranes.len()).filter(|&k| a.path.map.cranes[k].room == bounds).collect::<Vec<_>>() {
        let pads = a.path.map.cranes[k].pads.clone();
        for (p, (pad, _)) in pads.into_iter().enumerate() {
            let at = middle(pad);
            let mut left = 180 * 60;
            while !a.arena.cranes().nth(k).unwrap().2[p] {
                // On the pad until the shadow stops, then a little away.
                let leaves = matches!(a.arena.cranes().nth(k).unwrap().1, Load::Falls { .. } | Load::Stands { .. });
                let aside = [(40.0, 0.0), (-40.0, 0.0), (0.0, 40.0), (0.0, -40.0)].map(|d| (at.0 + d.0, at.1 + d.1));
                let aside = aside.into_iter().find(|p| a.arena.fits(p.0, p.1));
                a.arena.move_player_to(aside.filter(|_| leaves).unwrap_or(at));
                a.step(Input::default());
                left -= 1;
                assert!(left > 0, "seed {}, level {}: no stone on pad {p}", a.seed, a.level);
            }
        }
        println!("level {}: the pads, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
    for vat in a.path.map.vats.clone() {
        let at = a.arena.structures()[vat.body].center();
        if !here(a.arena.structures()[vat.body].bounds()) {
            continue;
        }
        // From where one comes in, by short presses.
        a.arena.move_player_to(a.path.rooms[room].center);
        let Some(marks) = vat.marks else {
            // One that only spills: blue, red, then both, until it does.
            for fire in [[true, false], [false, true], [true, true]] {
                let mut left = 180 * 60;
                while a.step(Input { fire, aim: toward(a, at), ..Input::default() }).0.spilled.is_empty() {
                    left -= 1;
                    assert!(left > 0, "seed {}, level {}: it never spills {fire:?}", a.seed, a.level);
                }
                (0..500).for_each(|_| drop(a.step(Input::default())));
            }
            continue;
        };
        let mut presses = 0;
        while !a.arena.structures()[vat.body].is_on() {
            let held = a.arena.structures()[vat.body].columns().unwrap();
            let lacks = [0, 1].map(|k| held[k] < marks[k] - 0.05);
            let fire = [lacks[0], lacks[1] && !lacks[0]];
            a.step(Input { fire, aim: toward(a, at), ..Input::default() });
            (0..300).for_each(|_| drop(a.step(Input::default())));
            presses += 1;
            assert!(presses < 30, "seed {}, level {}: a vat never right, {held:?}", a.seed, a.level);
        }
        println!("level {}: the vat, in {presses} presses", a.level);
    }
    for vine in a.path.map.vines.clone().into_iter().filter(|v| v.room == bounds) {
        // From before it, or from before its root: whichever sees it.
        let (body, root) = (a.arena.structures()[vine.body].bounds(), a.arena.structures()[vine.root].center());
        let middle = ((body.0 + body.2) as f32 / 2.0, (body.1 + body.3) as f32 / 2.0);
        let far = (root.0 - middle.0).hypot(root.1 - middle.1);
        let before = |by: f32| (middle.0 - by * (root.0 - middle.0) / far, middle.1 - by * (root.1 - middle.1) / far);
        a.arena.move_player_to(before(46.0));
        let mut left = 180 * 60;
        while !a.arena.structures()[vine.root].is_on() {
            let cut = a.arena.structures()[vine.body].is_broken();
            a.step(Input { fire: [!cut, cut], aim: toward(a, root), ..Input::default() });
            left -= 1;
            assert!(left > 0, "seed {}, level {}: a vine never burnt", a.seed, a.level);
        }
    }
    for bird in a.path.map.vanes.clone().into_iter().filter(|v| v.is_a_bird && v.room == bounds) {
        // From a place or another round it, one aim after the other: a mirror sees its back.
        let aims = (0..32).cycle().take(96).map(|k| (k * 13 % 32) as f32 * std::f32::consts::TAU / 32.0);
        let round = |k: i32| {
            let (sin, cos) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            (bird.at.0 + 62.0 * cos, bird.at.1 + 62.0 * sin)
        };
        let found = aims.into_iter().enumerate().any(|(n, angle)| {
            if n % 16 == 0 {
                let mut places = (n as i32 / 16..).map(round);
                let there = places.find(|&(x, y)| a.arena.fits(x, y)).expect("a place");
                a.arena.move_player_to(there);
            }
            let input = Input { fire: [true, false], aim: (angle.cos(), angle.sin()), ..Input::default() };
            (0..270).any(|_| {
                a.step(input);
                a.arena.structures()[bird.tail].is_on()
            })
        });
        assert!(found, "seed {}, level {}: no mirror sees the back of the bird", a.seed, a.level);
        println!("level {}: the bird, after {:.0} s", a.level, a.arena.tick() as f32 / 180.0);
    }
}

#[test]
fn a_level_drawn_by_hand_can_be_played_to_its_boss() {
    (1..=LEVELS).step_by(2).for_each(|level| play_to_the_boss(level as u64, level));
}

/// Apart from the others, for the time it takes.
#[test]
fn every_second_level_drawn_by_hand_can_be_played_too() {
    (2..=LEVELS).step_by(2).for_each(|level| play_to_the_boss(level as u64, level));
}

#[test]
#[ignore = "long: to run after a room changed"]
fn a_level_drawn_by_hand_can_be_played_from_other_seeds() {
    (1..=LEVELS).for_each(|level| (100..103).for_each(|seed| play_to_the_boss(seed, level)));
}

/// Nothing for a level that is not drawn by hand.
fn play_to_the_boss(seed: u64, level: u32) {
    if path_gen::generate_drawn(seed, level, false).is_some() {
        let mut a = Adventure::new(seed, level);
        a.set_bombs(3);
        let locks = a.path.locks.clone();
        for lock in &locks {
            let here = a.path.passages[lock.passage].from;
            let center = a.path.rooms[here].center;
            go(&mut a, center);
            if a.path.buffer.is_some_and(|b| b.room == here) {
                break;
            }
            for t in &lock.triggers {
                if t.color == VIOLET {
                    let bounds = a.path.rooms[here].bounds;
                    let holds = |(x, y): (f32, f32)| {
                        (bounds.0 as f32..bounds.2 as f32).contains(&x)
                            && (bounds.1 as f32..bounds.3 as f32).contains(&y)
                    };
                    let well = a.path.map.wells.iter().find(|w| holds(w.at)).expect("a well in the room").at;
                    a.arena.put_player(well);
                    // Once it is full again, if the last charge came from it.
                    let taken = (0..600).any(|_| a.step(Input { action: true, ..Input::default() }).0.taken);
                    assert!(taken, "seed {seed}, level {level}: an empty well");
                    a.arena.move_player_to(t.from);
                    let aim = (t.at.0 - t.from.0, t.at.1 - t.from.1);
                    assert!(a.step(Input { action: true, aim, ..Input::default() }).0.let_go);
                    let on = (0..720).any(|_| a.step(Input::default()).0.triggered.contains(&t.trigger));
                    assert!(on, "{t:?}");
                    continue;
                }
                go(&mut a, t.from);
                if let Some(vane) = a.path.map.vanes.iter().position(|v| v.tail == t.trigger) {
                    // It turns to who stands at the way in, and creaks: the time to go round.
                    a.arena.move_player_to(center);
                    a.add_hull(5);
                    let creaks = |a: &Adventure| a.arena.vanes().nth(vane).unwrap().1 == Gusts::Creaks;
                    assert!((0..900).any(|_| (a.step(Input::default()), creaks(&a)).1), "seed {seed}: it never creaks");
                    a.arena.move_player_to(t.from);
                }
                // A gauge, full: the next one takes a while.
                let done = |a: &Adventure, e: &Events| match &a.arena.structures()[t.trigger] {
                    s if s.is_gauge() => s.charge() > 0.95,
                    _ => e.triggered.contains(&t.trigger),
                };
                assert!(fire_at(&mut a, t.at, t.color, done), "{t:?}");
            }
            work_the_machines(&mut a, here);
            if !a.arena.structures()[lock.door].is_broken() {
                fight(&mut a, lock.door);
            }
        }
        // The room before the boss: whole again, one bomb, once.
        let bomb = a.gifts().find(|g| g.kind == GiftKind::Bomb).expect("a bomb waits").at;
        assert_eq!(go(&mut a, bomb).gift, Some(GiftKind::Bomb));
        let buffer = a.path.rooms[a.path.buffer.unwrap().room].center;
        a.extra_hull = 0;
        a.arena.put_player(buffer);
        a.arena.wound_player(3);
        let bombs = a.arena.bombs();
        (0..600).for_each(|_| drop(a.step(Input::default())));
        assert_eq!((a.arena.player().hull(), a.arena.bombs()), (PLAYER_HULL + a.extra_hull, bombs));
        assert_eq!(bombs, 4, "seed {seed}: one bomb");
        a.come_back();
        go(&mut a, bomb);
        assert_eq!(a.arena.bombs(), 4, "not at each return");
        // Its door, by any cannon.
        let gong = locks.last().unwrap().door;
        let at = a.arena.structures()[gong].center();
        for color in SHOT_LEVELS {
            let mut a = Adventure::new(seed, level);
            a.arena.put_player(buffer);
            assert!(fire_at(&mut a, at, color, |_, e| e.opened.contains(&gong)), "seed {seed}: not by {color}");
            println!("by {color}: {:.1} s", a.arena.tick() as f32 / 180.0);
            assert!(a.arena.tick() < 360, "{color}: after {} ticks", a.arena.tick());
        }
    }
}

#[test]
fn a_hull_point_found_on_the_way_stays_for_the_level() {
    let mut a = Adventure::new(1, 1);
    let gift = a.gifts().find(|g| g.kind == GiftKind::Hull).expect("one in the nook");
    assert_eq!(go(&mut a, gift.at).gift, Some(GiftKind::Hull));
    assert_eq!(a.arena.player().hull(), PLAYER_HULL + 1);
    assert!(a.gifts().all(|g| g.kind != GiftKind::Hull), "taken");
    a.come_back();
    assert_eq!(a.arena.player().hull(), PLAYER_HULL + 1);
}

#[test]
fn those_who_live_in_a_room_wait_there_and_the_dead_stay_dead() {
    let mut a = Adventure::new(1, 1);
    let den = a.path.map.dens[0].clone();
    let room = a.path.rooms.iter().position(|r| r.bounds == den.room).unwrap();
    let alive = |a: &Adventure| -> Vec<Rect> {
        a.arena.structures().iter().filter(|s| s.is_enemy() && !s.is_broken()).map(|s| s.bounds()).collect()
    };
    (0..600).for_each(|_| drop(a.step(Input::default())));
    assert!(alive(&a).is_empty(), "asleep while nobody is there");
    a.arena.put_player(a.path.rooms[room].center);
    a.add_hull(20);
    (0..400).for_each(|_| drop(a.step(Input::default())));
    assert_eq!(alive(&a).len(), 3, "the first pack");
    // Out of the room, they stop; they never leave it.
    a.arena.move_player_to(a.path.rooms[room - 1].center);
    a.step(Input::default());
    let before = alive(&a);
    (0..600).for_each(|_| drop(a.step(Input::default())));
    assert_eq!(alive(&a), before);
    let inside = |r: &Rect| r.0 >= den.room.0 && r.1 >= den.room.1 && r.2 <= den.room.2 && r.3 <= den.room.3;
    assert!(before.iter().all(inside), "{before:?} in {:?}", den.room);
    // One is killed; the player falls: the two others come out again, no more.
    let first = a.arena.structures().iter().position(|s| s.is_enemy() && !s.is_broken()).unwrap();
    a.arena.break_part(first);
    // Those that rammed the ship were not killed: they come again as well.
    a.arena.move_player_to(a.path.rooms[room].center);
    let hull = a.arena.player().hull();
    assert!((0..1200).any(|_| a.step(Input::default()).0.hit), "they come to the ship");
    assert!((0..100).all(|_| !a.step(Input::default()).0.hit), "a moment to breathe");
    assert_eq!(a.arena.player().hull(), hull - 1);
    a.come_back();
    assert!(alive(&a).is_empty(), "back in their burrows");
    a.arena.put_player(a.path.rooms[room].center);
    a.add_hull(20);
    (0..400).for_each(|_| drop(a.step(Input::default())));
    assert_eq!(alive(&a).len(), 2, "the dead stay dead");
}

#[test]
fn a_ditch_stops_the_ship_and_not_the_waves() {
    let a = Adventure::new(1, 1);
    let ditch = a.arena.structures().iter().find(|s| s.is_ditch()).expect("before the mirror");
    let (x, y) = ditch.cells().nth(ditch.shape().area() / 2).unwrap();
    assert!(!a.arena.is_wall(x, y) && !a.arena.fits(x as f32, y as f32));
}

#[test]
fn no_charge_goes_to_the_boss() {
    let mut a = Adventure::new(1, 2);
    let well = a.path.map.wells[0].at;
    a.arena.put_player(well);
    a.step(Input { action: true, ..Input::default() });
    assert!(a.arena.charge().is_some());
    a.arena.move_player_to(a.path.rooms[a.path.buffer.unwrap().room].center);
    a.step(Input::default());
    a.step(Input::default());
    assert!(a.arena.charge().is_none());
}

#[test]
fn every_second_pack_comes_from_behind() {
    let mut a = Adventure::new(1, 1);
    let den = a.path.map.dens[0].clone();
    let room = a.path.rooms.iter().position(|r| r.bounds == den.room).unwrap();
    a.arena.put_player(a.path.rooms[room].center);
    a.add_hull(20);
    // Where each one of the first two packs is first seen.
    let mut seen: Vec<bool> = Vec::new();
    for _ in 0..1200 {
        let before = a.arena.structures().len();
        a.step(Input::default());
        for s in &a.arena.structures()[before..] {
            let far = |at: (f32, f32)| (at.0 - s.center().0).hypot(at.1 - s.center().1);
            let nearest = den.burrows.iter().min_by(|b, c| far(b.at).total_cmp(&far(c.at))).unwrap();
            seen.push(nearest.behind);
        }
    }
    assert_eq!(seen[..6], [false, false, false, true, true, true]);
}

/// Whoever keeps firing red at the gauge, weasels or not, gets through its door in time.
#[test]
fn the_gauge_is_filled_and_its_door_crossed_among_the_weasels() {
    for seed in 1..=3 {
        let mut a = Adventure::new(seed, 3);
        let map = &a.path.map;
        let gauge = map.structures.iter().position(|s| s.is_gauge()).expect("level 3 has one");
        let lock = a.path.locks.iter().find(|l| l.triggers.iter().any(|t| t.trigger == gauge)).unwrap().clone();
        let (from, beyond) =
            (a.path.passages[lock.passage].from, a.path.rooms[a.path.passages[lock.passage].to].center);
        let gate = a.path.passages[lock.passage].gate;
        let gate = ((gate.0 + gate.2) as f32 / 2.0, (gate.1 + gate.3) as f32 / 2.0);
        a.arena.put_player(a.path.rooms[from].center);
        let stand = lock.triggers[0].from;
        let (mut through, mut filled) = (None, None);
        for t in 0..180 * 40 {
            let p = a.arena.player();
            let at = (p.x, p.y);
            let level = a.arena.structures()[gauge].charge();
            if a.arena.structures()[lock.door].is_open() && level > 0.9 {
                filled.get_or_insert(t);
            }
            let to = if filled.is_some() { gate } else { stand };
            let (gx, gy) = lock.triggers[0].at;
            let input = Input {
                move_dir: if (to.0 - at.0).hypot(to.1 - at.1) < 2.0 { (0.0, 0.0) } else { (to.0 - at.0, to.1 - at.1) },
                fire: [false, true],
                aim: (gx - at.0, gy - at.1),
                ..Input::default()
            };
            a.step(input);
            if a.arena.held_open(lock.door).is_none() && a.arena.structures()[lock.door].is_open() {
                through = Some(t);
                break;
            }
        }
        let s = |t: Option<u64>| t.map(|t| t as f32 / 180.0);
        println!(
            "seed {seed}: full after {:?} s, through after {:?} s, hull {}",
            s(filled),
            s(through),
            a.arena.player().hull()
        );
        assert!(through.is_some_and(|t| t > 180 * 4), "seed {seed}");
        // Dead or not, the way stays open.
        a.come_back();
        (0..180 * 8).for_each(|_| drop(a.step(Input::default())));
        assert!(a.arena.structures()[lock.door].is_open() && a.arena.fits(beyond.0, beyond.1));
    }
}

/// Wherever one comes back, there is room, whatever happened there.
#[test]
fn nothing_stands_where_one_comes_back() {
    for level in (1..=LEVELS).filter(|&l| path_gen::generate_drawn(1, l, false).is_some()) {
        let mut a = Adventure::new(6, level);
        for room in a.path.rooms.iter().filter(|r| r.kind != RoomKind::End).map(|r| r.center).collect::<Vec<_>>() {
            a.arena.put_player(room);
            a.add_hull(20);
            for t in 0..900 {
                a.step(Input::default());
                if t % 300 == 299 {
                    a.arena.put_player(room);
                    a.add_hull(20);
                    assert!(a.arena.fits(room.0, room.1), "level {level}, {room:?}");
                }
            }
        }
    }
}

#[test]
fn an_eye_looks_even_once_the_boss_was_woken() {
    let mut a = Adventure::new(1, 7);
    let eye = a.path.map.eyes[0];
    assert!(a.go_to_boss());
    a.skip_introduction();
    (0..60).for_each(|_| drop(a.step(Input::default())));
    let room = a.path.rooms.iter().find(|r| r.bounds == eye.room).unwrap().center;
    a.arena.move_player_to(room);
    assert!((0..1500).any(|_| (a.step(Input::default()), !a.arena.strikes().is_empty()).1));
}
