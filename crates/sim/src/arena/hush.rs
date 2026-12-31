// SPDX-License-Identifier: GPL-3.0-or-later
//! Hushes: what is left of the Silence where it lay. One stops nobody, and swallows a voice that is alone.
//! But it never learned what to do with an answer: what has swallowed one voice lets the *other* one by, for
//! two seconds, and for as long as that one goes on. The small voice is all that is shorter than green, the
//! big one all that is longer.

use super::Arena;
use super::medium::{Medium, ringed};
use crate::structure::{Rect, holds};
use crate::tuning::{
    HUSH_DEAF, HUSH_EAR, HUSH_ECHO, HUSH_EDGE, HUSH_HEARS, HUSH_STAYS, HUSH_SWALLOWS, HUSH_TAKES, HUSH_WORD,
};

/// One of the two voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Small,
    Big,
}

impl Voice {
    fn other(self) -> Self {
        if self == Voice::Small { Voice::Big } else { Voice::Small }
    }

    fn of(color: f32) -> Option<Self> {
        // What is between the two is no voice: it is both.
        match color {
            c if c < 25.5 => Some(Voice::Small),
            c if c >= 56.0 => Some(Voice::Big),
            _ => None,
        }
    }
}

/// A patch of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hush {
    /// Its room, without the walls.
    pub room: Rect,
    pub at: Rect,
    /// Whether it hears whoever sings in its room, from wherever: a part of the dark that fills one.
    pub is_the_dark: bool,
}

/// One, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HushLook {
    pub at: Rect,
    pub is_the_dark: bool,
    /// Whom it lets by, and how much of its two seconds is left, from 1 to 0: whole as long as that one goes on.
    pub open: Option<(Voice, f32)>,
}

/// One, in the arena.
#[derive(Clone, Debug)]
pub(super) struct Hushed {
    hush: Hush,
    open: Option<Voice>,
    /// Whether it drew back: nothing is swallowed there.
    is_gone: bool,
    until: u64,
    /// The last tick the answer was heard.
    said: Option<u64>,
    /// How loud the answer was at its loudest: what is far under that is its echo, and no word.
    loud: f32,
    /// What each piece of its edge heard lately: how high, squared; the same, times the color.
    ears: Vec<(Rect, f32, f32)>,
    /// For how many ticks each voice has been alone.
    alone: [u64; 2],
}

/// How much of what an ear heard is left a tick later.
const KEPT: f32 = 0.96;
/// Lower than that, squared and summed, it is still.
const STILL: f32 = 1e-5;
/// How long an answer may be silent and go on: between two shots of the slower cannon.
const PAUSE: u64 = 30;

impl Hushed {
    pub(super) fn new(hush: Hush) -> Self {
        let (x0, y0, x1, y1) = hush.at;
        let down = (y0..y1).step_by(HUSH_EAR).flat_map(|y| {
            let end = (y + HUSH_EAR).min(y1);
            [(x0.saturating_sub(1), y, x0, end), (x1, y, x1 + 1, end)]
        });
        let across = (x0..x1).step_by(HUSH_EAR).flat_map(|x| {
            let end = (x + HUSH_EAR).min(x1);
            [(x, y0.saturating_sub(1), end, y0), (x, y1, end, y1 + 1)]
        });
        let ears = down.chain(across).map(|side| (side, 0.0, 0.0)).collect();
        Self { hush, open: None, is_gone: false, until: 0, said: None, loud: 0.0, ears, alone: [0; 2] }
    }

    /// How deep a cell is in it, in cells, from its edge.
    fn depth(&self, (x, y): (usize, usize)) -> Option<usize> {
        let (x0, y0, x1, y1) = self.hush.at;
        holds(self.hush.at, (x as f32 + 0.5, y as f32 + 0.5))
            .then(|| (x - x0).min(x1 - 1 - x).min(y - y0).min(y1 - 1 - y))
    }

    fn damps(&self) -> bool {
        self.open.is_none() && !self.is_gone
    }

    /// As at first.
    fn forgets(&mut self) {
        (self.open, self.said, self.is_gone) = (None, None, false);
        (self.until, self.loud, self.alone) = (0, 0.0, [0; 2]);
        self.ears.iter_mut().for_each(|ear| (ear.1, ear.2) = (0.0, 0.0));
    }

