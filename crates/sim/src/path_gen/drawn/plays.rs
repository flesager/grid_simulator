// SPDX-License-Identifier: GPL-3.0-or-later
//! Puzzles of several steps, played from the way in to the last button as their `rooms/*.play`
//! tells: a `fire` line only says that a button can be set off, not that a room can be solved.
//! Each is played in its room alone, and in its level (`adventure::tests::on_the_way`).
//!
//! An order a line: `fly COL ROW`, or `drift COL ROW` to about there, over a current; `ride
//! COLOR at COL ROW for SECONDS by COL ROW`: as near to there as the water lets one; `hold COLOR at COL ROW for SECONDS`, `tap COLOR at COL ROW`
//! for a moment, `next N` waits for the Nth of those lit in turn to be about to, `... till LOCK` to stop as that lock is on; `call COL ROW`: both keys at that rod, then
//! waits there until the lightning fell; `wait SECONDS`; `take`: what the well there holds, that has to be full,
//! after `fills` if it was just emptied, then `throw COL ROW`, or `let COL ROW` for who does not wait to see;
//! `push COLOR at COL ROW to COL ROW for SECONDS`: flies there, firing all the while; `lamp`: the action key,
//! that takes the lantern or puts it down; `knock COLOR at COL ROW times N`: so many short presses, then none;
//! `asks`: waits until a tree has knocked, and listens; `teach COLOR at COL ROW to COLOR`: fires there until the
//! tree of that block has that color; `tub`: the action key, that takes the orange tree or puts it down; `sings`: waits until
//! a cricket did; `say COLOR at COL ROW`: fires there until the hush of that block lets the other voice by; `parts COL ROW`:
//! waits, silent, until somebody else has it let one by;
//! `shuts` waits until an eye opened and shut again; `passes COL ROW`: waits for the engine of a train there;
//! `on LOCK`: that lock must be on by now.

use super::drawing::Drawing;
use super::tests::{alone, pose_of, positions, put_at};
use super::*;
use crate::arena::{Arena, Chime, Chimes, Input, Knocking, Lead, SandState, Voice};
use crate::structure::{Structure, holds};
use crate::tuning::{LEAVES_COLORS, SHOT_LEVELS, YELLOW};
use std::ops::Range;

/// The rooms that have a play: their name, their drawing, their play.
fn plays() -> Vec<(String, String, String)> {
    with_a("play")
}

/// The rooms that have a file of that kind beside their drawing.
fn with_a(kind: &str) -> Vec<(String, String, String)> {
    let rooms = concat!(env!("CARGO_MANIFEST_DIR"), "/src/path_gen/rooms");
    let files = std::fs::read_dir(rooms).expect("the rooms").map(|f| f.expect("a room").path());
    let read = |path: std::path::PathBuf| {
        let text = |p: &std::path::Path| std::fs::read_to_string(p).expect("a text");
        let name = path.file_stem().expect("a name").to_string_lossy().into_owned();
        (name, text(&path.with_extension("txt")), text(&path))
    };
    let mut all: Vec<_> = files.filter(|p| p.extension().is_some_and(|e| e == kind)).map(read).collect();
    // `ROOM=ice,isles` only tries those whose name starts so.
    let only = std::env::var("ROOM").unwrap_or_default();
    all.retain(|(name, ..)| only.split(',').any(|o| name.starts_with(o)));
    all.sort();
    all
}

/// The two cannons for the letter of a color.
fn cannons(letter: &str) -> [bool; 2] {
    match letter {
        "b" => [true, false],
        "r" => [false, true],
        "g" => [true, true],
        _ => panic!("no cannon fires {letter}"),
    }
}

/// What a play is played in: a room alone, or a whole level.
pub(crate) trait Played {
    fn arena(&self) -> &Arena;
    fn step(&mut self, input: Input);
}

impl Played for Arena {
    fn arena(&self) -> &Arena {
        self
    }

    fn step(&mut self, input: Input) {
        self.step(input);
    }
}

struct Player<'a, S> {
    stage: &'a mut S,
    ticks: u32,
}

impl<S: Played> Player<'_, S> {
    fn place(&self) -> (f32, f32) {
        (self.stage.arena().player().x, self.stage.arena().player().y)
    }

    /// Stays there, or flies there, firing.
    fn act(&mut self, to: (f32, f32), fire: [bool; 2], at: Option<(f32, f32)>) {
        let (x, y) = self.place();
        let far = (to.0 - x).hypot(to.1 - y);
        let move_dir = if far > 3.0 { (to.0 - x, to.1 - y) } else { (0.0, 0.0) };
        let aim = at.map_or((0.0, 0.0), |(ax, ay)| (ax - x, ay - y));
        self.stage.step(Input { move_dir, fire, aim, ..Input::default() });
        self.ticks += 1;
    }
}

/// The play of a room of a level, where that room is.
pub(crate) struct Script {
    orders: String,
    pose: Pose,
    room: usize,
}

/// The plays of the rooms of a level, by number: nothing for those that have none.
pub(crate) fn scripts(path: &PathMap, seed: u64, level: u32, large: bool) -> Vec<Option<Script>> {
    let (stops, drawings, layout) = laid(seed, level, large);
    let all = plays();
    let script = |k: usize| {
        let (.., orders) = all.iter().find(|(name, ..)| name == stops[k].name)?;
        Some(Script { orders: orders.clone(), pose: put_at(path, k, layout.rooms[k]), room: k })
    };
    (0..drawings.len()).map(script).collect()
}

