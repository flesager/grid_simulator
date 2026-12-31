// SPDX-License-Identifier: GPL-3.0-or-later
//! What red heats and blue cools. A lamp burns or does not, for as long as nobody changes it,
//! and its door wants it one way or the other. Iron gets soft, and its door goes down for as
//! long as it is; quenched while it is soft, it hardens as it is, and the door stays down. A
//! mistake is always undone by the other color.

use super::{Arena, Events, Sign, Wind};
use crate::structure::Rect;
use crate::tuning::{
    FIELD_BLOWS, IRON_HEAT, IRON_QUENCH, IRON_REHEAT, IRON_SOFT, LAMP_TURNS, LAMPS_SETTLE, VAT_CHARGE,
};

/// How much of what they took in is left after a tick.
const FLAME_FADES: f32 = 0.996;
const HEAT_FADES: f32 = 0.998;
const COLD_FADES: f32 = 0.996;
/// The least red in a tick that keeps soft iron soft: less is an echo.
const STILL_RED: f32 = 0.0005;

/// A lamp or an iron of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ember {
    /// Its room, without the walls.
    pub room: Rect,
    /// What takes the waves in, by number: it drinks as a vat does.
    pub body: usize,
    /// The lock it keeps shut until it is as wanted.
    pub lock: usize,
    pub temper: Temper,
}

/// What an ember is made of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Temper {
    /// Whether it burns at first, and whether its door wants it to.
    Lamp {
        lit: bool,
        wanted: bool,
    },
    Iron,
}

/// How an ember is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Heat {
    /// How near it is to change, from 0 to 1.
    Lamp { lit: bool, turns: f32 },
    /// Hard; how warm it is, from 0 to 1. Its door is up.
    Cold { warm: f32 },
    /// How long it still is, from 1 to 0.
    Soft { left: f32 },
    /// Hard as it was when it was soft: its door is down. How warm it is again.
    Quenched { warm: f32 },
}

/// An ember, as seen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmberLook {
    /// What takes the waves in, by number.
    pub body: usize,
    pub heat: Heat,
    /// Whether it is as its door wants it.
    pub is_right: bool,
    /// How many ticks ago it last did something, if it ever did.
    pub since: Option<u64>,
}

/// What an ember just did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tempered {
    Lit,
    BlownOut,
    Softened,
    Quenched,
    /// It got hard again, its door up.
    Cooled,
}

/// An ember in the arena.
#[derive(Clone, Debug)]
pub(super) struct Burning {
    ember: Ember,
    state: State,
    /// Someone was in its door: that one stays open, whatever becomes of this.
    passed: bool,
    /// The tick it last did something.
    since: Option<u64>,
    /// For how many ticks all that its door waits for has been so.
    steady: u32,
}

#[derive(Clone, Copy, Debug)]
enum State {
    /// Red takes `flame` up, blue down. Out, from 0 to 1, where it is lit; lit, from 0 to -1,
    /// where it is out: what it is already leaves nothing behind.
    Lamp { lit: bool, flame: f32 },
    /// The red and the blue it holds, in damage units; the ticks it is still soft; whether it
    /// was quenched while it was.
    Iron { heat: f32, cold: f32, soft: u32, quenched: bool },
}

impl State {
    /// What a tick of blue and red does to it, and what comes of it.
    fn takes(self, [blue, red]: [f32; 2]) -> (Self, Option<Tempered>) {
        match self {
            State::Lamp { lit, flame } => {
                let (low, high) = if lit { (-1.0, 0.0) } else { (0.0, 1.0) };
                let flame = (flame * FLAME_FADES + (red - blue) / LAMP_TURNS).clamp(low, high);
                match lit {
                    false if flame >= 1.0 => (State::Lamp { lit: true, flame: 0.0 }, Some(Tempered::Lit)),
                    true if flame <= -1.0 => (State::Lamp { lit: false, flame: 0.0 }, Some(Tempered::BlownOut)),
                    _ => (State::Lamp { lit, flame }, None),
                }
            }
            State::Iron { heat, cold, soft, quenched } => {
                let (heat, cold) = (heat * HEAT_FADES + red, cold * COLD_FADES + blue);
                if cold >= IRON_QUENCH {
                    let now = State::Iron { heat: 0.0, cold: 0.0, soft: 0, quenched: quenched || soft > 0 };
                    return (now, (soft > 0).then_some(Tempered::Quenched));
                }
                if soft > 0 {
                    let soft = if red > STILL_RED { IRON_SOFT } else { soft - 1 };
                    // It starts again from cold.
                    let heat = if soft == 0 { 0.0 } else { heat };
                    let now = State::Iron { heat, cold, soft, quenched };
                    return (now, (soft == 0).then_some(Tempered::Cooled));
                }
                if heat >= if quenched { IRON_REHEAT } else { IRON_HEAT } {
                    let now = State::Iron { heat: 0.0, cold, soft: IRON_SOFT, quenched: false };
                    return (now, Some(Tempered::Softened));
                }
                (State::Iron { heat, cold, soft, quenched }, None)
            }
        }
    }
}

