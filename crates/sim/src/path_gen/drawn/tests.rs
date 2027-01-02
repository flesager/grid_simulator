// SPDX-License-Identifier: GPL-3.0-or-later

use super::super::tests::reached;
use super::drawing::Drawing;
use super::levels::{BLUE, RED, Stop};
use super::*;
use crate::adventure::LEVELS;
use crate::arena::{Arena, Gusts, Input};
use crate::rng::Rng;
use crate::structure::Structure;
use crate::tuning::{AURORA_EVERY, SHOT_LEVELS, VIOLET};

/// The rooms of each level drawn by hand.
fn levels() -> Vec<&'static [Stop]> {
    (1..=LEVELS).map(plan).map(|l| l.stops).collect()
}

/// Every room that some level holds, but for the first and the last ones: its name and its
/// drawing.
fn rooms() -> Vec<(&'static str, &'static str)> {
    let between = |l: &'static [Stop]| l[1..l.len() - 1].iter();
    let mut rooms: Vec<_> = levels().into_iter().flat_map(between).map(|s| (s.name, s.drawn)).collect();
    rooms.sort_unstable();
    rooms.dedup();
    rooms
}

/// The drawing of this name.
pub(super) fn drawn(name: &str) -> &'static str {
    let all = levels().into_iter().flatten();
    all.into_iter().find(|s| s.name == name).unwrap_or_else(|| panic!("no level holds {name}")).drawn
}

/// A room met too often is what players tire of first: two levels at most, never one after
/// the other. The first room and the one before the boss only change from a level to the next.
#[test]
fn no_room_comes_back_too_often() {
    let levels = levels();
    for (name, _) in rooms() {
        let times = |l: &[Stop]| l.iter().filter(|s| s.name == name).count();
        let met: Vec<usize> = (0..levels.len()).filter(|&k| times(levels[k]) > 0).collect();
        assert!(levels.iter().all(|l| times(l) <= 1), "{name}: twice in a level");
        // The last chapter goes back over the lands: what was met twice before may come once more.
        let (before, last): (Vec<usize>, Vec<usize>) = met.iter().partition(|&&k| k < 90);
        assert!(before.len() <= 2 && last.len() <= 2 && met.len() <= 3, "{name}: at levels {met:?}, less one");
        assert!(met.windows(2).all(|w| w[1] - w[0] > 1), "{name}: at levels {met:?}, less one");
    }
    for (k, two) in levels.windows(2).enumerate() {
        let ends = |l: &[Stop]| [l[0].name, l[l.len() - 1].name];
        assert!(ends(two[0]).iter().zip(ends(two[1])).all(|(&a, b)| a != b), "levels {} and {}", k + 1, k + 2);
    }
}

/// A wire leads somewhere at both its ends: a block was missing before the pool of the room where the levels of the
/// storm start. Not where what is missing is the puzzle: a root broken off, the arrow of a vane, a wagon.
#[test]
fn no_wire_ends_on_nothing() {
    for stop in levels().into_iter().flatten().filter(|s| !["roots", "signpost", "wagon"].contains(&s.name)) {
        let drawing = Drawing::read(stop.drawn);
        for ((x, y), _) in drawing.blocks().filter(|&(_, c)| c == ':') {
            let around = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)];
            let ends = around.into_iter().filter(|&at| !['.', '%'].contains(&drawing.at(at))).count();
            assert!(ends >= 2, "{}: the wire at {x} {y} leads nowhere", stop.name);
        }
    }
}

/// One detour a level, with its hull point; and packs where there are burrows, no others.
#[test]
fn a_level_has_a_detour_and_its_packs_have_burrows() {
    for (k, level) in levels().into_iter().enumerate() {
        let drawings: Vec<Drawing> = level.iter().map(|s| Drawing::read(s.drawn)).collect();
        assert_eq!(drawings.iter().filter(|d| d.find('h').is_some()).count(), 1, "level {}", k + 1);
        for (stop, drawing) in level.iter().zip(&drawings) {
            assert_eq!(drawing.den.is_some(), !stop.packs.is_empty(), "level {}, {}", k + 1, stop.name);
        }
    }
}

