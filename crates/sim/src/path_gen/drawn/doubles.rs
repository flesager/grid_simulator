// SPDX-License-Identifier: GPL-3.0-or-later
//! Fights by the lamps of the fair: leading them after the late one has to be worth it, and the
//! late one must not win them by itself.

use super::drawing::Drawing;
use super::tests::{alone, positions};
use super::*;
use crate::arena::{Arena, Input, Pack};
use crate::tuning::SHOT_LEVELS;

/// How one fights: each with its color, from where one came in; or from two places by turns, a few
/// seconds in each.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Way {
    Stays,
    Leads,
}

/// Half seconds, one after the other, in which who plays hits: six out of ten.
const LANDS: [bool; 10] = [true, true, false, true, false, true, true, false, true, false];
/// How long one stays at each end, in ticks.
const STAYS: u64 = 430;

/// How long it took, and the hits: none if it takes a minute and a half.
fn fight(text: &str, packs: &[Pack], (heading, flipped): (Point, bool), way: Way, lamps: bool) -> Option<(f32, u32)> {
    let path = alone(text, heading, flipped, packs);
    let (door, room) = (path.locks[0].door, path.rooms[1].bounds);
    let mut map = Map { start: path.rooms[1].center, ..path.map.clone() };
    if !lamps {
        map.fairs.clear();
    }
    let mut a = Arena::from_map(&map);
    a.add_hull(20);
    let triggers = (0..map.structures.len()).filter(|&i| map.structures[i].as_trigger().is_some());
    triggers.for_each(|i| a.light(i));
    let hull = a.player().hull();
    let (w, h) = ((room.2 - room.0) as f32, (room.3 - room.1) as f32);
    let ends = [0.28, 0.72].map(|share| {
        let along = if w > h { (share, 0.5) } else { (0.5, share) };
        (room.0 as f32 + along.0 * w, room.1 as f32 + along.1 * h)
    });
    for t in 0..180 * 90u64 {
        let (x, y) = (a.player().x, a.player().y);
        let alive = a.structures().iter().filter(|s| s.is_enemy() && !s.is_broken());
        let far = |s: &&crate::structure::Structure| (s.center().0 - x).hypot(s.center().1 - y);
        let nearest = alive.min_by(|s, o| far(s).total_cmp(&far(o)));
        let hits = LANDS[(t / 90 % 10) as usize];
        let (fire, aim) = nearest.map_or(([false; 2], (0.0, 0.0)), |s| {
            let c = s.color();
            let fire = [c != Some(SHOT_LEVELS[2]), c != Some(SHOT_LEVELS[0])].map(|k| k && hits);
            (fire, (s.center().0 - x, s.center().1 - y))
        });
        let to = if way == Way::Leads { ends[(t / STAYS % 2) as usize] } else { map.start };
        let off = (to.0 - x, to.1 - y);
        let move_dir = if off.0.hypot(off.1) > 12.0 { off } else { (0.0, 0.0) };
        if a.step(Input { fire, aim, move_dir, ..Input::default() }).opened.contains(&door) {
            return Some((t as f32 / 180.0, hull - a.player().hull()));
        }
    }
    None
}

/// `ROOM=` one of them, or `dodgem_floor`.
#[test]
#[ignore = "a tool, and long: what the late one is worth in a fight"]
fn who_leads_them_is_better_off() {
    let names = std::env::var("ROOM").unwrap_or("dodgem_floor".into());
    for name in names.split(',') {
        let text =
            std::fs::read_to_string(format!("{}/src/path_gen/rooms/{name}.txt", env!("CARGO_MANIFEST_DIR"))).unwrap();
        assert!(Drawing::read(&text).den.is_some());
        for (what, packs) in [
            ("trio, blue, trio", [Pack::Trio, Pack::Same(15.0), Pack::Trio]),
            ("trio, eggs, trio", [Pack::Trio, Pack::Eggs, Pack::Trio]),
        ] {
            for way in [Way::Stays, Way::Leads] {
                for lamps in [false, true] {
                    let all: Vec<_> = positions().step_by(3).map(|p| fight(&text, &packs, p, way, lamps)).collect();
                    let mean = |of: fn(&(f32, u32)) -> f32| {
                        all.iter().flatten().map(of).sum::<f32>() / all.iter().flatten().count().max(1) as f32
                    };
                    println!(
                        "F {name}, {what}, {way:?}, lamps {lamps}: {:.1} s, {:.1} hits, lost {}",
                        mean(|f| f.0),
                        mean(|f| f.1 as f32),
                        all.iter().filter(|f| f.is_none()).count()
                    );
                }
            }
        }
    }
}
