// SPDX-License-Identifier: GPL-3.0-or-later
//! Fights beside a rod: calling the lightning on who steps in the water has to be worth it.

use super::drawing::Drawing;
use super::levels::Stop;
use super::plays::Script;
use super::tests::{alone, pose_of, positions};
use super::*;
use crate::adventure::LEVELS;
use crate::arena::{Arena, Input};
use crate::structure::{Rect, rects_overlap};
use crate::tuning::{BOLT_WARNS, SHOT_LEVELS};

/// How one fights.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    /// The lightning when two of them or more will be in it; each with its color, once they are near.
    Calls,
    /// Each with its color.
    Fires,
    /// Red, whoever comes, and never missing.
    Red,
}

/// Half seconds, one after the other, in which who plays hits with plain fire: six out of ten.
const LANDS: [bool; 10] = [true, true, false, true, false, true, true, false, true, false];

/// How a fight went: how long it took, the hits, and how many the lightning broke.
#[derive(Clone, Copy, Debug)]
struct Fought {
    secs: f32,
    hits: u32,
    struck: usize,
}

/// The fights of the levels where there is a rod: their name, their drawing, their packs.
fn by_a_rod() -> Vec<&'static Stop> {
    let all = (1..=LEVELS).flat_map(|l| plan(l).stops);
    let mut all: Vec<&Stop> = all.filter(|s| !s.packs.is_empty() && s.drawn.contains('^')).collect();
    // `ROOM=heath,dyke` only tries those whose name starts so.
    let only = std::env::var("ROOM").unwrap_or_default();
    all.retain(|s| only.split(',').any(|o| s.name.starts_with(o)));
    all
}

/// Where one that comes to the ship is after so many cells: along the longer side first, then aslant.
fn ahead_of((x, y): (f32, f32), ship: (f32, f32), far: f32) -> (f32, f32) {
    let (dx, dy) = (ship.0 - x, ship.1 - y);
    let straight = (dx.abs() - dy.abs()).abs().min(far);
    let aslant = ((far - straight) / std::f32::consts::SQRT_2).min(dx.abs().min(dy.abs()));
    let (along_x, along_y) = if dx.abs() > dy.abs() { (straight, 0.0) } else { (0.0, straight) };
    (x + (along_x + aslant) * dx.signum(), y + (along_y + aslant) * dy.signum())
}