/// Two of the eight positions, others for each room: all of them take too long to be
/// tried each time (see `..._in_every_position`).
fn two_positions(room: usize) -> Vec<(Point, bool)> {
    let all: Vec<_> = positions().collect();
    vec![all[(3 * room) % 8], all[(3 * room + 5) % 8]]
}

/// A room alone, in one of its eight positions, the start before it and the buffer room
/// after: its number is 1.
pub(super) fn alone(text: &str, heading: Point, flipped: bool, packs: &[Pack]) -> PathMap {
    let drawings = [Drawing::read(drawn("start")), Drawing::read(text), Drawing::read(drawn("buffer"))];
    let mut rooms: Vec<Pose> = Vec::new();
    let mut passages = Vec::new();
    for d in &drawings {
        let mut pose = Pose::new(d.size(), heading, flipped);
        if let Some(last) = rooms.last() {
            let from = last.point(drawings[rooms.len() - 1].way_out());
            let to = (from.0 + 6 * heading.0, from.1 + 6 * heading.1);
            passages.push(way(from, to));
            pose = pose.with(d.way_in().unwrap(), to);
        }
        rooms.push(pose);
    }
    let (x, y) = rooms[2].point(drawings[2].way_out());
    let ahead = (x + 23 * heading.0, y + 23 * heading.1);
    let lair = (ahead.0 - 23, ahead.1 - 23, ahead.0 + 23, ahead.1 + 23);
    let mut path = Layout { rooms, passages, lair, heading }.dig(&drawings, &[&[], packs, &[]], 1.0);
    path.map.is_a_garden = !path.map.leaves.is_empty();
    path
}

pub(super) fn positions() -> impl Iterator<Item = (Point, bool)> {
    super::super::DIRECTIONS.into_iter().flat_map(|h| [(h, false), (h, true)])
}

/// Whoever fires as a drawing says sets off each of its triggers.
#[test]
fn every_trigger_goes_on_as_its_drawing_says() {
    set_the_triggers_off(two_positions);
}

#[test]
#[ignore = "long: to run after a room changed"]
fn every_trigger_goes_on_in_every_position() {
    set_the_triggers_off(|_| positions().collect());
}