/// Plays a room in one position: how long it took, or the order that failed.
fn play(text: &str, orders: &str, heading: Point, flipped: bool) -> Result<f32, String> {
    play_with(text, orders, heading, flipped, 0..0)
}

/// The same, all the triggers of these locks on from the start, and their doors open.
fn play_with(text: &str, orders: &str, heading: Point, flipped: bool, on: Range<usize>) -> Result<f32, String> {
    play_there(text, orders, (heading, flipped), on, false)
}

/// The same as in a land where waves borrow coats, or not.
fn play_there(
    text: &str,
    orders: &str,
    (heading, flipped): (Point, bool),
    on: Range<usize>,
    coats: bool,
) -> Result<f32, String> {
    // Who lives there would only be in the way.
    let packs: &[Pack] = &[];
    let path = alone(text, heading, flipped, packs);
    let pose = pose_of(&path, text, heading, flipped);
    let mut map = Map { start: path.rooms[1].center, dens: Vec::new(), ..path.map.clone() };
    map.is_a_garden |= coats;
    let doors = map.structures.iter_mut().filter(|s| s.door_lock().is_some_and(|l| on.contains(&l)));
    doors.for_each(Structure::open);
    let mut arena = Arena::from_map(&map);
    for i in 0..map.structures.len() {
        // Rods are for no lock: they go off again.
        if map.structures[i].as_trigger().is_some_and(|t| on.contains(&t.lock)) && !arena.is_a_rod(i) {
            arena.light(i);
        }
    }
    Script { orders: orders.to_owned(), pose, room: 1 }.run(&path, &mut arena)
}

impl Script {
    /// These orders, in a room that is alone.
    pub(super) fn of(orders: &str, pose: Pose) -> Self {
        Self { orders: orders.to_owned(), pose, room: 1 }
    }

