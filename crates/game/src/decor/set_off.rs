// SPDX-License-Identifier: GPL-3.0-or-later
//! A trigger that was just set off: rings run out of it, and a wave of its color goes
//! over the rock to the door that waited for it. One sees that it worked, and where.

use super::things::{wave, waves_of};
use crate::colors::shot_color;
use crate::shapes::{Part, Point, Shape, arc};
use sim::arena::Arena;
use sim::structure::Trigger;
use std::f32::consts::TAU;

/// How long it shows, in ticks (1.6 s), and the share of it the wave travels.
const SHOWS: u64 = 288;
const TRAVELS: f32 = 0.6;
/// How far the rings run, and how long the wave that travels is, in cells.
const RINGS: f32 = 60.0;
const LONG: f32 = 46.0;
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// All of it, first part first.
pub fn set_off(arena: &Arena) -> Vec<Part> {
    let mut parts = Vec::new();
    for (i, age) in arena.set_off_since(SHOWS) {
        let s = &arena.structures()[i];
        // A gong is its own door.
        let Some(trigger) = s.as_trigger().filter(|_| !arena.is_a_rod(i)) else { continue };
        let along = age as f32 / SHOWS as f32;
        let (from, color) = (s.center(), shot_color(trigger.color));
        rings(from, along / 0.5, color, &mut parts);
        for door in arena.structures().iter().filter(|d| d.door_lock() == Some(trigger.lock)) {
            let gone = (along / TRAVELS).min(1.0);
            comet(from, door.center(), gone * gone * (3.0 - 2.0 * gone), trigger.color, &mut parts);
            rings(door.center(), (along - TRAVELS) / (1.0 - TRAVELS), color, &mut parts);
        }
    }
    parts
}

/// The triggers whose wave is not at their door yet.
pub(super) fn on_its_way(arena: &Arena) -> impl Iterator<Item = Trigger> + '_ {
    let travels = (TRAVELS * SHOWS as f32) as u64;
    arena.set_off_since(travels).filter_map(|(i, _)| arena.structures()[i].as_trigger())
}

/// Two rings that run out of there, from 0 to 1.
fn rings(at: Point, along: f32, [r, g, b, _]: [u8; 4], parts: &mut Vec<Part>) {
    for late in [0.0, 0.25] {
        let gone = (along - late) / (1.0 - late);
        if (0.0..1.0).contains(&gone) {
            let light = |share: f32| (255.0 * share * (1.0 - gone)) as u8;
            let radius = 12.0 + RINGS * gone.sqrt();
            arc(at, radius, (0.0, TAU), 1.8, [r, g, b, light(0.6)], parts);
            arc(at, radius, (0.0, TAU), 0.6, [255, 255, 255, light(1.0)], parts);
        }
    }
}

/// A piece of wave on its way from one point to another, so far along.
fn comet(from: Point, to: Point, gone: f32, wavelength: f32, parts: &mut Vec<Part>) {
    let far = (to.0 - from.0).hypot(to.1 - from.1);
    if gone >= 1.0 || far < 1.0 {
        return;
    }
    let on = |d: f32| (from.0 + (to.0 - from.0) * d / far, from.1 + (to.1 - from.1) * d / far);
    let head = far * gone;
    let (tail, hue) = (on((head - LONG).max(0.0)), shot_color(wavelength));
    let head = on(head);
    let waves = 1.0 + waves_of(wavelength);
    wave(tail, head, waves, 3.0, 2.0, [hue[0], hue[1], hue[2], 120], 0.0, parts);
    wave(tail, head, waves, 3.0, 0.8, WHITE, 0.0, parts);
    parts.push(Part { shape: Shape::Disc(head, 3.4), color: hue });
    parts.push(Part { shape: Shape::Disc(head, 2.0), color: WHITE });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::arena::Input;
    use sim::structure::Structure;
    use sim::tuning::SHOT_LEVELS;

    #[test]
    fn a_wave_goes_from_the_trigger_to_its_door_then_nothing_is_left() {
        let trigger = Structure::trigger((130, 138, 154, 162), SHOT_LEVELS[0], 0);
        let mut a = Arena::with_layout((92.0, 150.0), &[trigger, Structure::door((300, 100, 306, 124), 0)]);
        assert!(set_off(&a).is_empty());
        let fire = Input { fire: [true, false], aim: (1.0, 0.0), ..Input::default() };
        assert!((0..720).any(|_| !a.step(fire).triggered.is_empty()), "it goes on");
        let head = |a: &Arena| {
            let discs = set_off(a).into_iter().filter_map(|p| match p.shape {
                Shape::Disc((x, _), _) => Some(x),
                Shape::Fan(_) => None,
            });
            discs.fold(0.0, f32::max)
        };
        let mut heads = Vec::new();
        for _ in 0..4 {
            (0..40).for_each(|_| drop(a.step(Input::default())));
            heads.push(head(&a));
        }
        assert!(heads.is_sorted() && heads[0] > 142.0 && heads[3] > 280.0, "{heads:?}");
        (0..SHOWS).for_each(|_| drop(a.step(Input::default())));
        assert!(set_off(&a).is_empty());
    }
}