fn set_the_triggers_off(of_room: impl Fn(usize) -> Vec<(Point, bool)>) {
    // `ROOM=trellis,arbour` only tries those.
    let only = std::env::var("ROOM").unwrap_or_default();
    for (k, (name, text)) in rooms().into_iter().enumerate() {
        if !only.is_empty() && !only.split(',').any(|o| o == name) {
            continue;
        }
        let fires = Drawing::read(text).fires;
        for (heading, flipped) in of_room(k) {
            let path = alone(text, heading, flipped, &[BLUE]);
            assert_eq!(path.map.check(), Ok(()), "{name}, {heading:?}, {flipped}");
            let pose = pose_of(&path, text, heading, flipped);
            // Their numbers, in the order of the drawing, and how many rings are over each.
            let numbers = (0..path.map.structures.len()).filter(|&i| path.map.structures[i].as_trigger().is_some());
            let rings = |i: usize| path.map.rings.iter().find(|r| r.body == i).map_or(1, |r| r.colors.len());
            let triggers: Vec<(usize, usize)> = numbers.flat_map(|i| (0..rings(i)).map(move |n| (i, n))).collect();
            let lock_of = |i: usize| path.map.structures[i].as_trigger().map(|t| t.lock);
            let mut map = path.map.clone();
            for (k, (fire, &(trigger, over))) in fires.iter().zip(&triggers).enumerate() {
                // What only a vat spills reaches has its own test.
                let Some(fire) = fire else { continue };
                // What comes before is told by its play, that has its own test.
                if fire.is_after {
                    let play = format!("{}/src/path_gen/rooms/{name}.play", env!("CARGO_MANIFEST_DIR"));
                    assert!(std::path::Path::new(&play).exists(), "{name}: no play tells what comes before");
                    continue;
                }
                let (from, at) = (pose.middle(fire.from), pose.middle(fire.at));
                assert!(reached(&map)(from), "{name}, {heading:?}, {flipped}: {fire:?} is out of reach");
                let mut a = Arena::from_map(&Map { start: from, dens: Vec::new(), ..with_open_doors(&map) });
                // Stones hide some: broken first, as they have their own test.
                path.map.stones.iter().for_each(|s| a.break_part(s.body));
                // So are those set off before, but for what they open: they light lanterns.
                let before = triggers[..k].iter().filter(|t| lock_of(t.0) != lock_of(trigger));
                before.for_each(|t| a.light(t.0));
                (0..over).for_each(|_| a.peel(trigger));
                let buttons = [fire.color != SHOT_LEVELS[2], fire.color != SHOT_LEVELS[0]];
                let input = Input { fire: buttons, aim: (at.0 - from.0, at.1 - from.1), ..Input::default() };
                if fire.color == VIOLET {
                    // Taken from the well, then let go here.
                    a.move_player_to(path.map.wells[0].at);
                    assert!(
                        a.step(Input { action: true, ..Input::default() }).taken,
                        "{name}, {heading:?}, {flipped}: out of the well's reach"
                    );
                    a.move_player_to(from);
                    assert!(a.step(Input { action: true, fire: [false; 2], ..input }).let_go);
                }
                let input = Input { fire: if fire.color == VIOLET { [false; 2] } else { buttons }, ..input };
                if let Some(vane) = path.map.vanes.iter().find(|v| v.tail == trigger) {
                    // It turned to who comes in, and creaks: the time to go round.
                    a.move_player_to(path.rooms[1].center);
                    let creaks = |a: &Arena| a.vanes().any(|(v, does)| v.tail == vane.tail && does == Gusts::Creaks);
                    assert!((0..900).any(|_| (a.step(Input::default()), creaks(&a)).1), "{name}: it never creaks");
                    a.move_player_to(from);
                }
                // One of those lit in turn may be the last of them.
                // What moss hides is only lit once it is burnt.
                let moss = path.map.structures.iter().filter(|s| s.is_moss()).count();
                // The light of an aurora is only right one time out of three.
                let turns = path.map.lanterns.iter().filter(|l| l.turns.is_some()).count();
                let patience = 1080 + 1080 * (path.map.chimes.len() + moss) + 3 * AURORA_EVERY as usize * turns;
                let goes_on = |a: &mut Arena| {
                    (0..patience).any(|_| {
                        // Back there, if a post shoved them.
                        let (dx, dy) = (from.0 - a.player().x, from.1 - a.player().y);
                        let move_dir = if dx.hypot(dy) > 3.0 { (dx, dy) } else { (0.0, 0.0) };
                        a.step(Input { move_dir, ..input }).triggered.contains(&trigger)
                    })
                };
                let mut done = goes_on(&mut a);
                if !done && !path.map.embers.is_empty() {
                    // Behind the door of an iron: soft, that one is down.
                    a.hold_the_embers();
                    done = goes_on(&mut a);
                }
                assert!(done, "{name}, {heading:?}, {flipped}: {fire:?} sets nothing off");
                // A door inside the room, once it is open.
                let lock = map.structures[trigger].as_trigger().map(|t| t.lock);
                if lock.is_some_and(|l| l % LOCKS != 1) {
                    map.structures.retain(|s| s.door_lock() != lock);
                }
            }
        }
    }
}

/// Doors without triggers, once dens are taken away, would be refused.
pub(super) fn with_open_doors(map: &Map) -> Map {
    let kept = |s: &Structure| {
        s.door_lock().is_none_or(|l| !map.dens.iter().any(|d| d.lock == l) && !map.eyes.iter().any(|e| e.lock == l))
    };
    let mut map = map.clone();
    let doors: Vec<bool> = map.structures.iter().map(kept).collect();
    for (s, _) in map.structures.iter_mut().zip(doors).filter(|(_, kept)| !kept) {
        s.open();
    }
    map
}

/// Where the room that is alone was put.
pub(super) fn pose_of(path: &PathMap, text: &str, heading: Point, flipped: bool) -> Pose {
    put_at(path, 1, Pose::new(Drawing::read(text).size(), heading, flipped))
}

/// This position, moved to where a room of a path is.
pub(super) fn put_at(path: &PathMap, room: usize, mut pose: Pose) -> Pose {
    let b = BLOCK as i64;
    let (left, top) = (path.rooms[room].bounds.0 as i64 / b - 1, path.rooms[room].bounds.1 as i64 / b - 1);
    let now = pose.all();
    pose.corner = (pose.corner.0 + left - now.0, pose.corner.1 + top - now.1);
    pose
}