    /// Plays it from where the player is: how long it took, or the order that failed.
    pub(crate) fn run(&self, path: &PathMap, stage: &mut impl Played) -> Result<f32, String> {
        let (pose, first) = (self.pose, LOCKS * self.room);
        let mut p = Player { stage, ticks: 0 };
        for order in self.orders.lines().filter(|l| !l.is_empty()) {
            let words: Vec<&str> = order.split_whitespace().collect();
            let number = |k: usize| words[k].parse::<f32>().unwrap_or_else(|_| panic!("a number in: {order}"));
            let place = |k: usize| pose.middle((number(k) as i64, number(k + 1) as i64));
            let done = match words[0] {
                "fly" | "drift" => {
                    let (to, near) = (place(1), if words[0] == "drift" { 14.0 } else { 3.5 });
                    (0..180 * 12).any(|_| {
                        p.act(to, [false; 2], None);
                        (to.0 - p.place().0).hypot(to.1 - p.place().1) < near
                    })
                }
                "hold" | "tap" => {
                    let (from, ticks) = (p.place(), if words[0] == "tap" { 10 } else { (180.0 * number(6)) as u32 });
                    // Until a lock is on, if it says so.
                    let till = words.get(8).map(|_| first + number(8) as usize);
                    for _ in 0..ticks {
                        if till.is_some_and(|l| p.stage.arena().lock(l).all(|(_, on)| on)) {
                            break;
                        }
                        p.act(from, cannons(words[1]), Some(place(3)));
                    }
                    true
                }
                "call" => {
                    let (from, at) = (p.place(), place(1));
                    let falls = |a: &Arena| a.rods().any(|r| r.1.is_some());
                    let called = (0..180 * 4).any(|_| {
                        p.act(from, [true; 2], Some(at));
                        falls(p.stage.arena())
                    });
                    called
                        && (0..180 * 2).any(|_| {
                            p.act(from, [false; 2], None);
                            !falls(p.stage.arena())
                        })
                }
                // As near to there as the water lets one, once near enough: aiming, then firing.
                "ride" => {
                    let (at, by) = (place(3), place(8));
                    let far = |(x, y): (f32, f32)| (by.0 - x).hypot(by.1 - y);
                    for _ in 0..360 {
                        if far(p.place()) < 12.0 {
                            break;
                        }
                        p.act(by, [false; 2], Some(at));
                    }
                    (0..(180.0 * number(6)) as u32).for_each(|_| p.act(by, cannons(words[1]), Some(at)));
                    true
                }
                "push" => {
                    let (at, to) = (place(3), place(6));
                    (0..(180.0 * number(9)) as u32).for_each(|_| p.act(to, cannons(words[1]), Some(at)));
                    true
                }
                "lamp" => {
                    let held = |a: &Arena| a.hand_lamps().any(|l| l.in_hand);
                    let was = held(p.stage.arena());
                    p.stage.step(Input { action: true, ..Input::default() });
                    held(p.stage.arena()) != was
                }
                "teach" => {
                    let (from, at) = (p.place(), place(3));
                    let wanted = match words[6] {
                        "b" => SHOT_LEVELS[0],
                        "g" => SHOT_LEVELS[1],
                        "y" => YELLOW,
                        "r" => SHOT_LEVELS[2],
                        _ => panic!("a color in: {order}"),
                    };
                    let has = |a: &Arena| a.trees().any(|t| holds(t.at, at) && t.color == wanted);
                    (0..180 * 12).any(|_| {
                        let done = has(p.stage.arena());
                        if !done {
                            p.act(from, cannons(words[1]), Some(at));
                        }
                        done
                    })
                }
                "say" | "parts" => {
                    let says = words[0] == "say";
                    let (from, at) = (p.place(), place(if says { 3 } else { 1 }));
                    let was = p.stage.arena().hushes().find(|h| holds(h.at, at)).map(|h| h.open.map(|o| o.0));
                    let opens = |a: &Arena| {
                        let hush = a.hushes().find(|h| holds(h.at, at)).unwrap_or_else(|| panic!("no hush: {order}"));
                        let now = hush.open.map(|o| o.0);
                        // The one it waits for after this word.
                        let wanted = says.then(|| if words[1] == "b" { Voice::Big } else { Voice::Small });
                        now.is_some() && (now == wanted || !says && Some(now) != was)
                    };
                    (0..180 * 8).any(|_| {
                        let done = opens(p.stage.arena());
                        if !done {
                            p.act(from, if says { cannons(words[1]) } else { [false; 2] }, Some(at));
                        }
                        done
                    })
                }
                "tub" => {
                    let held = |a: &Arena| a.trees().any(|t| t.in_hand);
                    let was = held(p.stage.arena());
                    p.stage.step(Input { action: true, ..Input::default() });
                    held(p.stage.arena()) != was
                }
                "sings" => {
                    let from = p.place();
                    let near = |a: &Arena| a.crickets().map(|c| c.1).fold(0.0, f32::max);
                    let mut was = 0.0;
                    (0..180 * 6).any(|_| {
                        p.act(from, [false; 2], None);
                        let now = near(p.stage.arena());
                        std::mem::replace(&mut was, now) > now
                    })
                }
                "asks" => {
                    let from = p.place();
                    let listens = |a: &Arena| a.knockers().any(|k| k.1 == Knocking::Listens { heard: 0 });
                    // As it begins to: it does not for long.
                    let mut did = true;
                    (0..180 * 20).any(|_| {
                        p.act(from, [false; 2], None);
                        let does = listens(p.stage.arena());
                        let was = std::mem::replace(&mut did, does);
                        does && !was
                    })
                }
                "knock" => {
                    let (from, at) = (p.place(), Some(place(3)));
                    for _ in 0..number(6) as u32 {
                        (0..12).for_each(|_| p.act(from, cannons(words[1]), at));
                        (0..42).for_each(|_| p.act(from, [false; 2], at));
                    }
                    (0..120).for_each(|_| p.act(from, [false; 2], at));
                    true
                }
                "take" => {
                    p.stage.step(Input { action: true, ..Input::default() });
                    p.stage.arena().charge().is_some()
                }
                // Until the eye there shuts.
                "shuts" => {
                    let from = p.place();
                    let opens = |a: &Arena| {
                        a.eyes().any(|(iris, _, open)| {
                            let (x, y) = iris.center();
                            open && (x - from.0).hypot(y - from.1) < 500.0
                        })
                    };
                    (0..180 * 6).any(|_| (p.act(from, [false; 2], None), opens(p.stage.arena())).1)
                        && (0..180 * 6).any(|_| (p.act(from, [false; 2], None), !opens(p.stage.arena())).1)
                }
                // Until the well there is full.
                "fills" => {
                    let from = p.place();
                    (0..180 * 6).any(|_| (p.act(from, [false; 2], None), p.stage.arena().well_in_reach().is_some()).1)
                }
                "throw" | "let" => {
                    let (from, at) = (p.place(), place(1));
                    let carries = p.stage.arena().charge().is_some();
                    p.stage.step(Input { action: true, aim: (at.0 - from.0, at.1 - from.1), ..Input::default() });
                    let waits = if words[0] == "throw" { 180 * 3 } else { 0 };
                    (0..waits).for_each(|_| p.act(from, [false; 2], None));
                    carries
                }
                // Until the engine of a train is there.
                "passes" => {
                    let (from, (x, y)) = (p.place(), place(1));
                    (0..180 * 20).any(|_| {
                        p.act(from, [false; 2], None);
                        p.stage.arena().trains().any(|t| (t.engine.0.0 - x).hypot(t.engine.0.1 - y) < 5.0)
                    })
                }
                "wait" => {
                    let from = p.place();
                    (0..(180.0 * number(1)) as u32).for_each(|_| p.act(from, [false; 2], None));
                    true
                }
                // Until that one, of those lit in turn, is about to light up.
                "next" => {
                    let from = p.place();
                    (0..180 * 20).any(|_| {
                        p.act(from, [false; 2], None);
                        let next = |c: Chime| matches!(c, Chime::Next(near) if near < 0.35);
                        let lock_of = |i: usize| path.map.structures[i].as_trigger().map(|t| t.lock / LOCKS);
                        let here = |c: &&Chimes| lock_of(c.triggers[0]) == Some(self.room);
                        let that = path.map.chimes.iter().find(here).expect("chimes").triggers[number(1) as usize];
                        p.stage.arena().chimes().any(|(i, how)| i == that && next(how))
                    })
                }
                "on" => p.stage.arena().lock(first + number(1) as usize).all(|(_, on)| on),
                _ => panic!("an order unknown: {order}"),
            };
            if !done {
                return Err(format!("{order}, after {} s", p.ticks / 180));
            }
        }
        Ok(p.ticks as f32 / 180.0)
    }
}