impl Burning {
    pub(super) fn new(ember: Ember) -> Self {
        let state = match ember.temper {
            Temper::Lamp { lit, .. } => State::Lamp { lit, flame: 0.0 },
            Temper::Iron => State::Iron { heat: 0.0, cold: 0.0, soft: 0, quenched: false },
        };
        Self { ember, state, passed: false, since: None, steady: 0 }
    }

    /// What takes the waves in, by number.
    pub(super) fn body(&self) -> usize {
        self.ember.body
    }

    /// Whether it is as its door wants it.
    fn is_right(&self) -> bool {
        self.passed
            || match (self.ember.temper, self.state) {
                (Temper::Lamp { wanted, .. }, State::Lamp { lit, .. }) => lit == wanted,
                (_, State::Iron { soft, quenched, .. }) => soft > 0 || quenched,
                (Temper::Iron, State::Lamp { .. }) => false,
            }
    }

    fn heat(&self) -> Heat {
        match self.state {
            State::Lamp { lit, flame } => Heat::Lamp { lit, turns: if lit { -flame } else { flame }.clamp(0.0, 1.0) },
            State::Iron { soft: 0, quenched: true, heat, .. } => {
                Heat::Quenched { warm: (heat / IRON_REHEAT).clamp(0.0, 1.0) }
            }
            State::Iron { soft: 0, heat, .. } => Heat::Cold { warm: (heat / IRON_HEAT).clamp(0.0, 1.0) },
            State::Iron { soft, .. } => Heat::Soft { left: soft as f32 / IRON_SOFT as f32 },
        }
    }
}