/// The weasels come out, each pack in turn, stay in, and the door opens with the last:
/// played by someone who stands at the way in and fires at the nearest.
#[test]
fn a_den_opens_once_all_who_live_there_are_dead() {
    fight_in_the_dens(|k| vec![two_positions(k)[k % 2]]);
}

#[test]
#[ignore = "long: to run after a room or the weasels changed"]
fn a_den_opens_in_every_position() {
    fight_in_the_dens(|_| positions().collect());
}

/// Somebody stands in the middle of a room and fires at the nearest of those who live there: the tick the
/// door opens at, the hull that is left, how many there were at once, and who is left.
fn fight_in(text: &str, packs: &[Pack], (heading, flipped): (Point, bool)) -> Fight {
    let path = alone(text, heading, flipped, packs);
    let door = path.locks[0].door;
    let mut a = Arena::from_map(&Map { start: path.rooms[1].center, ..path.map.clone() });
    a.add_hull(20);
    // Only who lives there keeps the door shut.
    let triggers = (0..path.map.structures.len()).filter(|&i| path.map.structures[i].as_trigger().is_some());
    triggers.for_each(|i| a.light(i));
    a.set_the_pads();
    a.scatter_the_flocks();
    path.map.stones.iter().for_each(|s| a.break_part(s.body));
    // On a step, or they stay behind the gate it holds.
    let on = path.map.steps.first().map(|s| middle(s.at));
    let (mut most, mut opened) = (0, None);
    for t in 0..180 * 60 {
        if let Some(at) = on {
            a.move_player_to(at);
        }
        let p = a.player();
        let (x, y) = (p.x, p.y);
        let alive = || a.structures().iter().filter(|s| s.is_enemy() && !s.is_broken());
        most = most.max(alive().count());
        let far = |s: &&Structure| (s.center().0 - x).hypot(s.center().1 - y);
        let nearest = alive().min_by(|s, o| far(s).total_cmp(&far(o)));
        let aim = nearest.map(|s| (s.center().0 - x, s.center().1 - y));
        let color = nearest.and_then(Structure::color);
        let fire = [color.is_some_and(|c| c != SHOT_LEVELS[2]), color.is_some_and(|c| c != SHOT_LEVELS[0])];
        if a.step(Input { fire, aim: aim.unwrap_or((0.0, 0.0)), ..Input::default() }).opened.contains(&door) {
            opened = Some(t);
            break;
        }
    }
    let alive = a.structures().iter().filter(|s| s.is_enemy() && !s.is_broken());
    (
        opened,
        a.player().hull(),
        most,
        alive.map(|s| (s.color(), s.bounds())).collect(),
        a.has_company(path.map.dens[0].room),
    )
}

/// The tick the door opened at, the hull, the most at once, who is left, and whether somebody lives there still.
type Fight = (Option<u32>, u32, usize, Vec<Left>, bool);
/// One that is left: its color, and where it is.
type Left = (Option<f32>, crate::structure::Rect);

/// The packs the levels put there, each room once for each set of them: nobody stays stuck.
#[test]
#[ignore = "long: to run after the packs of a level changed"]
fn the_packs_of_the_levels_can_be_beaten() {
    let mut all: Vec<(&str, &str, &[Pack])> = Vec::new();
    for stop in levels().into_iter().flatten().filter(|s| !s.packs.is_empty()) {
        if !all.iter().any(|o| (o.0, o.2) == (stop.name, stop.packs)) {
            all.push((stop.name, stop.drawn, stop.packs));
        }
    }
    // `PART=1/3`: one room out of three, from the second one; `ROOM=` only those.
    let part = std::env::var("PART").unwrap_or("0/1".into());
    let (nth, of) = part.split_once('/').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap())).expect("PART=1/3");
    let only = std::env::var("ROOM").unwrap_or_default();
    let all = all.into_iter().filter(|a| only.is_empty() || only.split(',').any(|o| o == a.0));
    let mut stuck = Vec::new();
    for (k, (name, text, packs)) in all.enumerate().skip(nth).step_by(of) {
        if !["furnace", "train", "vine", "perch"].iter().all(|m| Drawing::read(text).things(&[*m]).count() == 0) {
            continue;
        }
        for (heading, flipped) in two_positions(k) {
            let (opened, hull, most, left, lives) = fight_in(text, packs, (heading, flipped));
            let after = opened.map(|t| t / 180);
            println!("{name} {packs:?} {heading:?} {flipped}: {after:?} s, hull {hull}, {most} at once, left {left:?}");
            // Some doors want more than their death.
            if opened.is_none() && lives {
                stuck.push((name, packs, heading, flipped, left));
            }
        }
    }
    assert!(stuck.is_empty(), "never open: {stuck:#?}");
}

