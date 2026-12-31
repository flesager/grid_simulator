// SPDX-License-Identifier: GPL-3.0-or-later
//! Tests of the adventure: its levels here, then each boss in a file of its own.

use super::*;
use crate::boss::kit::Play;
use crate::boss::{Act, Mood};
use crate::structure::middle;
use crate::tuning::PLAYER_HULL;

mod ammout;
mod ankou;
mod arachne;
mod bakunawa;
mod birdcage;
mod bonnacon;
mod carcinos;
mod charybdis;
mod city;
mod claw_machine;
mod cracked_bell;
mod eagle;
mod every_boss;
mod fair;
mod fair_bots;
mod garden;
mod garden_bots;
mod geyser;
mod ghost_net;
mod great_ear;
mod hands;
mod hermit_crab;
mod hidebehind;
mod humbaba;
mod hut;
mod hydra;
mod kelpie;
mod kit;
mod kite;
mod moth;
mod murmuration;
mod nian;
mod night_train;
mod north;
mod on_the_way;
mod organ;
mod sampo;
mod sea_urchin;
mod silence;
mod silence_bots;
mod snow_queen;
mod storm;
mod storm_bots;
mod talos;
mod trial;
mod ullikummi;
mod weathercock;
mod wolves;
mod wood;
mod wood_bots;

/// Puts the player there, as if it had flown.
fn go(a: &mut Adventure, at: (f32, f32)) -> Progress {
    a.arena.put_player(at);
    a.step(Input::default()).1
}

/// The level with Carcinos, the player in front of it.
fn facing_carcinos(seed: u64) -> (Adventure, (f32, f32)) {
    facing_boss(seed, 2)
}

/// Puts the player where the part of Ammout of this color shows: her jaws
/// from the front, her mane from a side, her belly from behind.
fn go_round(a: &mut Adventure, color: f32) {
    let boss = a.arena.boss().unwrap();
    let ((x, y), (w, h)) = (boss.corner(), boss.kind().size(boss.facing()));
    let (cx, cy) = (x as f32 + w as f32 / 2.0, y as f32 + h as f32 / 2.0);
    let (ox, oy) = outward(boss.facing());
    let ways = match SHOT_LEVELS.iter().position(|&l| l == color) {
        Some(1) => [(ox, oy); 2],
        Some(2) => [(oy, ox), (-oy, -ox)],
        _ => [(-ox, -oy); 2],
    };
    let places = (62..100).flat_map(|far| ways.map(|(dx, dy)| (cx + dx * far as f32, cy + dy * far as f32)));
    if let Some(at) = places.into_iter().find(|&(x, y)| a.arena.fits(x, y)) {
        a.arena.move_player_to(at);
    }
}

/// The levels that have a boss; only `BOSS_LEVEL` if it is set, to try one alone.
fn levels_with_a_boss() -> impl Iterator<Item = u32> {
    let only = std::env::var("BOSS_LEVEL").ok().map(|l| l.parse::<u32>().expect("BOSS_LEVEL is a level"));
    (1..=LEVELS).filter(move |&l| boss_of(l).is_some() && only.is_none_or(|o| o == l))
}

/// Those whose boss is told as data.
fn levels_of_the_kit() -> impl Iterator<Item = u32> {
    levels_with_a_boss().filter(|l| crate::boss::kit::KIT.iter().any(|(k, _)| k == l))
}

/// This level, the player in front of its boss.
fn facing_boss(seed: u64, level: u32) -> (Adventure, (f32, f32)) {
    let mut a = Adventure::new(seed, level);
    a.skip_introduction();
    assert!(a.go_to_boss());
    let out = outward(a.arena.boss().unwrap().facing());
    (a, out)
}

/// The room of the boss.
fn lair(a: &Adventure) -> Rect {
    a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds
}

/// Where its fight is, once it began.
fn play_of(a: &Adventure) -> Option<Play> {
    match a.arena.boss().unwrap().mood {
        Mood::Fighting(Act::Kit(play)) => Some(play),
        _ => None,
    }
}

/// Stays there, alive, until this is so or so many seconds: when it was.
fn until(a: &mut Adventure, at: (f32, f32), seconds: u64, so: impl Fn(&Adventure) -> bool) -> Option<f32> {
    (0..180 * seconds).find_map(|t| {
        a.arena.move_player_to(at);
        a.step(Input::default());
        a.arena.add_hull(1);
        so(a).then_some(t as f32 / 180.0)
    })
}