    /// Swallows all while it is shut: smothered, gently at its edge, or a wave would come off it.
    fn damping(&self, cell: (usize, usize)) -> f32 {
        if !self.damps() {
            return 0.0;
        }
        self.depth(cell).map_or(0.0, |deep| HUSH_SWALLOWS * ((deep + 1) as f32 / HUSH_EDGE).min(1.0).powi(2))
    }

    fn tell(&self, medium: &mut Medium) {
        let (x0, y0, x1, y1) = self.hush.at;
        (y0..y1).for_each(|y| (x0..x1).for_each(|x| medium.set_damping(x, y, self.damping((x, y)))));
    }

    /// How high each voice is at its edge now, where it is the loudest.
    fn hears(&mut self, medium: &Medium) -> [f32; 2] {
        let mut heard = [0.0f32; 2];
        for (side, height, color) in &mut self.ears {
            let now = medium.heard(*side);
            (*height, *color) = (KEPT * *height + now.height, KEPT * *color + now.color);
            if *height > STILL
                && let Some(voice) = Voice::of(*color / *height)
            {
                let loud = &mut heard[voice as usize];
                *loud = loud.max(*height * (1.0 - KEPT));
            }
        }
        heard
    }

    /// Listens for one tick. `both` are what one who holds both keys says: nobody spoke first.
    fn listens(&mut self, heard: [f32; 2], both: bool, tick: u64) {
        let now = match heard {
            _ if both => None,
            [small, big] if small > HUSH_HEARS && small >= big => Some(Voice::Small),
            [_, big] if big > HUSH_HEARS => Some(Voice::Big),
            _ => None,
        };
        for voice in [Voice::Small, Voice::Big] {
            let alone = &mut self.alone[voice as usize];
            *alone = if now == Some(voice) { *alone + 1 } else { 0 };
        }
        let has_spoken = |voice: Voice| self.alone[voice as usize] >= HUSH_WORD;
        let Some(open) = self.open else {
            if let Some(voice) = [Voice::Small, Voice::Big].into_iter().find(|&v| has_spoken(v)) {
                (self.open, self.until, self.said) = (Some(voice.other()), tick + HUSH_STAYS, None);
                self.loud = 0.0;
            }
            return;
        };
        let speaks_again = has_spoken(open.other());
        let answer = heard[open as usize];
        self.loud = self.loud.max(answer);
        if answer > HUSH_HEARS.max(HUSH_ECHO * self.loud) && (self.alone[open as usize] >= 6 || self.said.is_some()) {
            self.said = Some(tick);
        }
        match self.said {
            // The answer is over: it was a word too, and the first one may answer it.
            Some(at) if tick - at > PAUSE => {
                (self.open, self.said, self.until) = (Some(open.other()), None, tick + HUSH_STAYS);
                self.loud = 0.0;
            }
            Some(at) => self.until = at + HUSH_STAYS,
            None if speaks_again => self.until = tick + HUSH_STAYS,
            None => {}
        }
        if tick > self.until {
            (self.open, self.said) = (None, None);
        }
    }
}

/// The one cell that holds a point.
pub(crate) fn cell_of((x, y): (f32, f32)) -> Rect {
    let (x, y) = (x.max(0.0) as usize, y.max(0.0) as usize);
    (x, y, x + 1, y + 1)
}