fn fight_in_the_dens(of_room: impl Fn(usize) -> Vec<(Point, bool)>) {
    let dens = rooms().into_iter().filter(|(_, text)| {
        let d = Drawing::read(text);
        // Where only they keep the door shut, once the triggers are on.
        let machines = d.things(&["furnace", "train", "vine", "perch"]).count();
        d.den == Some(1) && machines == 0
    });
    for (k, (name, text)) in dens.enumerate() {
        // Those who have hands, where they live.
        let packs = if ["maelstrom", "eclipse", "threads", "procession"].contains(&name) {
            [Pack::Hands(2), RED, Pack::Hands(2)]
        } else {
            [BLUE, RED, BLUE]
        };
        for (heading, flipped) in of_room(k + 1) {
            let (opened, hull, most, left, _) = fight_in(text, &packs, (heading, flipped));
            println!(
                "{name} {heading:?} {flipped}: opened after {:?} s, hull {hull} of 25, {most} at once",
                opened.map(|t| t / 180)
            );
            assert!(opened.is_some_and(|t| t > 180 * 6), "{name}, {heading:?}, {flipped}: {opened:?}, {left:?} left");
            assert!((3..=7).contains(&most), "{name}: {most} at once");
        }
    }
}

/// Nobody goes through a door that is shut, and all the way is open once they are not.
#[test]
fn a_drawn_path_goes_through_all_its_rooms() {
    for level in 1..=LEVELS {
        for seed in 0..40 {
            for large in [false, true] {
                let path = generate(seed, level, large);
                let name = format!("level {level}, seed {seed}, large {large}");
                assert_eq!(path.map.check(), Ok(()), "{name}");
                assert_eq!(path.rooms.len(), path.passages.len() + 1, "{name}");
                let mut map = path.map.clone();
                // The moths fly away, the vines are cut, the stones broken.
                for v in &path.map.vines {
                    map.structures[v.body] = Structure::scenery((0, 0, 1, 1));
                }
                for s in &path.map.stones {
                    map.structures[s.body] = Structure::scenery((0, 0, 1, 1));
                }
                map.structures.iter_mut().filter(|s| s.is_moth()).for_each(|s| *s = Structure::scenery((0, 0, 1, 1)));
                for (k, passage) in path.passages.iter().enumerate() {
                    let next = path.rooms[k + 1].center;
                    // The doors inside the room, whose triggers have their own test.
                    let inner =
                        |s: &Structure| s.door_lock().is_some_and(|l| l / LOCKS == k && (2..8).contains(&(l % LOCKS)));
                    map.structures.iter_mut().filter(|s| inner(s)).for_each(|s| *s = Structure::scenery((0, 0, 1, 1)));
                    if let Some(lock) = path.locks.iter().find(|l| l.passage == k) {
                        assert!(!reached(&map)(next), "{name}: a way round the door of room {k}");
                        map.structures[lock.door] = Structure::scenery((0, 0, 1, 1));
                    }
                    assert_eq!((passage.from, passage.to), (k, k + 1));
                    assert!(reached(&map)(next), "{name}: no way to room {}", k + 1);
                }
                // Each detour, once its door is open too.
                for s in map.structures.iter_mut().filter(|s| s.door_lock().is_some()) {
                    *s = Structure::scenery((0, 0, 1, 1));
                }
                assert!(path.gifts.iter().all(|g| reached(&map)(g.at)), "{name}: a gift out of reach");
                // Two minutes at most from the start to the boss, as the user wants it: the
                // flight alone takes 21 s of them.
                let long: f32 = path
                    .rooms
                    .windows(2)
                    .map(|r| (r[1].center.0 - r[0].center.0).hypot(r[1].center.1 - r[0].center.1))
                    .sum();
                assert!(long < 3500.0, "{name}: {long} cells from room to room");
            }
        }
    }
}