/// Whoever freezes the way to a thick button two blocks beside where its play does has enough too:
/// what is asked for is ice, not one shape of it. Where there is water to freeze: one is ice already.
#[test]
fn ice_made_roughly_sets_a_thick_button_off() {
    let all: Vec<_> = positions().collect();
    for (k, (name, text, orders)) in plays()
        .into_iter()
        .filter(|(_, text, _)| {
            Drawing::read(text).things(&["thick"]).count() > 0 && Drawing::read(text).find('W').is_some()
        })
        .enumerate()
    {
        // The last part: after the locks that lead to it.
        let last = orders.trim_end().rfind("\non ").and_then(|end| orders[..end].rfind("\non ")).map_or(0, |i| i + 1);
        for by in [-2, 2] {
            let shifted = |line: &str| {
                let mut words: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
                if line.starts_with("hold b") {
                    words[4] = (words[4].parse::<i64>().expect("a row") + by).to_string();
                }
                words.join(" ")
            };
            let rough: Vec<String> = orders[last..].lines().map(shifted).collect();
            for (heading, flipped) in [all[(3 * k) % 8], all[(3 * k + 1) % 8]] {
                let took = play(&text, &format!("{}{}", &orders[..last], rough.join("\n")), heading, flipped);
                println!("{name}, {by} beside, {heading:?} {flipped}: {took:?}");
                assert!(took.is_ok(), "{name}, {by} beside, {heading:?}, {flipped}: {took:?}");
            }
        }
    }
}

fn play_them(of_room: impl Fn(usize) -> Vec<(Point, bool)>) {
    for (k, (name, text, orders)) in plays().into_iter().enumerate() {
        for (heading, flipped) in of_room(k) {
            // An old room of the garden is played as it is there, too.
            for coats in [false, true].into_iter().take(1 + usize::from(is_of_the_garden(&name))) {
                let took = play_there(&text, &orders, (heading, flipped), 0..0, coats);
                println!("{name} {heading:?} {flipped} {coats}: {took:?}");
                assert!(took.is_ok(), "{name}, {heading:?}, {flipped}, {coats}: {took:?}");
            }
        }
    }
}

#[test]
fn puzzles_are_solved_as_their_play_says() {
    let all: Vec<_> = positions().collect();
    play_them(|room| vec![all[(3 * room + 1) % 8]]);
}

#[test]
#[ignore = "long: to run after a room or a wave changed"]
fn puzzles_are_solved_in_every_position() {
    play_them(|_| positions().collect());
}

