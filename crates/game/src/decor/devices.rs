// SPDX-License-Identifier: GPL-3.0-or-later
//! What works in the rooms: gauges, the doors they hold, small vanes.

use super::Theme;
use super::things::{DARK, wave, waves_of};
use crate::colors::{palette, shot_color};
use crate::hud::PLAYER;
use crate::shapes::{Part, Shape, stroke};
use sim::arena::{ARROW, Gusts, Vane};
use sim::structure::Structure;
use sim::tuning::{GAUGE_FALLS, GAUGE_MARK, GAUGE_SHUTS, VANE_LANE};

/// What creaks, and the way of the gust to come.
pub(super) const WARNS: [u8; 3] = [255, 245, 170];

/// A gauge: a glass that fills up, whichever way its room is turned, and the mark its door
/// opens from.
pub(super) fn gauge(s: &Structure, parts: &mut Vec<Part>) {
    const EDGE: f32 = 3.0;
    let Some(trigger) = s.as_trigger() else { return };
    let (x0, y0, x1, y1) = s.bounds();
    let (x0, y0, x1, y1) = (x0 as f32 + EDGE, y0 as f32 + EDGE, x1 as f32 - EDGE, y1 as f32 - EDGE);
    let hue = shot_color(trigger.color);
    let bar = |top: f32, bottom: f32, color| Part {
        shape: Shape::Fan(vec![(x0, top), (x1, top), (x1, bottom), (x0, bottom)]),
        color,
    };
    let at = |level: f32| y1 - level * (y1 - y0);
    parts.push(bar(y0, y1, DARK));
    if s.charge() > 0.01 {
        let top = at(s.charge());
        parts.push(bar(top, y1, [hue[0], hue[1], hue[2], 210]));
        parts.push(bar(top, (top + 1.2).min(y1), PLAYER));
    }
    // The sign of its wave, then its mark: two teeth, and a line between them.
    let ((x, y), half) = (s.center(), 0.2 * (x1 - x0));
    wave((x - half, y + 6.0), (x + half, y + 6.0), waves_of(trigger.color), 0.5 * half, 0.5, PLAYER, 0.0, parts);
    let mark = at(GAUGE_MARK);
    for (side, way) in [(x0 - EDGE, 1.0), (x1 + EDGE, -1.0)] {
        let corners = vec![(side, mark - 3.4), (side + way * 6.0, mark), (side, mark + 3.4)];
        parts.push(Part { shape: Shape::Fan(corners), color: PLAYER });
    }
    for k in 0..4 {
        let from = x0 + 4.5 + 4.2 * k as f32;
        parts.push(stroke((from, mark), (from + 2.2, mark), 0.4, PLAYER));
    }
}

/// The two leaves of a door that only a gauge holds: folded while there is time, they come
/// back over its last second.
pub(super) fn about_to_shut(s: &Structure, theme: Theme, left: f32, parts: &mut Vec<Part>) {
    let (x0, y0, x1, y1) = s.bounds();
    let (x0, y0, x1, y1) = (x0 as f32, y0 as f32, x1 as f32, y1 as f32);
    let upright = x1 - x0 <= y1 - y0;
    let out = folded(left) * (x1 - x0).max(y1 - y0);
    let edge = theme.edge(palette()).map(|c| c as u8);
    for (from, to) in [(0.0, out), (1.0, -out)] {
        let (a, b) = if upright {
            let y = y0 + from * (y1 - y0);
            (((x0 + x1) / 2.0, y), ((x0 + x1) / 2.0, y + to))
        } else {
            let x = x0 + from * (x1 - x0);
            ((x, (y0 + y1) / 2.0), (x + to, (y0 + y1) / 2.0))
        };
        parts.push(stroke(a, b, 3.4, [edge[0], edge[1], edge[2], 255]));
        parts.push(stroke(a, b, 2.2, [29, 36, 48, 255]));
    }
}

/// The mast of a small vane, and its arrow; as it creaks, it shakes, and the way of its
/// gust shows.
pub(super) fn vane(v: Vane, does: Gusts, theme: Theme, tick: u64, parts: &mut Vec<Part>) {
    let creaks = does == Gusts::Creaks;
    let shakes = if creaks { 0.05 * (tick as f32 * 0.9).sin() } else { 0.0 };
    let (sin, cos) = (v.angle + shakes).sin_cos();
    let on = |ahead: f32, aside: f32| (v.at.0 + ahead * cos - aside * sin, v.at.1 + ahead * sin + aside * cos);
    if creaks {
        for side in [-VANE_LANE, VANE_LANE] {
            for k in 0..14 {
                let from = 14.0 + 9.0 * k as f32;
                parts.push(stroke(on(from, side), on(from + 4.5, side), 0.5, [WARNS[0], WARNS[1], WARNS[2], 150]));
            }
        }
    }
    let [r, g, b] = theme.edge(palette()).map(|c| c as u8);
    for (half, color) in [(2.4, DARK), (1.5, [r, g, b, 255])] {
        parts.push(stroke(on(-9.0, 0.0), on(ARROW - 8.0, 0.0), half, color));
    }
    let head = |out: f32| {
        Shape::Fan(vec![
            on(ARROW + out, 0.0),
            on(ARROW - 14.0 - out, 8.0 + out),
            on(ARROW - 11.0, 0.0),
            on(ARROW - 14.0 - out, -8.0 - out),
        ])
    };
    parts.push(Part { shape: head(1.2), color: DARK });
    parts.push(Part { shape: head(0.0), color: if creaks { [WARNS[0], WARNS[1], WARNS[2], 255] } else { PLAYER } });
    for (radius, color) in [(5.2, DARK), (4.2, [r, g, b, 255]), (1.8, DARK)] {
        parts.push(Part { shape: Shape::Disc(v.at, radius), color });
    }
}

/// How much of a doorway each of its leaves covers, `left` being how long a gauge still
/// holds it, from 1 (full) to 0.
fn folded(left: f32) -> f32 {
    const LAST_SECOND: f32 = 180.0 * GAUGE_FALLS / (1.0 - GAUGE_SHUTS);
    let shuts = (1.0 - left / LAST_SECOND).max(0.0);
    0.08 + 0.3 * shuts * shuts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_door_looks_open_until_its_last_second() {
        let opens = (GAUGE_MARK - GAUGE_SHUTS) / (1.0 - GAUGE_SHUTS);
        // The ship is 8 cells wide, a doorway 24.
        assert!((1.0 - 2.0 * folded(opens)) * 24.0 > 12.0, "as it opens");
        assert_eq!(folded(1.0), folded(0.3));
        assert!(folded(0.0) > 0.35, "nearly shut");
    }
}