#[test]
#[should_panic(expected = "the way out has lock 1")]
fn a_door_that_is_not_where_it_is_said_is_refused() {
    Drawing::read(&drawn("two_buttons").replace("door 37 12 1", "door 37 12 2"));
}

#[test]
#[should_panic(expected = "is not a rectangle")]
fn a_line_that_names_another_block_is_refused() {
    Drawing::read(&drawn("two_buttons").replace("door 37 12 1", "door 37 14 1"));
}

/// Whoever fires red at the eye while it is open and goes back behind a low wall in time
/// is not hit, and breaks it.
#[test]
fn the_eye_breaks_to_who_comes_out_in_time() {
    for (heading, flipped) in two_positions(2) {
        let path = alone(drawn("eye"), heading, flipped, &[]);
        let pose = pose_of(&path, drawn("eye"), heading, flipped);
        let (out, shelter) = (pose.middle((18, 15)), pose.middle((12, 14)));
        let door = path.locks[0].door;
        let mut a = Arena::from_map(&Map { start: shelter, ..path.map.clone() });
        let hull = a.player().hull();
        let mut done = None;
        for t in 0..180 * 60 {
            let p = (a.player().x, a.player().y);
            let Some(iris) = a.eyes().next().map(|(s, ..)| s.center()) else {
                done = Some(t);
                break;
            };
            // Out as soon as it opens, back before it strikes.
            let soon = a.strikes().iter().any(|s| (0.62..1.0).contains(&s.progress(a.tick())));
            let to = if a.eyes().any(|(_, _, open)| open) && !soon { out } else { shelter };
            let there = (to.0 - p.0).hypot(to.1 - p.1) < 2.0;
            let move_dir = if there { (0.0, 0.0) } else { (to.0 - p.0, to.1 - p.1) };
            a.step(Input { move_dir, fire: [false, true], aim: (iris.0 - p.0, iris.1 - p.1), ..Input::default() });
        }
        println!("{heading:?} {flipped}: {:?} s, hull {}", done.map(|t| t as f32 / 180.0), a.player().hull());
        a.step(Input::default());
        assert!(done.is_some_and(|t| t > 180 * 5), "{heading:?} {flipped}: {done:?}");
        assert!(a.structures()[door].is_open() && a.player().hull() == hull);
    }
}

/// What a vat spills lights what a hand cannot: too much of both, the secret of the first
/// one; in the distillery blue the nook, and red, by the plate beside it, the way out.
#[test]
fn what_a_vat_spills_opens_the_doors_behind_it() {
    let spills = [("vat", [true; 2], 9), ("distillery", [true, false], 9), ("distillery", [false, true], 1)];
    for ((name, fire, lock), (heading, flipped)) in
        spills.into_iter().flat_map(|s| two_positions(3).into_iter().map(move |p| (s, p)))
    {
        let path = alone(drawn(name), heading, flipped, &[]);
        let vat = path.map.vats[0];
        let is_it = |s: &Structure| s.as_trigger().is_some_and(|t| t.lock % LOCKS == lock);
        let lit = path.map.structures.iter().position(is_it).expect("a trigger");
        let mut a = Arena::from_map(&Map { start: path.rooms[1].center, ..path.map.clone() });
        let at = a.structures()[vat.body].center();
        // Held, from where one comes in.
        let p = (a.player().x, a.player().y);
        let input = Input { fire, aim: (at.0 - p.0, at.1 - p.1), ..Input::default() };
        let (mut spilled, mut last) = (false, None);
        let on = (0..180 * 30).find(|_| {
            let events = a.step(if spilled { Input::default() } else { input });
            if !events.spilled.is_empty() {
                println!("spilled, a tick after {last:?}");
                spilled = true;
            }
            last = a.structures()[vat.body].columns();
            events.triggered.contains(&lit)
        });
        println!("{name} {heading:?} {flipped}: lock {lock} after {:?} s", on.map(|t| t as f32 / 180.0));
        assert!(spilled && on.is_some(), "{name} {heading:?} {flipped}: spilled {spilled}");
    }
}

