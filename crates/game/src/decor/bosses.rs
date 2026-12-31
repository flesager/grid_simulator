// SPDX-License-Identifier: GPL-3.0-or-later
//! What is only drawn of a boss, that neither the waves nor the player meet: a file for each.

mod ankou;
mod arachne;
mod birdcage;
mod charybdis;
mod city;
mod fair;
mod garden;
mod geyser;
mod hidebehind;
mod kelpie;
mod kite;
mod north;
mod organ;
mod silence;
mod storm;
mod wood;

use crate::shapes::{Part, Point, stroke};
use sim::arena::Arena;

/// What goes over the boss of the map, asleep or not, first part first.
pub fn with_the_boss(arena: &Arena) -> Vec<Part> {
    match arena.boss().map(|b| b.kind().name()) {
        Some("THE BIRDCAGE") => birdcage::wires(arena),
        Some("THE KITE AND ITS REEL") => kite::line(arena),
        Some("THE HIDEBEHIND") => hidebehind::masts(arena),
        Some("THE ANKOU") => ankou::scythe_and_lantern(arena),
        Some("THE GEYSER") => geyser::face_and_jets(arena),
        Some("THE ORGAN") => organ::fronts(arena),
        Some("THE RAT KING") => north::yarn(arena),
        Some("THE MAGNETIC MOUNTAIN") => north::filings(arena),
        Some("THE HERMIT CRAB") => north::slabs(arena),
        Some("THE SNOWMAN") => north::heaps(arena),
        Some("THE ANT LION") => city::mound(arena),
        Some("THE SCORPION") => city::stinger(arena),
        Some("THE SIMOOM") => city::gust(arena),
        Some("THE GLASSBLOWER") => city::bells(arena),
        Some("THE DUNG BEETLE") => city::ball(arena),
        _ => storm::over(arena)
            .into_iter()
            .chain(fair::over(arena))
            .chain(wood::over(arena))
            .chain(garden::over(arena))
            .chain(silence::over(arena))
            .collect(),
    }
}

/// Under the boss, but over the night, for who lives in the wood.
pub(super) fn beneath_the_boss(arena: &Arena) -> Vec<Part> {
    wood::beneath(arena)
}

/// What is on the ground of its room.
pub(super) fn under_the_boss(arena: &Arena) -> Vec<Part> {
    match arena.boss().map(|b| b.kind().name()) {
        Some("THE KELPIE") => {
            [kelpie::pools(arena), kelpie::prints(arena), edges(arena)].into_iter().flatten().collect()
        }
        Some("THE KITE AND ITS REEL") => kite::jetty(arena),
        Some("THE ANKOU") => ankou::ruts(arena),
        Some("ARACHNE") => arachne::net(arena),
        Some("CHARYBDIS") => charybdis::water(arena),
        Some("THE HIDEBEHIND") => hidebehind::ripples(arena).into_iter().chain(edges(arena)).collect(),
        Some("SKOLL AND HATI") => north::hole(arena, 0..2, 27.0).into_iter().chain(edges(arena)).collect(),
        Some("THE MIRAGE") => city::sand_and_shade(arena),
        Some("THE SCORPION") => edges(arena).into_iter().chain(city::heap_round_the_sting(arena)).collect(),
        Some("THE SIMOOM") => edges(arena).into_iter().chain(city::whirl_of_sand(arena)).collect(),
        Some("THE GLASS TEAR") => edges(arena).into_iter().chain(city::glass_tails(arena)).collect(),
        Some("THE GIANT WITHOUT A HEART") => north::hole(arena, 0..1, 56.0),
        Some("THE FOX OF THE NORTHERN LIGHTS") => north::curtain(arena).into_iter().chain(edges(arena)).collect(),
        _ => [edges(arena), storm::under(arena), fair::under(arena), garden::under(arena), silence::under(arena)]
            .into_iter()
            .flatten()
            .collect(),
    }
}

/// The color of the way of what is about to run.
const WAY: [u8; 4] = [255, 236, 150, 110];

/// The way of what is about to run through the room, or does: a line, and how far on each side
/// of it one is hit.
struct Way {
    from: Point,
    to: (f32, f32),
    long: f32,
    half: f32,
    ran: f32,
}

impl Way {
    fn of(arena: &Arena, ((x0, y0), (x1, y1), half): (Point, Point, f32)) -> Option<Self> {
        let long = (x1 - x0).hypot(y1 - y0);
        let to = ((x1 - x0) / long, (y1 - y0) / long);
        (long > 4.0).then(|| Self { from: (x0, y0), to, long, half, ran: arena.tick() as f32 * 1.5 })
    }

    /// A point so far along it, so far aside.
    fn on(&self, along: f32, aside: f32) -> Point {
        let (ux, uy) = self.to;
        (self.from.0 + along * ux - aside * uy, self.from.1 + along * uy + aside * ux)
    }

    /// Marks that far apart along it, that go the way it does.
    fn marks(&self, apart: f32) -> impl Iterator<Item = f32> + use<> {
        let (long, ran) = (self.long, self.ran % apart);
        (0..(long / apart) as usize + 1).map(move |k| k as f32 * apart + ran).filter(move |&at| at < long)
    }
}

/// A point told from one whose front is that way, as things are drawn: front downward.
fn on(at: Point, front: f32, (x, y): Point) -> Point {
    let (sin, cos) = (front - std::f32::consts::FRAC_PI_2).sin_cos();
    (at.0 + x * cos - y * sin, at.1 + x * sin + y * cos)
}

/// The edges of the way of what is about to run, past its end by as much as it is wide.
fn edges(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    arena.all_runs().into_iter().filter_map(|run| Way::of(arena, run)).for_each(|way| edge(&way, &mut parts));
    parts
}

fn edge(way: &Way, parts: &mut Vec<Part>) {
    for at in way.marks(20.0) {
        for side in [-way.half, way.half] {
            parts.push(stroke(way.on(at, side), way.on(at + 9.0, side), 0.6, WAY));
        }
    }
    // Round its end.
    let around = |k: usize| {
        let (sin, cos) = ((k as f32 / 10.0 - 0.5) * std::f32::consts::PI).sin_cos();
        way.on(way.long + way.half * cos, way.half * sin)
    };
    parts.extend((0..10).step_by(2).map(|k| stroke(around(k), around(k + 1), 0.6, WAY)));
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::adventure::Adventure;

    #[test]
    fn a_cage_has_wires_and_a_bell_none() {
        let drawn = |level| with_the_boss(Adventure::new(1, level).arena()).len();
        assert!(drawn(21) > 40, "the name of a boss changed: {}", drawn(21));
        assert!(under_the_boss(Adventure::new(1, 22).arena()).len() > 100, "the pools");
        assert_eq!(drawn(1), 0);
    }
}