impl Arena {
    /// The lamps and the irons.
    pub fn embers(&self) -> impl Iterator<Item = EmberLook> + '_ {
        self.embers.iter().map(|b| EmberLook {
            body: b.ember.body,
            heat: b.heat(),
            is_right: b.is_right(),
            since: b.since.map(|at| self.tick.saturating_sub(at)),
        })
    }

    /// The lamps and the irons of a room: the number of each.
    pub(super) fn embers_in(&self, room: Rect) -> impl Iterator<Item = usize> + '_ {
        self.embers.iter().filter(move |b| b.ember.room == room).map(|b| b.ember.body)
    }

    /// Whether each lamp of a room burns.
    pub(super) fn lamps_of(&self, room: Rect) -> impl Iterator<Item = bool> + '_ {
        self.embers.iter().filter(move |b| b.ember.room == room).filter_map(|b| match b.state {
            State::Lamp { lit, .. } => Some(lit),
            State::Iron { .. } => None,
        })
    }

    /// Whether a lamp of this room still burns that its door wants out.
    pub(super) fn has_a_lamp_to_blow_out(&self, room: Rect) -> bool {
        let burns = |b: &Burning| matches!(b.state, State::Lamp { lit: true, .. }) && !b.is_right();
        self.embers.iter().any(|b| b.ember.room == room && burns(b))
    }

    /// Lights that lamp at once, or softens that iron: whether it is one.
    pub(super) fn light_the_lamp(&mut self, body: usize, tick: u64, events: &mut Events) -> bool {
        let Some(k) = self.embers.iter().position(|b| b.ember.body == body) else { return false };
        let (state, did) = self.embers[k].state.takes([0.0, 2.0 * IRON_REHEAT.max(IRON_HEAT).max(LAMP_TURNS)]);
        self.embers[k].state = state;
        if let Some(did) = did {
            self.embers[k].since = Some(tick);
            events.tempered.push((body, did));
        }
        true
    }

    /// What a door shows of an ember, and whether it is as wanted.
    pub(super) fn state_of_ember(&self, k: usize) -> (Sign, bool) {
        let burning = &self.embers[k];
        let sign = match burning.ember.temper {
            Temper::Lamp { wanted, .. } => Sign::Lamp { lit: wanted },
            Temper::Iron => Sign::Iron,
        };
        (sign, burning.is_right())
    }

    pub(super) fn run_embers(&mut self, tick: u64, events: &mut Events) {
        for k in 0..self.embers.len() {
            let Ember { room, body, lock, .. } = self.embers[k].ember;
            let drunk = self.structures[body].columns().unwrap_or_default();
            self.structures[body].empty_for(0);
            let mut taken = [0, 1].map(|c| drunk[c] * VAT_CHARGE[c]);
            if self.is_a_field() {
                // Blue goes everywhere there: it would leave no light.
                taken[0] *= FIELD_BLOWS;
            }
            // A gust does as a breath of blue, to a lamp.
            let at = self.structures[body].center();
            let gust = |w: &Wind| {
                w.room == room
                    && (w.from..w.until).contains(&tick)
                    && w.zone.depth(at) > 0.0
                    && !self.is_out_of_the_wind(w, at)
            };
            let blown = self.winds.iter().any(gust) || self.is_blown_by_an_enemy(at);
            if matches!(self.embers[k].state, State::Lamp { .. }) && blown {
                taken = [2.0 * LAMP_TURNS, 0.0];
            }
            let (state, did) = self.embers[k].state.takes(taken);
            self.embers[k].state = state;
            if let Some(did) = did {
                self.embers[k].since = Some(tick);
                events.tempered.push((body, did));
            }
            // Several lamps have to stay as wanted for a moment: they do not all change at once.
            let lamps = self.embers.iter().filter(|b| b.ember.lock == lock && b.ember.temper != Temper::Iron);
            let settles = if lamps.count() > 1 { LAMPS_SETTLE } else { 1 };
            let is_done = self.lock(lock).all(|(_, on)| on);
            self.embers[k].steady = if is_done { self.embers[k].steady.saturating_add(1) } else { 0 };
            if self.embers[k].steady == settles {
                self.open_doors(lock, events);
            }
            if self.keep_the_doors(lock, events) {
                self.embers.iter_mut().filter(|b| b.ember.lock == lock).for_each(|b| b.passed = true);
            }
        }
    }

    /// For how many ticks more the soft irons of a lock hold its doors open.
    pub(super) fn soft_for(&self, lock: usize) -> Option<f32> {
        let of_it = self.embers.iter().filter(|b| b.ember.lock == lock && !b.passed);
        of_it
            .filter_map(|b| match b.state {
                State::Iron { soft, .. } if soft > 0 => Some(soft as f32),
                _ => None,
            })
            .reduce(f32::min)
    }

    /// Opens the doors that only they shut, for good.
    #[cfg(test)]
    pub(crate) fn hold_the_embers(&mut self) {
        self.let_the_embers_be();
        for k in 0..self.embers.len() {
            self.open_doors(self.embers[k].ember.lock, &mut Events::default());
        }
    }

    /// Whatever becomes of them, no door shuts again.
    pub(super) fn let_the_embers_be(&mut self) {
        self.embers.iter_mut().for_each(|b| b.passed = true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Input;
    use crate::map::Map;
    use crate::structure::Structure;

    const BLUE: Input =
        Input { move_dir: (0.0, 0.0), fire: [true, false], aim: (1.0, 0.0), bomb: false, action: false };
    const RED: Input = Input { fire: [false, true], ..BLUE };
    const BOTH: Input = Input { fire: [true, true], ..BLUE };
    const NOTHING: Input = Input { fire: [false; 2], ..BLUE };

    /// The ship before an ember, a door behind it.
    fn arena(temper: Temper) -> Arena {
        let all = vec![Structure::vat((240, 135, 270, 165)), Structure::door((90, 138, 102, 162), 1)];
        let mut map = Map::one_screen((150.0, 150.0), all);
        map.embers = vec![Ember { room: (0, 0, 480, 300), body: 0, lock: 1, temper }];
        Arena::from_map(&map)
    }

    fn unlit() -> Arena {
        arena(Temper::Lamp { lit: false, wanted: true })
    }

    /// So many ticks of that: what the ember did.
    fn hold(a: &mut Arena, input: Input, ticks: u32) -> Vec<Tempered> {
        (0..ticks).flat_map(|_| a.step(input).tempered).map(|(_, did)| did).collect()
    }

    fn is_open(a: &Arena) -> bool {
        a.structures()[1].is_open()
    }

    #[test]
    fn red_lights_a_lamp_and_blue_blows_it_out() {
        let mut a = unlit();
        assert_eq!(hold(&mut a, BLUE, 360), [], "it is out already");
        assert_eq!(hold(&mut a, RED, 360), [Tempered::Lit]);
        assert!(is_open(&a));
        hold(&mut a, NOTHING, 180 * 20);
        assert!(is_open(&a), "for as long as nobody changes it");
        assert_eq!(hold(&mut a, BLUE, 360), [Tempered::BlownOut]);
        assert!(!is_open(&a) && a.is_wall(95, 150));
        hold(&mut a, NOTHING, 720);
        assert_eq!(hold(&mut a, RED, 360), [Tempered::Lit]);
        assert!(is_open(&a), "every time");
    }

    #[test]
    fn a_door_may_want_its_lamp_out() {
        let mut a = arena(Temper::Lamp { lit: true, wanted: false });
        assert_eq!(a.lock(1).collect::<Vec<_>>(), [(Sign::Lamp { lit: false }, false)]);
        assert_eq!(hold(&mut a, BLUE, 360), [Tempered::BlownOut]);
        assert!(is_open(&a));
    }

    /// Two lamps, one of them wanted out: lit at once, they open nothing unless they stay so.
    #[test]
    fn several_lamps_have_to_settle() {
        let all = vec![
            Structure::vat((240, 135, 270, 165)),
            Structure::door((90, 138, 102, 162), 1),
            Structure::vat((400, 135, 430, 165)),
        ];
        let mut map = Map::one_screen((150.0, 150.0), all);
        let lamp =
            |body, wanted| Ember { room: (0, 0, 480, 300), body, lock: 1, temper: Temper::Lamp { lit: false, wanted } };
        map.embers = vec![lamp(0, true), lamp(2, false)];
        let mut a = Arena::from_map(&map);
        a.light_the_lamp(0, 0, &mut Events::default());
        hold(&mut a, NOTHING, LAMPS_SETTLE - 1);
        assert!(!is_open(&a), "a moment too soon");
        // The other one is lit, then out again: all over.
        a.light_the_lamp(2, 0, &mut Events::default());
        hold(&mut a, NOTHING, 180);
        assert!(!is_open(&a), "one of them is wrong");
        a.embers[1].state = a.embers[1].state.takes([2.0 * LAMP_TURNS, 0.0]).0;
        hold(&mut a, NOTHING, LAMPS_SETTLE - 1);
        assert!(!is_open(&a), "from the start");
        hold(&mut a, NOTHING, 1);
        assert!(is_open(&a));
    }

    #[test]
    fn iron_is_soft_for_a_moment() {
        let mut a = arena(Temper::Iron);
        assert_eq!(hold(&mut a, RED, 360), [Tempered::Softened]);
        assert!(is_open(&a) && a.held_open(1).is_some());
        // Red still comes for a while, then it cools.
        assert_eq!(hold(&mut a, NOTHING, 180 * 6), [Tempered::Cooled]);
        assert!(!is_open(&a) && a.held_open(1).is_none());
    }

    #[test]
    fn quenched_while_it_is_soft_it_stays_down() {
        let mut a = arena(Temper::Iron);
        assert_eq!(hold(&mut a, BLUE, 360), [], "cold, blue does nothing");
        hold(&mut a, NOTHING, 720);
        hold(&mut a, RED, 360);
        assert_eq!(hold(&mut a, BLUE, 360), [Tempered::Quenched]);
        assert!(is_open(&a) && a.held_open(1).is_none());
        hold(&mut a, NOTHING, 180 * 10);
        assert!(is_open(&a), "for good");
        // Red again undoes it: that is how a mistake is mended.
        assert_eq!(hold(&mut a, RED, 360), [Tempered::Softened]);
        assert_eq!(hold(&mut a, NOTHING, 180 * 6), [Tempered::Cooled]);
        assert!(!is_open(&a));
    }

    #[test]
    fn both_cannons_do_not_soften_iron() {
        assert_eq!(hold(&mut arena(Temper::Iron), BOTH, 180 * 6), []);
    }

    #[test]
    fn a_gust_blows_a_lamp_out() {
        let mut a = unlit();
        hold(&mut a, RED, 360);
        hold(&mut a, NOTHING, 720);
        let zone = crate::arena::Zone::Disc { at: (255.0, 150.0), radius: 40.0 };
        let (from, room) = (a.tick() + 10, (0, 0, 480, 300));
        a.winds.push(crate::arena::Wind { zone, push: (0.0, 0.0), from, until: from + 60, room });
        assert_eq!(hold(&mut a, NOTHING, 5), [], "not before it blows");
        assert_eq!(hold(&mut a, NOTHING, 60), [Tempered::BlownOut]);
    }

    #[test]
    fn once_one_is_in_the_door_it_stays_open() {
        let mut a = arena(Temper::Iron);
        hold(&mut a, RED, 360);
        a.move_player_to((96.0, 150.0));
        hold(&mut a, NOTHING, 10);
        a.move_player_to((150.0, 150.0));
        assert_eq!(hold(&mut a, NOTHING, 180 * 6), [Tempered::Cooled]);
        assert!(is_open(&a) && a.held_open(1).is_none());
    }
}