impl Arena {
    /// The hushes of the map.
    pub fn hushes(&self) -> impl Iterator<Item = HushLook> + '_ {
        self.hushes.iter().filter(|h| !h.is_gone).map(|h| {
            let left = self.tick.max(1).saturating_sub(1);
            let share = |until: u64| (until.saturating_sub(left) as f32 / HUSH_STAYS as f32).min(1.0);
            HushLook { at: h.hush.at, is_the_dark: h.hush.is_the_dark, open: h.open.map(|v| (v, share(h.until))) }
        })
    }

    /// Puts them back for the waves, once the part of the map kept moved.
    pub(super) fn restore_the_hushes(&mut self) {
        self.hushes.iter().for_each(|h| h.tell(&mut self.medium));
    }

    /// Whether a point is in a hush, open or not.
    pub(super) fn is_hushed(&self, at: (f32, f32)) -> bool {
        self.hushes.iter().any(|h| !h.is_gone && holds(h.hush.at, at))
    }

    /// How much the hush there smothers waves.
    pub(super) fn hush_damping(&self, cell: (usize, usize)) -> f32 {
        self.hushes.iter().map(|h| h.damping(cell)).fold(0.0, f32::max)
    }

    /// After a solver step: an open one swallows the voice it does not wait for.
    pub(super) fn hush_the_waves(&mut self) {
        for k in 0..self.hushes.len() {
            let Some(open) = self.hushes[k].open.filter(|_| !self.hushes[k].is_gone) else { continue };
            for (cells, deep) in ringed(self.hushes[k].hush.at, HUSH_TAKES.len()) {
                self.medium.tint(cells, open == Voice::Big, HUSH_TAKES[deep]);
            }
        }
    }

    /// Those of the room listen for one tick; those of a room one left are as at first.
    pub(super) fn run_hushes(&mut self, tick: u64) {
        let ship = (self.player.x, self.player.y);
        let mut hushes = std::mem::take(&mut self.hushes);
        for hush in &mut hushes {
            let was = hush.damps();
            if !self.is_in(hush.hush.room) {
                hush.forgets();
            } else if !hush.is_gone {
                let at = hush.hush.at;
                // Who sings from in there is heard at once.
                if holds(at, ship) || hush.hush.is_the_dark {
                    let heard = self.keys.map(|down| if down { 1.0 } else { 0.0 });
                    hush.listens(heard, self.sang_both(cell_of(ship), tick), tick);
                } else {
                    let heard = hush.hears(&self.medium);
                    hush.listens(heard, self.sang_both(at, tick), tick);
                }
            }
            if hush.damps() != was {
                hush.tell(&mut self.medium);
            }
        }
        self.hushes = hushes;
    }

    /// The dark of the boss's room draws back from its quarter of that number, or comes back over it.
    pub(crate) fn draw_the_dark_back(&mut self, quarter: usize, is_gone: bool) {
        let lair = self.lair_room();
        let dark = (0..self.hushes.len())
            .filter(|&k| self.hushes[k].hush.is_the_dark && Some(self.hushes[k].hush.room) == lair);
        let Some(k) = dark.collect::<Vec<_>>().get(quarter).copied() else { return };
        if self.hushes[k].is_gone != is_gone {
            self.hushes[k].is_gone = is_gone;
            self.hushes[k].tell(&mut self.medium);
        }
    }

    /// Whether what gets there now from the ship was sung with both keys down.
    pub(crate) fn sang_both(&self, (x0, y0, x1, y1): Rect, tick: u64) -> bool {
        let (x, y) = (self.player.x, self.player.y);
        let near = |v: f32, from: usize, to: usize| v.clamp(from as f32, to as f32) - v;
        let far = near(x, x0, x1).hypot(near(y, y0, y1));
        let per_tick = crate::SPEED * crate::tuning::WAVE_STEPS_PER_TICK as f32;
        let sung = tick.saturating_sub((far / per_tick) as u64);
        self.both_keys.iter().any(|&(from, to)| from <= sung + HUSH_DEAF.0 && sung <= to + HUSH_DEAF.1)
    }

    /// Remembers when both keys were down.
    pub(super) fn count_both_keys(&mut self, fire: [bool; 2], tick: u64) {
        self.keys = fire;
        if fire != [true; 2] {
            return;
        }
        match self.both_keys.back_mut() {
            Some((_, to)) if *to + 1 >= tick => *to = tick,
            _ => self.both_keys.push_back((tick, tick)),
        }
        while self.both_keys.front().is_some_and(|b| b.1 + 1200 < tick) {
            self.both_keys.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;
    use crate::tuning::SHOT_LEVELS;

    const SMALL: [bool; 2] = [true, false];
    const BIG: [bool; 2] = [false, true];
    const BOTH: [bool; 2] = [true, true];
    const NONE: [bool; 2] = [false, false];
    const ROOM: Rect = (0, 0, 480, 300);

    /// A ship so many blocks before so many hushes across a way, 4 blocks thick and 4 apart, a button of this
    /// color 6 blocks behind the last one.
    fn way(blocks: f32, count: usize, color: f32) -> Arena {
        let x = |k: usize| 160 + 48 * k;
        let end = x(count.max(1) - 1) + 24;
        let mut all = vec![Structure::trigger((end + 36, 138, end + 60, 162), color, 1)];
        all.extend(
            (0..count.max(1))
                .flat_map(|k| [(x(k), 0, x(k) + 24, 102), (x(k), 198, x(k) + 24, 300)].map(Structure::scenery)),
        );
        let mut map = Map::one_screen((160.0 - 6.0 * blocks, 150.0), all);
        map.hushes =
            (0..count).map(|k| Hush { room: ROOM, at: (x(k), 102, x(k) + 24, 198), is_the_dark: false }).collect();
        Arena::from_map(&map)
    }

    /// Plays these keys, each for so many ticks, the last ones until the end; the seconds until the button is on.
    fn plays(a: &mut Arena, keys: &[([bool; 2], usize)]) -> Option<f32> {
        let all = keys.iter().flat_map(|&(fire, ticks)| std::iter::repeat_n(fire, ticks));
        let on = all.chain(std::iter::repeat(keys.last()?.0)).take(180 * 7).position(|fire| {
            a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() });
            a.structures()[0].is_on()
        });
        on.map(|t| t as f32 / 180.0)
    }

    #[test]
    fn a_voice_alone_never_goes_through_and_its_answer_does() {
        let [blue, green, red] = SHOT_LEVELS;
        for blocks in [4.0, 10.0, 18.0] {
            for (color, keys) in [(blue, [(BIG, 90), (SMALL, 0)]), (red, [(SMALL, 60), (BIG, 0)])] {
                let bare = plays(&mut way(blocks, 0, color), &keys[1..]).expect("with nothing before it");
                let answer = plays(&mut way(blocks, 1, color), &keys);
                println!("{blocks} blocks, {color}: {bare}, after a word {answer:?}");
                assert!(answer.is_some_and(|s| s < bare + 1.0), "{blocks} blocks, {color}: {answer:?}");
                for alone in [SMALL, BIG, BOTH] {
                    let through = plays(&mut way(blocks, 1, color), &[(alone, 0)]);
                    assert_eq!(through, None, "{blocks} blocks, {color}, {alone:?}");
                }
            }
            assert_eq!(plays(&mut way(blocks, 1, green), &[(SMALL, 60), (BOTH, 0)]), None, "green, {blocks} blocks");
        }
    }

    #[test]
    fn two_in_a_row_ask_for_the_right_first_word() {
        let [blue, _, red] = SHOT_LEVELS;
        let talk = |first: [bool; 2]| {
            let other = if first == SMALL { BIG } else { SMALL };
            [(first, 90), (NONE, 90), (other, 90), (NONE, 90), (first, 0)]
        };
        for (color, right, wrong) in [(red, BIG, SMALL), (blue, SMALL, BIG)] {
            let through = plays(&mut way(8.0, 2, color), &talk(right));
            println!("{color}: {through:?}");
            assert!(through.is_some_and(|s| s < 5.0), "{color}: {through:?}");
            let two = [(wrong, 90), (NONE, 90), (right, 0)];
            assert_eq!(plays(&mut way(8.0, 2, color), &two), None, "{color}, from the wrong one");
        }
    }

    /// It stays open for as long as one answers, turns to the first voice after that, and is shut two seconds later.
    #[test]
    fn an_answer_keeps_it_open_and_is_a_word_too() {
        let mut a = way(8.0, 1, SHOT_LEVELS[2]);
        let mut sings = |fire: [bool; 2], ticks: usize| {
            (0..ticks).for_each(|_| drop(a.step(Input { fire, aim: (1.0, 0.0), ..Input::default() })));
            a.hushes().next().unwrap().open.map(|o| o.0)
        };
        assert_eq!(sings(SMALL, 90), Some(Voice::Big));
        for _ in 0..8 {
            assert_eq!(sings(BIG, 180), Some(Voice::Big));
        }
        // The tail of the last wave goes on for a second or so.
        assert_eq!(sings(NONE, 300), Some(Voice::Small));
        assert_eq!(sings(NONE, 400), None);
    }

    #[test]
    fn who_is_in_it_is_heard_and_stopped_by_nothing() {
        let mut a = way(8.0, 1, SHOT_LEVELS[2]);
        a.move_player_to((172.0, 150.0));
        (0..40).for_each(|_| drop(a.step(Input { fire: SMALL, aim: (1.0, 0.0), ..Input::default() })));
        assert_eq!(a.hushes().next().unwrap().open.map(|o| o.0), Some(Voice::Big));
        (0..60).for_each(|_| drop(a.step(Input { move_dir: (1.0, 0.0), ..Input::default() })));
        assert!(a.player().x > 200.0);
    }
}
