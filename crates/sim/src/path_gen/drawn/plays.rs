// SPDX-License-Identifier: GPL-3.0-or-later
//! Puzzles of several steps, played from the way in to the last button as their `rooms/*.play`
//! tells: a `fire` line only says that a button can be set off, not that a room can be solved.
//! Each is played in its room alone, and in its level (`adventure::tests::on_the_way`).
//!
//! An order a line: `fly COL ROW`, or `drift COL ROW` to about there, over a current; `ride
//! COLOR at COL ROW for SECONDS by COL ROW`: as near to there as the water lets one; `hold COLOR at COL ROW for SECONDS`, `tap COLOR at COL ROW`
//! for a moment, `next N` waits for the Nth of those lit in turn to be about to, `... till LOCK` to stop as that lock is on; `wait SECONDS`; `on LOCK`: that lock must be on by now.

use super::drawing::Drawing;
use super::tests::{alone, pose_of, positions, put_at};
use super::*;
use crate::arena::{Arena, Chime, Chimes, Input};
use crate::tuning::SHOT_LEVELS;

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
    // Who lives there would only be in the way.
    let packs: &[Pack] = &[];
    let path = alone(text, heading, flipped, packs);
    let pose = pose_of(&path, text, heading, flipped);
    let map = Map { start: path.rooms[1].center, dens: Vec::new(), ..path.map.clone() };
    Script { orders: orders.to_owned(), pose, room: 1 }.run(&path, &mut Arena::from_map(&map))
}

impl Script {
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

fn play_them(of_room: impl Fn(usize) -> Vec<(Point, bool)>) {
    for (k, (name, text, orders)) in plays().into_iter().enumerate() {
        for (heading, flipped) in of_room(k) {
            let took = play(&text, &orders, heading, flipped);
            println!("{name} {heading:?} {flipped}: {took:?}");
            assert!(took.is_ok(), "{name}, {heading:?}, {flipped}: {took:?}");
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

/// What a room is there to forbid, in `rooms/*.cheat`: several tries, a blank line between two, and
/// what each is after `;`. None goes to its end.
#[test]
fn what_a_room_forbids_does_not_work() {
    let all: Vec<_> = positions().collect();
    for (k, (name, text, tries)) in with_a("cheat").into_iter().enumerate() {
        for (n, one) in tries.split("\n\n").enumerate() {
            let (what, orders) = one.split_once('\n').expect("what it is, then its orders");
            let (heading, flipped) = all[(3 * k + n) % 8];
            let took = play(&text, orders, heading, flipped);
            println!("{name}, {what}: {took:?}");
            assert!(took.is_err(), "{name}, {heading:?}, {flipped}: {what}, in {took:?} s");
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
        for at in
            places.filter(|&p| (0..2).all(|d| drawing.at((p.0 + d, p.1)) == '.' && drawing.at((p.0, p.1 + d)) == '.'))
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