/// Whoever opened the detour first, or set off what opens nothing, can still go on: a tester could not,
/// where the tail of a vane opened it and the vane then never blew again.
#[test]
fn a_detour_opened_first_shuts_nobody_in() {
    let all: Vec<_> = positions().collect();
    let mut wrong = Vec::new();
    for (k, (name, text, orders)) in plays().into_iter().enumerate() {
        let (heading, flipped) = all[(3 * k + 2) % 8];
        let first = LOCKS + FOR_A_DETOUR..2 * LOCKS;
        let map = alone(&text, heading, flipped, &[]).map;
        let is_rod = |i: &usize| map.storms.iter().any(|s| s.rods.contains(i));
        let sets = |i: usize| map.structures[i].as_trigger().is_some_and(|t| first.contains(&t.lock));
        if !(0..map.structures.len()).any(|i| sets(i) && !is_rod(&i)) {
            continue;
        }
        // The fin of its vane stays where it is, in the way of who stands where its play does.
        let orders = if name == "gusts" {
            "fly 8 27\nhold r at 3 19 for 1.5\nfly 28 22\nfly 27 10\nhold r at 25 3 for 1.5\nwait 4\non 1"
        } else {
            &orders
        };
        let took = play_with(&text, orders, heading, flipped, first);
        println!("{name}, {heading:?} {flipped}: {took:?}");
        if took.is_err() {
            wrong.push((name, took));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Whoever began by a mistake can still go on: `rooms/*.slip`, the mistake, then the way. Each shut a player
/// in for good once.
#[test]
fn a_mistake_shuts_nobody_in() {
    let all: Vec<_> = positions().collect();
    for (k, (name, text, orders)) in with_a("slip").into_iter().enumerate() {
        for (heading, flipped) in [all[(3 * k) % 8], all[(3 * k + 5) % 8]] {
            let orders = orders.split_once('\n').expect("what it is, then its orders").1;
            let took = play(&text, orders, heading, flipped);
            println!("{name}, {heading:?} {flipped}: {took:?}");
            assert!(took.is_ok(), "{name}, {heading:?}, {flipped}: {took:?}");
        }
    }
}

/// What a room is there to forbid, in `rooms/*.cheat`: several tries, a blank line between two, and
/// what each is after `;`. None goes to its end.
#[test]
fn what_a_room_forbids_does_not_work() {
    let all: Vec<_> = positions().collect();
    try_to_cheat(|k| vec![all[k % 8]]);
}

#[test]
#[ignore = "long: to run after a room or a wave changed"]
fn what_a_room_forbids_works_in_no_position() {
    try_to_cheat(|_| positions().collect());
}

/// Whether a level where waves borrow coats has that room.
fn is_of_the_garden(name: &str) -> bool {
    (1..=crate::adventure::LEVELS).map(plan).any(|l| l.coats && l.stops.iter().any(|s| s.name == name))
}

fn try_to_cheat(of_try: impl Fn(usize) -> Vec<(Point, bool)>) {
    for (k, (name, text, tries)) in with_a("cheat").into_iter().enumerate() {
        for (n, one) in tries.split("\n\n").enumerate() {
            let (what, orders) = one.split_once('\n').expect("what it is, then its orders");
            for (heading, flipped) in of_try(3 * k + n) {
                // An old room of the garden is tried as it is there, too: waves are counted by height.
                for coats in [false, true].into_iter().take(1 + usize::from(is_of_the_garden(&name))) {
                    let took = play_there(&text, orders, (heading, flipped), 0..0, coats);
                    println!("{name}, {what}: {took:?}");
                    assert!(took.is_err(), "{name}, {heading:?}, {flipped}, {coats}: {what}, in {took:?} s");
                }
            }
        }
    }
}

/// From how many places of a room that see a button the right shot works: three out of four, or
/// a player who had the right thought concludes it was wrong. `SWEEP=lighthouse` tries one.
#[test]
#[ignore = "a tool: how forgiving a room is"]
fn sweep() {
    let name = std::env::var("SWEEP").expect("SWEEP=room");
    let text =
        std::fs::read_to_string(format!("{}/src/path_gen/rooms/{name}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let drawing = Drawing::read(&text);
    let (heading, flipped) = ((1, 0), false);
    let path = alone(&text, heading, flipped, &[]);
    let pose = pose_of(&path, &text, heading, flipped);
    let triggers: Vec<usize> =
        (0..path.map.structures.len()).filter(|&i| path.map.structures[i].as_trigger().is_some()).collect();
    for (k, fire) in drawing.fires.iter().enumerate().filter_map(|(k, f)| Some((k, f.as_ref()?))) {
        let shot = [fire.color != SHOT_LEVELS[2], fire.color != SHOT_LEVELS[0]];
        let (mut ok, mut from_where) = (0, Vec::new());
        let places = (1..drawing.size().1 - 1)
            .step_by(4)
            .flat_map(|y| (1..drawing.size().0 - 1).step_by(4).map(move |x| (x, y)));
        let is_free = |c| matches!(c, '.' | 'K');
        for at in places
            .filter(|&p| (0..2).all(|d| is_free(drawing.at((p.0 + d, p.1))) && is_free(drawing.at((p.0, p.1 + d)))))
        {
            let (from, to) = (pose.middle(at), pose.middle(fire.at));
            let map = Map { start: from, dens: Vec::new(), ..path.map.clone() };
            let mut a = Arena::from_map(&map);
            // The others are on by then: their lanterns are lit.
            triggers.iter().enumerate().filter(|(n, _)| *n != k).for_each(|(_, &i)| a.light(i));
            let input = Input { fire: shot, aim: (to.0 - from.0, to.1 - from.1), ..Input::default() };
            let on = (0..720).any(|_| (drop(a.step(input)), a.structures()[triggers[k]].is_on()).1);
            if on { ok += 1 } else { from_where.push(at) }
        }
        println!("{name}, button {k}: {ok} places, not from {} others: {from_where:?}", from_where.len());
    }
}

/// Whoever presses all keys without reading the order does not open a lock in rings from
/// wherever they stand.
#[test]
fn a_lock_in_rings_is_not_opened_without_a_thought() {
    use crate::arena::Arena;
    for name in ["scale", "bellows_den", "procession"] {
        let text = super::tests::drawn(name);
        let path = super::tests::alone(text, (1, 0), false, &[crate::arena::Pack::Same(15.0)]);
        let ring = path.map.rings[0].body;
        let (left, top, right, bottom) = path.rooms[1].bounds;
        let reached = crate::path_gen::tests::reached(&path.map);
        let at = path.map.structures[ring].center();
        for (how, press) in [("both", 0), ("in turn", 1), ("held", 2)] {
            let (mut opened, mut tried) = (0, 0);
            for x in (left + 24..right).step_by(90) {
                for y in (top + 24..bottom).step_by(90) {
                    let mut a = Arena::from_map(&crate::map::Map {
                        dens: Vec::new(),
                        ..super::tests::with_open_doors(&path.map)
                    });
                    let from = (x as f32, y as f32);
                    if !a.fits(from.0, from.1) || !reached(from) {
                        continue;
                    }
                    a.put_player(from);
                    tried += 1;
                    let aim = (at.0 - from.0, at.1 - from.1);
                    let done = (0..180 * 15u64).any(|t| {
                        let fire = match press {
                            0 => [t % 90 < 5; 2],
                            1 => [t % 180 < 5, (90..95).contains(&(t % 180))],
                            _ => [true; 2],
                        };
                        a.step(Input { fire, aim, ..Input::default() });
                        a.rings().next().is_none()
                    });
                    opened += usize::from(done);
                }
            }
            println!("{name}, {how}: from {opened} places of {tried}");
            assert!(10 * opened <= tried, "{name}, {how}: from {opened} places of {tried}");
        }
    }
}

/// Shows a play, order after order: the ice, and how far each trigger is. `LOOK=room` one of
/// `rooms/`, `AT=3` in the fourth of its positions, `ORDERS=file` others than its own, `DRY=1` with ditches in place of its water.
#[test]
#[ignore = "a tool: what becomes of a room as it is played"]
fn look() {
    let name = std::env::var("LOOK").expect("LOOK=room");
    let of = |kind: &str| format!("{}/src/path_gen/rooms/{name}.{kind}", env!("CARGO_MANIFEST_DIR"));
    let mut text = std::fs::read_to_string(of("txt")).unwrap();
    if std::env::var("DRY").is_ok() {
        text = text.replace('W', "~");
    }
    let orders = std::fs::read_to_string(std::env::var("ORDERS").unwrap_or(of("play"))).unwrap();
    let at = std::env::var("AT").map_or(0, |k| k.parse().expect("AT=0 to 7"));
    let (heading, flipped) = positions().nth(at).expect("one of the eight");
    let path = alone(&text, heading, flipped, &[]);
    let pose = pose_of(&path, &text, heading, flipped);
    let map = Map { start: path.rooms[1].center, dens: Vec::new(), ..path.map.clone() };
    let mut arena = Arena::from_map(&map);
    let drawing = Drawing::read(&text);
    for order in orders.lines().filter(|l| !l.is_empty()) {
        let script = Script { orders: order.to_owned(), pose, room: 1 };
        let took = script.run(&path, &mut arena);
        println!("{order}: {took:?}, at {:?}", (arena.player().x, arena.player().y));
        let (w, h) = drawing.size();
        for y in 0..h {
            let row = (0..w).map(|x| {
                let (cx, cy) = pose.middle((x, y));
                let holds = |b: crate::structure::Rect| {
                    (b.0 as f32..b.2 as f32).contains(&(cx - 3.0)) && (b.1 as f32..b.3 as f32).contains(&(cy - 3.0))
                };
                let ship = (arena.player().x - cx + 3.0).abs() < 3.0 && (arena.player().y - cy + 3.0).abs() < 3.0;
                let ice = arena.ice().find(|i| holds(i.bounds));
                let thing = arena.forgotten().find(|f| holds(arena.structures()[f.body].bounds()));
                if let Some(f) = thing.filter(|_| !ship) {
                    if f.left.is_none() {
                        return '·';
                    }
                    // There: a trunk, a log, a mirror.
                    return match f.kind {
                        crate::arena::ForgottenKind::Trunk => '|',
                        crate::arena::ForgottenKind::Log => ',',
                        crate::arena::ForgottenKind::Mirror => '/',
                    };
                }
                // A tree, by the color it has now, wherever it is.
                if let Some(t) = arena.trees().find(|t| holds(t.at)).filter(|_| !ship) {
                    let of = if t.kind == crate::arena::LeavesKind::Clipped { "5678" } else { "1234" };
                    let k = LEAVES_COLORS.iter().position(|&c| c == t.color);
                    return k.and_then(|k| of.chars().nth(k)).unwrap_or('?');
                }
                if let Some(h) = arena.hushes().find(|h| holds(h.at)).filter(|_| !ship) {
                    // Shut; open for the small voice, for the big one.
                    return match h.open.map(|o| o.0) {
                        None => '0',
                        Some(Voice::Small) => '"',
                        Some(Voice::Big) => 'I',
                    };
                }
                if let Some(s) = arena.sand().find(|s| holds(s.bounds)).filter(|_| !ship) {
                    // A window, hot glass, cold glass, litter, a heap.
                    return match s.state {
                        SandState::Window => 'X',
                        SandState::Glass if s.glows > 0.0 => 'G',
                        SandState::Glass => 'g',
                        SandState::Litter => ',',
                        SandState::Heap => 'D',
                        SandState::Bare => ' ',
                        SandState::Mirage => 'Z',
                    };
                }
                if let Some(l) = arena.leads().find(|l| holds(l.bounds)).filter(|_| !ship) {
                    return match l.lead {
                        // Just struck.
                        _ if l.struck.is_some() => '*',
                        Lead::Gutter { wet } => {
                            if wet {
                                '='
                            } else {
                                '-'
                            }
                        }
                        Lead::Wire => ':',
                        Lead::Earth => '_',
                    };
                }
                let iron = |&((ex, ey), _): &((f32, f32), f32)| (ex - cx).hypot(ey - cy) < 9.0;
                if arena.trains().any(|t| iron(&t.engine) || t.wagons.iter().any(iron)) {
                    return 'o';
                }
                match (ship, ice) {
                    (true, _) => '@',
                    (_, Some(i)) if i.frozen => 'K',
                    (_, Some(_)) => 'W',
                    _ => match drawing.at((x, y)) {
                        '.' => ' ',
                        c => c,
                    },
                }
            });
            println!("{}", row.collect::<String>());
        }
        arena.embers().for_each(|e| println!("  lamp or iron {}: {:?}", e.body, e.heat));
        arena.steps().for_each(|(s, down)| println!("  step at {:?}, down {down}", s.at));
        arena.late().iter().for_each(|(m, out)| println!("  the late one at {:?}, out {out}", m.at));
        arena.trees().filter(|t| t.learns.is_some()).for_each(|t| println!("  tree {:?} learns {:?}", t.at, t.learns));
        for (i, s) in arena.structures().iter().enumerate().filter(|(_, s)| s.as_trigger().is_some()) {
            println!("  button {i} at {:?}: {:.3}, on {}", s.bounds(), s.charge(), s.is_on());
        }
    }
}

/// Nobody is shut in by water, whatever froze and whatever melted. All of it open, blue lays a way
/// from each piece of land to another one, and so to the way in; and from a floe anywhere on it,
/// the last one left, to some land.
#[test]
#[ignore = "long: twenty minutes or so"]
fn nobody_is_shut_in_by_water() {
    // On the drawing: what is said of a room has capitals too.
    let is_wet = |d: &Drawing| ['W', 'K'].into_iter().any(|c| d.find(c).is_some());
    let mut wrong = Vec::new();
    for (name, text, _) in with_a("txt") {
        let drawing = Drawing::read(&text);
        // Starts and buffers: one only goes through.
        if !is_wet(&drawing) || drawing.find('N').is_some() || drawing.find('P').is_some() {
            continue;
        }
        let room = Wet::of(&text, &drawing);
        let (cut_off, stuck) = (room.lands_cut_off(), room.floes_one_is_stuck_on());
        let tried = room.floes().count();
        println!("{name}: {} pieces of land, cut off {cut_off:?}, {tried} floes, stuck on {stuck:?}", room.lands.len());
        // In one room a floe halfway is needed, twice as far as blue goes at once.
        if !cut_off.is_empty() || stuck.len() > 1 {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Nor by sand, once it heaped up again behind who broke it: from each place it shuts, red then blue
/// lead to another one, and so to the way in.
#[test]
#[ignore = "long: to run after a room with sand changed"]
fn nobody_is_shut_in_by_sand() {
    let has_sand = |d: &Drawing| ['D', 'R', 'U'].into_iter().any(|c| d.find(c).is_some());
    for (name, text, _) in with_a("txt") {
        let drawing = Drawing::read(&text);
        if !has_sand(&drawing) || drawing.find('N').is_some() || drawing.find('P').is_some() {
            continue;
        }
        let room = Wet::of(&text, &drawing);
        let cut_off = room.lands_cut_off();
        println!("{name}: {} places, cut off {cut_off:?}", room.lands.len());
        assert!(cut_off.is_empty(), "{name}: {cut_off:?}");
    }
}

/// A room with water, or sand, all its doors open but the way out, and its pieces of land.
struct Wet<'a> {
    drawing: &'a Drawing,
    pose: Pose,
    map: Map,
    lands: Vec<Vec<Point>>,
}

fn apart(p: Point, q: Point) -> i64 {
    (p.0 - q.0).pow(2) + (p.1 - q.1).pow(2)
}

impl<'a> Wet<'a> {
    fn of(text: &str, drawing: &'a Drawing) -> Self {
        let packs: &[Pack] = if drawing.den.is_some() { &[Pack::Same(SHOT_LEVELS[0])] } else { &[] };
        let path = alone(text, (1, 0), false, packs);
        let open = super::tests::with_open_doors(&path.map);
        let mut map = Map { start: path.rooms[0].center, dens: Vec::new(), ..open };
        let inner = |s: &&mut crate::structure::Structure| s.door_lock().is_some_and(|l| l % LOCKS != 1);
        map.structures.iter_mut().filter(inner).for_each(|s| s.open());
        let mut room = Self { drawing, pose: pose_of(&path, text, (1, 0), false), map, lands: Vec::new() };
        room.find_the_lands();
        room
    }

    /// The blocks where a ship holds, in pieces: those too small to stand on are left out.
    fn find_the_lands(&mut self) {
        let (w, h) = self.drawing.size();
        let probe = Arena::from_map(&self.map);
        let holds = |p: Point| {
            let is_land = matches!(self.drawing.at(p), '.' | 'h') || (self.drawing.at(p) == 'd' && p.0 < w - 1);
            let (x, y) = self.pose.middle(p);
            is_land && probe.fits(x, y)
        };
        let mut lands: Vec<Vec<Point>> = Vec::new();
        for p in (0..h).flat_map(|y| (0..w).map(move |x| (x, y))) {
            if !holds(p) || lands.iter().any(|l| l.contains(&p)) {
                continue;
            }
            let (mut seen, mut k) = (vec![p], 0);
            while k < seen.len() {
                let (x, y) = seen[k];
                k += 1;
                let new = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].into_iter().filter(|&q| holds(q));
                let new: Vec<Point> = new.filter(|q| !seen.contains(q)).collect();
                seen.extend(new);
            }
            if seen.len() > 5 {
                lands.push(seen);
            }
        }
        self.lands = lands;
    }

    /// Whether blue held toward there for a while, then flying, gets one from here to there in a
    /// few goes, on a floe of nine blocks at first: `None` if one does not hold there.
    fn gets(&self, from: Point, to: Point) -> Option<bool> {
        let (at, there) = (self.pose.middle(from), self.pose.middle(to));
        let here = (at.0 as usize / BLOCK, at.1 as usize / BLOCK);
        let mut map = self.map.clone();
        for (block, frozen) in map.waters.iter_mut().flat_map(|w| &mut w.blocks) {
            *frozen = block.0.abs_diff(here.0) <= 1 && block.1.abs_diff(here.1) <= 1;
        }
        let mut a = Arena::from_map(&map);
        if !a.fits(at.0, at.1) {
            return None;
        }
        a.put_player(at);
        let way = |a: &Arena| (there.0 - a.player().x, there.1 - a.player().y);
        let has_sand = !self.map.sands.is_empty();
        Some((0..4).any(|_| {
            for t in 0..if has_sand { 720 } else { 360 } {
                // Through sand: red first, for longer.
                let red = has_sand && t < 480;
                a.step(Input { fire: [!red, red], aim: way(&a), ..Input::default() });
            }
            for _ in 0..220 {
                a.step(Input { move_dir: way(&a), ..Input::default() });
            }
            way(&a).0.hypot(way(&a).1) < 14.0
        }))
    }

    /// A block of each piece of land that no way leads back from.
    fn lands_cut_off(&self) -> Vec<Point> {
        let main = self.lands.iter().position(|l| l.contains(&self.drawing.stand())).unwrap_or(0);
        let mut linked = vec![main];
        while let Some(k) = (0..self.lands.len()).find(|k| !linked.contains(k) && self.leads_to_one_of(*k, &linked)) {
            linked.push(k);
        }
        (0..self.lands.len()).filter(|k| !linked.contains(k)).map(|k| self.lands[k][0]).collect()
    }

    fn leads_to_one_of(&self, land: usize, linked: &[usize]) -> bool {
        linked.iter().any(|&other| {
            let pairs = self.lands[land].iter().step_by(3);
            let pairs = pairs.flat_map(|&p| self.lands[other].iter().step_by(5).map(move |&q| (apart(p, q), p, q)));
            let mut pairs: Vec<(i64, Point, Point)> = pairs.collect();
            pairs.sort();
            // The nearest, then a few others: a hole may be left on the shortest way.
            let n = pairs.len();
            let some = [0, n / 200, n / 50, n / 15, n / 8].map(|k| pairs[k.min(n - 1)]);
            some.into_iter().any(|(_, p, q)| self.gets(p, q) == Some(true))
        }) || self.leads_there_by_a_floe(land, linked)
    }

    /// Whether one gets from that piece of land to somewhere on the water, then from there, with only
    /// a floe left under oneself, to one of the others: round a corner, the straight way is rock.
    fn leads_there_by_a_floe(&self, land: usize, linked: &[usize]) -> bool {
        let nearest =
            |to: Point, l: usize| self.lands[l].iter().copied().min_by_key(|&q| apart(to, q)).expect("a block");
        let mut floes: Vec<Point> = self.floes().collect();
        floes.sort_by_key(|&f| apart(f, nearest(f, land)));
        floes.into_iter().take(12).any(|floe| {
            let goes_on = |&l: &usize| {
                let (near, level) = (nearest(floe, l), self.lands[l].iter().copied().find(|q| q.1 == floe.1));
                [Some(near), level].into_iter().flatten().any(|q| self.gets(floe, q) == Some(true))
            };
            self.gets(nearest(floe, land), floe) == Some(true) && linked.iter().any(goes_on)
        })
    }

    /// Places all over the water, but where nobody ever gets, all of it frozen: a pond in a ditch.
    fn floes(&self) -> impl Iterator<Item = Point> + '_ {
        let (w, h) = self.drawing.size();
        let mut map = self.map.clone();
        map.waters.iter_mut().flat_map(|w| &mut w.blocks).for_each(|b| b.1 = true);
        let frozen = Arena::from_map(&map);
        let holds = |p: Point| {
            let (x, y) = self.pose.middle(p);
            (0..w).contains(&p.0) && (0..h).contains(&p.1) && frozen.fits(x, y)
        };
        let mut seen = std::collections::HashSet::from([self.drawing.stand()]);
        let mut next = vec![self.drawing.stand()];
        while let Some((x, y)) = next.pop() {
            for q in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !seen.contains(&q) && holds(q) {
                    seen.insert(q);
                    next.push(q);
                }
            }
        }
        let all = (2..h).step_by(6).flat_map(move |y| (2..w).step_by(6).map(move |x| (x, y)));
        all.filter(move |p| matches!(self.drawing.at(*p), 'W' | 'K') && seen.contains(p))
    }

    /// Places on the water from which no land is reached.
    fn floes_one_is_stuck_on(&self) -> Vec<Point> {
        let is_stuck = |&p: &Point| {
            let nearest = |l: &Vec<Point>| l.iter().copied().min_by_key(|&q| apart(p, q));
            let mut near: Vec<Point> = self.lands.iter().filter_map(nearest).collect();
            near.sort_by_key(|&q| apart(p, q));
            let straight = |l: &Vec<Point>| l.iter().copied().filter(|q| q.1 == p.1 || q.0 == p.0).take(2).collect();
            near.extend(self.lands.iter().flat_map(|l| -> Vec<Point> { straight(l) }));
            // Not where one could not stand at all.
            self.gets(p, near[0])
                .is_some_and(|got| !got && !near[1..].iter().take(5).any(|&q| self.gets(p, q) == Some(true)))
        };
        self.floes().filter(is_stuck).collect()
    }
}

/// Lightning that falls by itself opens no door of a room that has a play, not even for a moment.
#[test]
fn nothing_is_solved_by_waiting_for_lightning() {
    for (name, text, _) in plays().into_iter().filter(|p| p.1.lines().any(|l| !l.starts_with(';') && l.contains('^'))) {
        let path = alone(&text, (1, 0), false, &[]);
        let map = Map { start: path.rooms[1].center, dens: Vec::new(), ..path.map.clone() };
        let mut arena = Arena::from_map(&map);
        for t in 0..180 * 50 {
            let events = arena.step(Input::default());
            assert!(events.opened.is_empty(), "{name}: a door opens after {} s", t / 180);
            arena.add_hull(1);
        }
    }
}
