// SPDX-License-Identifier: GPL-3.0-or-later
//! Vats, that mix: with both columns at their marks, and nothing poured for a moment, its
//! doors open. Too full, it spills all it holds, all around: blue, red, or green if it
//! holds enough of both. That is how one undoes a mistake, and lights what is behind it,
//! once its doors are open too.

use super::{Arena, Events};
use crate::Burst;
use crate::footprint::Side;
use crate::structure::{Columns, outward};
use crate::tuning::{
    BURST_AMPLITUDE, BURST_CYCLES, EXCHANGER_APERTURE, EXCHANGER_GAIN, SHOT_LEVELS, VAT_CLOSE, VAT_MIXED, VAT_SETTLES,
    VAT_SPILLS,
};
use crate::weapon::shot_strength;

/// A vat of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vat {
    /// What drinks, by number.
    pub body: usize,
    /// How much blue and how much red it waits for, as shares of what makes it spill;
    /// none: it only spills.
    pub marks: Option<Columns>,
    /// The lock it keeps shut until then.
    pub lock: usize,
}

/// How far out of a side the source of what is spilled is, in cells.
const OUT: f32 = 5.0;

impl Arena {
    /// The vats: where each is, by the number of its body, and its marks.
    pub fn vats(&self) -> &[Vat] {
        &self.vats
    }

    /// The color of each column of a vat, and whether it is right.
    pub(super) fn right_columns(&self, k: usize) -> [(f32, bool); 2] {
        let Vat { body, marks, .. } = self.vats[k];
        let s = &self.structures[body];
        let (columns, marks) = (s.columns().unwrap_or_default(), marks.unwrap_or_default());
        [0, 1].map(|c| (SHOT_LEVELS[2 * c], s.is_on() || (columns[c] - marks[c]).abs() <= VAT_CLOSE))
    }

    pub(super) fn run_vats(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.vats.len() {
            let Vat { body, marks, lock } = self.vats[k];
            let Some(columns) = self.structures[body].columns() else { continue };
            let is_done = self.structures[body].is_on();
            if columns.iter().any(|&c| c >= 1.0) {
                self.structures[body].empty_for(VAT_SPILLS);
                self.spill(body, columns);
                events.spilled.push(body);
            } else if !is_done
                && marks.is_some_and(|m| is_close(columns, m))
                && self.structures[body].quiet_for() >= VAT_SETTLES
            {
                self.structures[body].is_right(tick);
                self.open_doors(lock, events);
            }
        }
    }

    /// Sends what a vat held out of each of its sides that are open.
    fn spill(&mut self, body: usize, [blue, red]: Columns) {
        let color = match blue.min(red) >= VAT_MIXED * blue.max(red) {
            true => SHOT_LEVELS[1],
            false if blue > red => SHOT_LEVELS[0],
            false => SHOT_LEVELS[2],
        };
        for side in [Side::Left, Side::Right, Side::Top, Side::Bottom] {
            self.throw_out_of(body, side, color, EXCHANGER_GAIN);
        }
    }

    /// Sends a wave out of a side of a structure, so many times as strong as a cannon's, unless
    /// something stands there.
    pub(super) fn throw_out_of(&mut self, body: usize, side: Side, color: f32, gain: f32) {
        let (x0, y0, x1, y1) = self.structures[body].bounds();
        let (x, y) = self.structures[body].center();
        let (ux, uy) = outward(side);
        let (deep, wide) = if ux != 0.0 { (x1 - x0, y1 - y0) } else { (y1 - y0, x1 - x0) };
        let far = deep as f32 / 2.0 + OUT;
        let (sx, sy) = (x + far * ux, y + far * uy);
        if !self.is_open(sx, sy) {
            return;
        }
        let aperture = EXCHANGER_APERTURE * wide as f32 / 2.0;
        let beam = Burst::beam(sx as usize, sy as usize, color, (ux, uy), aperture);
        let amplitude = BURST_AMPLITUDE * gain * shot_strength(color);
        self.medium.emit(Burst { amplitude, cycles: BURST_CYCLES, ..beam });
    }
}