/// A tick with the player held there, alive, whatever hits them.
fn stay(a: &mut Adventure, at: (f32, f32)) {
    a.step(Input::default());
    a.arena.add_hull(1);
    if !a.arena.in_the_lair() {
        a.arena.move_player_to(at);
    }
}

/// The point so far before the core of the boss, and so far aside.
fn before_the_core(a: &Adventure, far: f32, aside: f32) -> (f32, f32) {
    let boss = a.arena.boss().unwrap();
    let core = &a.arena.structures()[boss.parts(Role::Core).next().unwrap()];
    // Of a body that is not there yet: before the first one.
    let (x, y) = if core.is_away() { a.arena.boss_body(0).unwrap().0 } else { core.center() };
    let (ox, oy) = outward(boss.facing());
    (x + ox * far + oy * aside, y + oy * far + ox * aside)
}

/// The parts of the boss of this name, by number.
fn named(a: &Adventure, name: &'static str) -> Vec<usize> {
    a.arena.boss().unwrap().named(name).collect()
}

fn break_named(a: &mut Adventure, names: &[&'static str]) {
    for name in names {
        let i = named(a, name)[0];
        a.arena.break_part(i);
    }
}

/// Every place the player can fly to in the boss's room from its door, 2 cells
/// apart: who left and comes back.
fn places_from_the_door(a: &Adventure) -> Vec<(f32, f32)> {
    let (number, end) = a.path.rooms.iter().enumerate().find(|(_, r)| r.kind == RoomKind::End).unwrap();
    let (gate, end) = (a.path.passages.iter().find(|p| p.to == number).unwrap().gate, end.bounds);
    let at = middle(gate);
    assert!(a.arena.fits(at.0, at.1), "seed {}: the door is shut", a.seed);
    // In the room, or on the way from its door.
    let within = |v: f32, low: usize, high: usize| v > low as f32 - 40.0 && v < high as f32 + 40.0;
    let inside = |(x, y): (f32, f32)| {
        within(x, end.0.min(gate.0), end.2.max(gate.2)) && within(y, end.1.min(gate.1), end.3.max(gate.3))
    };
    let (mut todo, mut seen) = (vec![(0i64, 0i64)], std::collections::BTreeSet::new());
    let mut places = Vec::new();
    while let Some((i, j)) = todo.pop() {
        let place = (at.0 + 2.0 * i as f32, at.1 + 2.0 * j as f32);
        if inside(place) && a.arena.fits(place.0, place.1) && seen.insert((i, j)) {
            places.push(place);
            todo.extend([(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)]);
        }
    }
    places
}

#[test]
fn a_checkpoint_after_every_door_and_never_far_apart() {
    for level in 1..=LEVELS {
        for seed in 0..5 {
            let a = Adventure::new(seed, level);
            let rooms = &a.path.rooms;
            let marked = |room: usize| a.checkpoints.contains(&room);
            assert_eq!(rooms[a.checkpoints[0]].center, a.path.map.start);
            for l in &a.path.locks {
                let after = a.path.passages[l.passage].to;
                assert_eq!(marked(after), rooms[after].kind != RoomKind::End, "seed {seed}, level {level}");
            }
            let way = rooms.len() - 1;
            for k in 0..way.saturating_sub(CHECKPOINT_EVERY - 1) {
                assert!((k..k + CHECKPOINT_EVERY).any(marked), "seed {seed}, level {level}: none from {k}");
            }
        }
    }
}

#[test]
fn the_player_comes_back_at_the_last_checkpoint_and_doors_stay_open() {
    let mut a = Adventure::new(3, 8);
    let [first, second] = [1, 2].map(|k| a.path.rooms[a.checkpoints[k]].center);
    assert_eq!(go(&mut a, second).checkpoint, Some(2));
    // Going back to an earlier one changes nothing.
    assert_eq!(go(&mut a, first).checkpoint, None);
    // The first door opens, by its triggers.
    let lock = a.path.locks[0].clone();
    for t in &lock.triggers {
        a.arena.put_player(t.from);
        let color = |k: usize| (t.color - a.arena.player().cannons()[k].wavelength()).abs() < 0.1;
        let both = !color(0) && !color(1);
        let input = Input {
            fire: [both || color(0), both || color(1)],
            aim: (t.at.0 - t.from.0, t.at.1 - t.from.1),
            ..Input::default()
        };
        assert!((0..1000).any(|_| !a.step(input).0.triggered.is_empty()), "{t:?}");
    }
    assert_eq!(a.doors().0, 1);
    a.arena.wound_player(PLAYER_HULL);
    let back = (0..RESPAWN_PAUSE + 1).filter(|_| a.step(Input::default()).1.came_back).count();
    assert_eq!(back, 1);
    let p = a.arena.player();
    assert_eq!(((p.x, p.y), p.hull(), a.doors().0), (second, PLAYER_HULL, 1));
    let gate = a.path.passages[lock.passage].gate;
    assert!(!a.arena.is_wall((gate.0 + gate.2) / 2, (gate.1 + gate.3) / 2), "the door closed again");
    // It can still fly and fire.
    let events = a.step(Input { fire: [true, true], move_dir: (1.0, 0.0), ..Input::default() }).0;
    assert_eq!(events.fired.len(), 2);
}

#[test]
fn the_last_room_completes_the_level_once() {
    // One that has no boss yet; with one, beating it does.
    let Some(level) = (1..=LEVELS).find(|&l| boss_of(l).is_none()) else { return };
    let mut a = Adventure::new(1, level);
    assert!(!a.is_completed());
    let end = a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().center;
    assert!(go(&mut a, end).completed && a.is_completed());
    assert!(!a.step(Input::default()).1.completed);
}

#[test]
fn coming_back_never_costs_hull_points() {
    let mut a = Adventure::new(1, 1);
    a.add_hull(5);
    a.come_back();
    assert_eq!(a.arena.player().hull(), PLAYER_HULL + 5);
}

#[test]
fn a_checkpoint_cannot_be_flown_past() {
    // From the way in to the way out of its room, cutting the corner: it
    // counts from anywhere in the room.
    let mut a = Adventure::new(3, 15);
    for k in 1..a.checkpoints.len() {
        let room = a.path.rooms[a.checkpoints[k]];
        let (x0, y0, x1, y1) = room.bounds;
        let far = |p: (f32, f32)| (p.0 - room.center.0).hypot(p.1 - room.center.1);
        // The free place of the room farthest from its center.
        let places = (x0 + 4..x1 - 4).step_by(6).flat_map(|x| (y0 + 4..y1 - 4).step_by(6).map(move |y| (x, y)));
        let places = places.map(|(x, y)| (x as f32, y as f32)).filter(|&p| a.arena.fits(p.0, p.1));
        let edge = places.max_by(|&p, &q| far(p).total_cmp(&far(q))).unwrap();
        assert!(far(edge) > 60.0, "{room:?}");
        assert_eq!(go(&mut a, edge).checkpoint, Some(k), "{edge:?} in {room:?}");
    }
}

#[test]
fn a_bomb_sets_off_the_triggers_near_it_whatever_their_color() {
    let mut a = Adventure::new(3, 8);
    let t = a.path.locks[0].triggers[0];
    a.arena.put_player(t.from);
    a.step(Input { bomb: true, ..Input::default() });
    let on = (0..400).any(|_| a.step(Input::default()).0.triggered.contains(&t.trigger));
    assert!(on, "{t:?}");
}

#[test]
fn coming_back_gives_no_bomb_back_and_stops_the_one_under_way() {
    let mut a = Adventure::new(1, 1);
    a.step(Input { bomb: true, ..Input::default() });
    assert!(a.arena.bomb().is_some());
    let left = a.arena.bombs();
    a.come_back();
    assert!(a.arena.bomb().is_none());
    assert_eq!(a.arena.bombs(), left);
}

/// The box of what stands of the boss; its room, while it is gone: to aim, not to measure.
fn boss_box(a: &Adventure) -> Rect {
    let standing = a.arena.boss().unwrap().every_part().map(|i| &a.arena.structures()[i]).filter(|s| !s.is_broken());
    let boxes = standing.map(|s| s.bounds()).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    let end = || a.path.rooms.iter().find(|r| r.kind == RoomKind::End).unwrap().bounds;
    boxes.unwrap_or_else(end)
}