/// Fights from the way in, once these orders are done: none if it takes a minute.
fn fight(stop: &Stop, first: &str, (heading, flipped): (Point, bool), way: Way) -> Option<Fought> {
    let path = alone(stop.drawn, heading, flipped, stop.packs);
    let door = path.locks[0].door;
    let mut a = Arena::from_map(&Map { start: path.rooms[1].center, ..path.map.clone() });
    a.add_hull(20);
    (0..path.map.structures.len())
        .filter(|&i| path.map.structures[i].as_trigger().is_some() && !a.is_a_rod(i))
        .collect::<Vec<_>>()
        .into_iter()
        .for_each(|i| a.light(i));
    let (hull, pose) = (a.player().hull(), pose_of(&path, stop.drawn, heading, flipped));
    let start = a.tick();
    if !first.is_empty() {
        Script::of(first, pose).run(&path, &mut a).expect("what comes first");
    }
    let from = (a.player().x, a.player().y);
    let mut struck = 0;
    // Where each was a third of a second ago.
    let mut were: Vec<(usize, (f32, f32))> = Vec::new();
    let mut going: Vec<(usize, (f32, f32))> = Vec::new();
    let mut calling = None;
    while a.tick() - start < 180 * 60 {
        let (x, y) = (a.player().x, a.player().y);
        let alive: Vec<_> = a.structures().iter().enumerate().filter(|(_, s)| s.is_enemy() && !s.is_broken()).collect();
        if a.tick().is_multiple_of(60) {
            let was = |i: usize| were.iter().find(|w| w.0 == i).map(|w| w.1);
            let moved = alive.iter().filter_map(|(i, s)| {
                let (at, was) = (s.center(), was(*i)?);
                Some((*i, ((at.0 - was.0) / 60.0, (at.1 - was.1) / 60.0)))
            });
            going = moved.collect();
            were = alive.iter().map(|(i, s)| (*i, s.center())).collect();
        }
        let falls = a.rods().any(|r| r.1.is_some());
        if way == Way::Calls && !falls && calling.is_none() && a.tick().is_multiple_of(10) {
            // Where they will be as it falls, the time to call it as well.
            let ahead = BOLT_WARNS as f32 + 45.0;
            let soon = |i: usize, s: &crate::structure::Structure| -> Rect {
                let speed = going.iter().find(|g| g.0 == i).map_or(0.0, |g| g.1.0.hypot(g.1.1));
                let (cx, cy) = ahead_of(s.center(), (x, y), speed * ahead);
                ((cx - 5.0).max(0.0) as usize, (cy - 5.0).max(0.0) as usize, (cx + 5.0) as usize, (cy + 5.0) as usize)
            };
            let there: Vec<Rect> = alive.iter().map(|(i, s)| soon(*i, s)).collect();
            let feet = ((x - 4.0) as usize, (y - 4.0) as usize, (x + 4.0) as usize, (y + 4.0) as usize);
            calling = a.rods().map(|r| r.0).find(|&rod| {
                let live = a.would_be_live(rod);
                let hit = there.iter().filter(|&&t| live.iter().any(|&l| rects_overlap(l, t))).count();
                hit >= 2.min(alive.len()).max(1) && !live.iter().any(|&l| rects_overlap(l, feet))
            });
        }
        if falls {
            calling = None;
        }
        let far = |s: &crate::structure::Structure| (s.center().0 - x).hypot(s.center().1 - y);
        let nearest = alive.iter().min_by(|s, o| far(s.1).total_cmp(&far(o.1)));
        let at = |(tx, ty): (f32, f32)| (tx - x, ty - y);
        let (fire, aim) = match (calling, nearest) {
            (Some(rod), _) => ([true; 2], at(a.structures()[rod].center())),
            // Who lures them lets them come.
            (None, Some((_, s))) if way != Way::Calls || falls || alive.len() < 2 || far(s) < 110.0 => {
                let color = if way == Way::Red { Some(SHOT_LEVELS[2]) } else { s.color() };
                let hits = way == Way::Red || LANDS[(a.tick() / 90 % 10) as usize];
                ([color != Some(SHOT_LEVELS[2]), color != Some(SHOT_LEVELS[0])].map(|k| k && hits), at(s.center()))
            }
            _ => ([false; 2], (0.0, 0.0)),
        };
        let away = at(from);
        let move_dir = if away.0.hypot(away.1) > 12.0 { away } else { (0.0, 0.0) };
        let count = alive.len();
        let events = a.step(Input { fire, aim, move_dir, ..Input::default() });
        if events.bolts > 0 {
            let left = a.structures().iter().filter(|s| s.is_enemy() && !s.is_broken()).count();
            struck += count.saturating_sub(left);
        }
        if events.opened.contains(&door) {
            let secs = (a.tick() - start) as f32 / 180.0;
            return Some(Fought { secs, hits: hull - a.player().hull(), struck });
        }
    }
    None
}

/// `ROOM=` some of them, `FIRST=file` orders to begin with.
#[test]
#[ignore = "a tool, and long: how much better off one is by calling the lightning"]
fn lightning_is_worth_calling() {
    let first = std::env::var("FIRST").map(|f| std::fs::read_to_string(f).expect("orders")).unwrap_or_default();
    for stop in by_a_rod() {
        assert!(Drawing::read(stop.drawn).den.is_some());
        for way in [Way::Calls, Way::Fires, Way::Red] {
            let all: Vec<Option<Fought>> = positions()
                .step_by(5)
                .map(|p| fight(stop, if way == Way::Calls { &first } else { "" }, p, way))
                .collect();
            let mean = |of: fn(&Fought) -> f32| all.iter().flatten().map(of).sum::<f32>() / all.len() as f32;
            println!(
                "{} {way:?}: {:.1} s, {:.1} hits, {:.1} struck, lost {}",
                stop.name,
                mean(|f| f.secs),
                mean(|f| f.hits as f32),
                mean(|f| f.struck as f32),
                all.iter().filter(|f| f.is_none()).count()
            );
        }
    }
}