/// Whether both columns are close enough to their marks.
pub fn is_close(columns: Columns, marks: Columns) -> bool {
    columns.iter().zip(marks).all(|(c, m)| (c - m).abs() <= VAT_CLOSE)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;

    /// A vat ahead of the ship, a trigger of each color on its other side, a door.
    fn arena(marks: Option<Columns>) -> Arena {
        let mut all = vec![Structure::vat((200, 130, 236, 172)), Structure::door((20, 20, 26, 44), 5)];
        for (k, y) in [96, 138, 180].into_iter().enumerate() {
            all.push(Structure::trigger((300, y, 324, y + 24), SHOT_LEVELS[k], 10 + k));
        }
        // What the ship fires does not go round it.
        all.push(Structure::scenery((206, 0, 230, 130)));
        all.push(Structure::scenery((206, 172, 230, 300)));
        let marks = marks.or(Some([2.0, 2.0]));
        let mut map = Map::one_screen((130.0, 151.0), all);
        map.vats = vec![Vat { body: 0, marks, lock: 5 }];
        Arena::from_map(&map)
    }

    fn columns(a: &Arena) -> Columns {
        a.structures()[0].columns().unwrap()
    }

    /// One short press, and what it brings.
    fn press(a: &mut Arena, fire: [bool; 2]) -> Columns {
        let before = columns(a);
        a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() });
        (0..400).for_each(|_| drop(a.step(Input::default())));
        let now = columns(a);
        [now[0] - before[0], now[1] - before[1]]
    }

    #[test]
    fn each_color_goes_to_its_column() {
        let mut a = arena(None);
        let (blue, red) = (press(&mut a, [true, false]), press(&mut a, [false, true]));
        println!("a press: blue {blue:?}, red {red:?}");
        assert!(blue[0] > 0.05 && blue[1] < 0.1 * blue[0], "{blue:?}");
        assert!(red[1] > 0.05 && red[0] < 0.1 * red[1], "{red:?}");
        let both = press(&mut a, [true, true]);
        println!("both: {both:?}");
        assert!(both[0] > 0.05 && both[1] > 0.05, "{both:?}");
        let kept = columns(&a);
        (0..1000).for_each(|_| drop(a.step(Input::default())));
        // An echo or two, no more.
        assert!((0..2).all(|k| (columns(&a)[k] - kept[k]).abs() < 0.001), "it does not leak");
    }

    #[test]
    fn at_its_marks_its_door_opens_a_moment_later() {
        let mut a = arena(Some([0.3, 0.6]));
        a.structures[0].pour([0.3, 0.45]);
        assert!((0..400).all(|_| a.step(Input::default()).opened.is_empty()), "not enough red");
        a.structures[0].pour([0.36, 0.55]);
        let opened = (0..400).find(|_| a.step(Input::default()).opened == [1]);
        assert!(opened.is_some_and(|t| t < 5), "nothing was poured for long: {opened:?}");
        // It still drinks, and spills: what is behind it may wait for that.
        assert!(press(&mut a, [true, true])[0] > 0.05 && a.structures()[1].is_open());
    }

    #[test]
    fn too_full_it_spills_what_it_holds() {
        for (columns, expected) in [([1.1, 0.1], 0), ([0.7, 1.05], 1), ([0.2, 1.1], 2)] {
            let mut a = arena(Some([0.3, 0.6]));
            a.structures[0].pour(columns);
            assert_eq!(a.step(Input::default()).spilled, [0]);
            assert_eq!(super::tests::columns(&a), [0.0, 0.0], "empty again");
            let on: Vec<usize> = (0..600).flat_map(|_| a.step(Input::default()).triggered).collect();
            assert_eq!(on, [2 + expected], "{columns:?}");
        }
    }
}