/// Firing straight at the bird from where one comes in does nothing; by a mirror, it does.
#[test]
fn the_bird_is_only_reached_by_the_mirrors() {
    for (heading, flipped) in two_positions(4) {
        let path = alone(drawn("perch"), heading, flipped, &[]);
        let bird = path.map.vanes[0];
        let start = path.rooms[1].center;
        let ahead = (bird.at.1 - start.1).atan2(bird.at.0 - start.0);
        let when = |angle: f32| {
            let mut a = Arena::from_map(&Map { start, ..path.map.clone() });
            let input = Input { fire: [true, false], aim: (angle.cos(), angle.sin()), ..Input::default() };
            (0..180 * 8).find(|_| a.step(input).triggered.contains(&bird.tail))
        };
        let straight = when(ahead);
        let aims = (4..8).flat_map(|k| [k as f32, -k as f32]).map(|k| ahead + k * std::f32::consts::PI / 24.0);
        let by_a_mirror: Vec<f32> = aims.filter_map(when).map(|t| t as f32 / 180.0).collect();
        println!("{heading:?} {flipped}: straight {straight:?}, by a mirror {by_a_mirror:?} s");
        assert!(straight.is_none() && by_a_mirror.iter().any(|&t| t < 4.0), "{heading:?} {flipped}");
    }
}

/// The door of a gauge, and a moth in it that a lamp draws away for a while: the gauge
/// takes longer to fill, so it comes first.
#[test]
fn the_gauge_then_the_lamp_and_not_the_other_way() {
    for (heading, flipped) in two_positions(5) {
        let path = alone(drawn("night_shift"), heading, flipped, &[]);
        let pose = pose_of(&path, drawn("night_shift"), heading, flipped);
        let numbers = (0..path.map.structures.len()).filter(|&i| path.map.structures[i].as_trigger().is_some());
        let [gauge, lamp] = numbers.take(2).collect::<Vec<_>>()[..] else { panic!("a gauge, then a lamp") };
        let red = [false, true];
        let (gauge, lamp) = ((gauge, (14, 17), (14, 3), red), (lamp, (22, 18), (28, 24), red));
        for (order, goes) in [(vec![gauge, lamp], true), (vec![gauge], false), (vec![lamp, gauge], false)] {
            let mut a = Arena::from_map(&Map { start: pose.middle((14, 17)), ..path.map.clone() });
            let fly = |a: &mut Arena, to: Point, fire: [bool; 2], at: Point, done: &dyn Fn(&Arena) -> bool| {
                let (to, at) = (pose.middle(to), pose.middle(at));
                (0..180 * 12).any(|_| {
                    let p = (a.player().x, a.player().y);
                    let there = (to.0 - p.0).hypot(to.1 - p.1) < 3.0;
                    let move_dir = if there { (0.0, 0.0) } else { (to.0 - p.0, to.1 - p.1) };
                    a.step(Input { move_dir, fire, aim: (at.0 - p.0, at.1 - p.1), ..Input::default() });
                    done(a) || (there && fire == [false; 2])
                })
            };
            for (i, from, at, fire) in &order {
                let done = |a: &Arena| {
                    let s = &a.structures()[*i];
                    s.is_on() && (!s.is_gauge() || s.charge() > 0.95)
                };
                assert!(fly(&mut a, *from, *fire, *at, &done), "{heading:?} {flipped}");
            }
            let set = a.tick();
            for to in [(36, 20), (42, 23), (52, 23)] {
                fly(&mut a, to, [false; 2], to, &|_| false);
            }
            let beyond = path.passages[1].gate;
            let (x, y) = (a.player().x, a.player().y);
            let far = |x: f32, y: f32| (x - path.rooms[2].center.0).hypot(y - path.rooms[2].center.1);
            let (gx, gy) = middle(beyond);
            let through = far(x, y) < far(gx, gy);
            println!("{heading:?} {flipped}: set after {set} ticks, over at {}, through {through}", a.tick());
            assert_eq!(through, goes, "{heading:?} {flipped}, {} first", order[0].0);
        }
    }
}
/// Whoever stands anywhere sees them come: they do not jam in the narrow places, nor behind
/// a vane, but once in a great while. Without waves, that take most of the time.
#[test]
fn weasels_do_not_jam() {
    let rooms = [
        "rings",
        "shy_den",
        "vane_den",
        "wind_tunnel",
        "pinwheel",
        "comb",
        "cedars",
        "bracken",
        "camp",
        "deer_path",
        "den",
        "edge",
        "glade",
        "grove",
        "log_jam",
        "roosts",
        "root_cellar",
        "round_hill",
        "two_banks",
        "two_hedges",
        "avenue",
        "beanpoles",
        "drying_green",
        "ha_ha",
        "hedgerows",
        "hives",
        "lawn",
        "nursery",
        "orchard",
        "palm_house",
        "parterre",
        "tea_garden",
        "topiary",
    ];
    nobody_jams(&rooms, &[RED, Pack::Trio, BLUE]);
}

