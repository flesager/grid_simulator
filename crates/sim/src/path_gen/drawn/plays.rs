// SPDX-License-Identifier: GPL-3.0-or-later
//! Puzzles of several steps, played from the way in to the last button as their `rooms/*.play`
//! tells: a `fire` line only says that a button can be set off, not that a room can be solved.
//!
//! An order a line: `fly COL ROW`; `hold COLOR at COL ROW for SECONDS`, `tap COLOR at COL ROW`
//! for a moment, `... till LOCK` to stop as that lock is on; `wait SECONDS`; `on LOCK`: that lock must be on by now.

use super::drawing::Drawing;
use super::tests::{alone, pose_of, positions};
use super::*;
use crate::arena::{Arena, Input};
use crate::tuning::SHOT_LEVELS;

/// The rooms that have a play: their name, their drawing, their play.
fn plays() -> Vec<(String, String, String)> {
    let rooms = concat!(env!("CARGO_MANIFEST_DIR"), "/src/path_gen/rooms");
    let files = std::fs::read_dir(rooms).expect("the rooms").map(|f| f.expect("a room").path());
    let read = |path: std::path::PathBuf| {
        let text = |p: &std::path::Path| std::fs::read_to_string(p).expect("a text");
        let name = path.file_stem().expect("a name").to_string_lossy().into_owned();
        (name, text(&path.with_extension("txt")), text(&path))
    };
    let mut all: Vec<_> = files.filter(|p| p.extension().is_some_and(|e| e == "play")).map(read).collect();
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

struct Player {
    arena: Arena,
    ticks: u32,
}

impl Player {
    fn place(&self) -> (f32, f32) {
        (self.arena.player().x, self.arena.player().y)
    }

    /// Stays there, or flies there, firing.
    fn act(&mut self, to: (f32, f32), fire: [bool; 2], at: Option<(f32, f32)>) {
        let (x, y) = self.place();
        let far = (to.0 - x).hypot(to.1 - y);
        let move_dir = if far > 3.0 { (to.0 - x, to.1 - y) } else { (0.0, 0.0) };
        let aim = at.map_or((0.0, 0.0), |(ax, ay)| (ax - x, ay - y));
        self.arena.step(Input { move_dir, fire, aim, ..Input::default() });
        self.ticks += 1;
    }
}

/// Plays a room in one position: how long it took, or the order that failed.
fn play(text: &str, orders: &str, heading: Point, flipped: bool) -> Result<f32, String> {
    // Who lives there would only be in the way.
    let packs: &[Pack] = &[];
    let path = alone(text, heading, flipped, packs);
    let pose = pose_of(&path, text, heading, flipped);
    let map = Map { start: path.rooms[1].center, dens: Vec::new(), ..path.map.clone() };
    let mut p = Player { arena: Arena::from_map(&map), ticks: 0 };
    for order in orders.lines().filter(|l| !l.is_empty()) {
        let words: Vec<&str> = order.split_whitespace().collect();
        let number = |k: usize| words[k].parse::<f32>().unwrap_or_else(|_| panic!("a number in: {order}"));
        let place = |k: usize| pose.middle((number(k) as i64, number(k + 1) as i64));
        let done = match words[0] {
            "fly" => {
                let to = place(1);
                (0..180 * 12).any(|_| {
                    p.act(to, [false; 2], None);
                    (to.0 - p.place().0).hypot(to.1 - p.place().1) < 3.5
                })
            }
            "hold" | "tap" => {
                let (from, ticks) = (p.place(), if words[0] == "tap" { 10 } else { (180.0 * number(6)) as u32 });
                // Until a lock is on, if it says so.
                let till = words.get(8).map(|_| LOCKS + number(8) as usize);
                for _ in 0..ticks {
                    if till.is_some_and(|l| p.arena.lock(l).all(|(_, on)| on)) {
                        break;
                    }
                    p.act(from, cannons(words[1]), Some(place(3)));
                }
                true
            }
            "wait" => {
                let from = p.place();
                (0..(180.0 * number(1)) as u32).for_each(|_| p.act(from, [false; 2], None));
                true
            }
            "on" => p.arena.lock(LOCKS + number(1) as usize).all(|(_, on)| on),
            _ => panic!("an order unknown: {order}"),
        };
        if !done {
            return Err(format!("{order}, after {} s", p.ticks / 180));
        }
    }
    Ok(p.ticks as f32 / 180.0)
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