/// Nor do jerboas, among the heaps they kick up and the sand of the room.
#[test]
fn jerboas_do_not_jam() {
    let hops = Pack::Of(crate::waves::EnemyKind::Jerboa, SHOT_LEVELS[0]);
    let rooms = ["dunes", "gate_den", "cage_den", "glass_alley", "kiln_yard", "dung_yard", "white_pan", "hour_den"];
    nobody_jams(&rooms, &[hops, Pack::Trio, hops]);
}

fn nobody_jams(rooms: &[&str], packs: &[Pack]) {
    let (mut jams, mut runs) = (0, 0);
    for &name in rooms {
        for (n, (heading, flipped)) in positions().enumerate() {
            let path = alone(drawn(name), heading, flipped, packs);
            let mut a = Arena::from_map(&Map { start: path.rooms[1].center, ..path.map.clone() });
            a.still_the_waves();
            let (left, top, right, bottom) = path.rooms[1].bounds;
            let mut rng = Rng::new(n as u64);
            let can_be_there = reached(&path.map);
            // Where each was, and since when: it moves on, or it is near the ship.
            let mut seen = std::collections::HashMap::new();
            for t in 0..180 * 40u64 {
                if t % 1200 == 0 {
                    let places = std::iter::repeat_with(|| {
                        ((left + rng.below(right - left)) as f32, (top + rng.below(bottom - top)) as f32)
                    });
                    let there = places.into_iter().find(|&p| a.fits(p.0, p.1) && can_be_there(p)).expect("a place");
                    a.move_player_to(there);
                    seen.clear();
                }
                a.add_hull(1);
                a.step(Input::default());
                let ship = (a.player().x, a.player().y);
                let far = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1);
                for (i, s) in a.structures().iter().enumerate().filter(|(_, s)| s.is_enemy() && !s.is_broken()) {
                    let last = seen.entry(i).or_insert((s.center(), t));
                    if far(last.0, s.center()) > 14.0 || far(ship, s.center()) < 90.0 {
                        *last = (s.center(), t);
                    }
                    if t - last.1 == 720 {
                        println!("{name}, {heading:?}, {flipped}: one jams at {:?}, the ship at {ship:?}", s.center());
                        jams += 1;
                    }
                }
            }
            runs += 1;
        }
    }
    assert!(20 * jams <= runs, "{jams} in {runs} runs of 40 s");
}

/// The door of the first lamps shows them as they are in the room, whatever its position: the one
/// on top of its sign is the one on top, or on the left.
#[test]
fn a_door_shows_its_lamps_in_the_order_of_the_room() {
    for (name, flat) in [("first_lamp", false), ("vigil", true)] {
        for (heading, flipped) in positions() {
            let path = alone(drawn(name), heading, flipped, &[]);
            let at: Vec<(f32, f32)> = path.map.embers.iter().map(|e| path.map.structures[e.body].center()).collect();
            // The door is across the way.
            let is_upright = heading.0 != 0;
            // Those of the vigil are in a row along the way, the first ones are spread along the door.
            let place = |p: &(f32, f32)| if is_upright != flat { p.1 } else { p.0 };
            assert!(at.windows(2).all(|two| place(&two[0]) < place(&two[1])), "{name}, {heading:?}, {flipped}: {at:?}");
        }
    }
}
