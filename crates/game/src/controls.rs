// SPDX-License-Identifier: GPL-3.0-or-later
//! What the player asks for, read from the mouse and keyboard: moving,
//! aiming, firing one of the three levels, pausing, restarting, quitting.
//! The game only sees `Commands`, so other devices (gamepads, later: see
//! docs/ROADMAP.md) can be added here alone.
//!
//! Firing: the left button fires the high level (blue), the right button
//! the low level (red), the middle button (a click of the wheel) or both
//! side buttons together the middle level (green). Keys 1 to 3 fire the
//! three levels too.

use macroquad::prelude::*;
use sim::tuning::SHOT_LEVELS;

/// How long a press of one side button waits for the other, in seconds:
/// pressed together within this time, both fire the middle level. A
/// press released sooner fires at once.
const CHORD_WINDOW: f64 = 0.06;

/// One of the three shot levels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// High frequency, short wavelength: blue.
    High,
    /// Green.
    Middle,
    /// Low frequency, long wavelength: red.
    Low,
}

impl Level {
    /// The three, from high to low frequency.
    pub const ALL: [Level; 3] = [Level::High, Level::Middle, Level::Low];

    /// Its place in `SHOT_LEVELS`.
    pub fn index(self) -> usize {
        self as usize
    }

    /// Its wavelength, in cells.
    pub fn wavelength(self) -> f32 {
        SHOT_LEVELS[self.index()]
    }

    /// The level of this wavelength, if it is one of the three.
    pub fn of(wavelength: f32) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.wavelength() == wavelength)
    }

    /// The input that fires it, as the HUD names it.
    pub fn button(self) -> &'static str {
        match self {
            Level::High => "left",
            Level::Middle => "L+R/mid",
            Level::Low => "right",
        }
    }
}

/// Where the player aims.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// At this point on screen, in pixels (the mouse).
    Pointer(Vec2),
    /// In this direction, any length; (0, 0) keeps the previous aim (a
    /// stick, later).
    #[allow(dead_code)]
    Direction((f32, f32)),
}

/// What the player asks for this frame.
pub struct Commands {
    /// Movement direction, any length; (0, 0) stands still.
    pub move_dir: (f32, f32),
    pub aim: Aim,
    /// A level to fire, if any.
    pub fire: Option<Level>,
    /// Toggle the pause.
    pub pause: bool,
    /// Start the map over.
    pub restart: bool,
    /// Leave the game.
    pub quit: bool,
}

/// The mouse buttons this frame: pressed just now, and held.
#[derive(Clone, Copy, Default)]
struct Buttons {
    left: bool,
    right: bool,
    middle: bool,
    left_down: bool,
    right_down: bool,
}

/// A side button.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Left,
    Right,
}

/// Reads the devices, frame after frame.
#[derive(Default)]
pub struct Controls {
    /// A side button pressed and waiting for the other: which, and when.
    pending: Option<(Side, f64)>,
}

impl Controls {
    /// What the player asks for this frame.
    pub fn read(&mut self) -> Commands {
        let pressed = is_mouse_button_pressed;
        let buttons = Buttons {
            left: pressed(MouseButton::Left),
            right: pressed(MouseButton::Right),
            middle: pressed(MouseButton::Middle),
            left_down: is_mouse_button_down(MouseButton::Left),
            right_down: is_mouse_button_down(MouseButton::Right),
        };
        let keys = [[KeyCode::Key1, KeyCode::Kp1], [KeyCode::Key2, KeyCode::Kp2], [KeyCode::Key3, KeyCode::Kp3]];
        let key_fire = keys.iter().position(|pair| pair.iter().any(|&k| is_key_pressed(k))).map(|k| Level::ALL[k]);
        Commands {
            move_dir: move_dir(),
            aim: Aim::Pointer(mouse_position().into()),
            fire: self.mouse_fire(get_time(), buttons).or(key_fire),
            pause: is_key_pressed(KeyCode::P),
            restart: is_key_pressed(KeyCode::R),
            quit: is_key_pressed(KeyCode::Escape),
        }
    }

    /// The level the mouse buttons fire at time `now` (seconds), if any
    /// (see the module's doc). The middle button fires at once, and drops
    /// a side press still waiting: one shot, not two.
    fn mouse_fire(&mut self, now: f64, b: Buttons) -> Option<Level> {
        if b.middle || (b.left && b.right) {
            self.pending = None;
            return Some(Level::Middle);
        }
        let Some((side, since)) = self.pending else {
            self.pending = if b.left {
                Some((Side::Left, now))
            } else if b.right {
                Some((Side::Right, now))
            } else {
                None
            };
            return None;
        };
        let (other, held) = match side {
            Side::Left => (b.right, b.left_down),
            Side::Right => (b.left, b.right_down),
        };
        if other {
            self.pending = None;
            return Some(Level::Middle);
        }
        if now - since >= CHORD_WINDOW || !held {
            self.pending = None;
            return Some(if side == Side::Left { Level::High } else { Level::Low });
        }
        None
    }
}

/// Movement direction from the keyboard. Both WASD and ZQSD work, so
/// QWERTY and AZERTY players are both at home; arrows too.
fn move_dir() -> (f32, f32) {
    let down = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_down(k)) as i32 as f32;
    let right = down(&[KeyCode::D, KeyCode::Right]) - down(&[KeyCode::A, KeyCode::Q, KeyCode::Left]);
    let south = down(&[KeyCode::S, KeyCode::Down]) - down(&[KeyCode::W, KeyCode::Z, KeyCode::Up]);
    (right, south)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Buttons = Buttons { left: false, right: false, middle: false, left_down: false, right_down: false };
    const LEFT: Buttons = Buttons { left: true, left_down: true, ..NONE };
    const RIGHT: Buttons = Buttons { right: true, right_down: true, ..NONE };
    const HOLD_LEFT: Buttons = Buttons { left_down: true, ..NONE };
    const HOLD_RIGHT: Buttons = Buttons { right_down: true, ..NONE };

    /// Feeds frames 1/60 s apart; returns what each fired.
    fn play(frames: &[Buttons]) -> Vec<Option<Level>> {
        let mut c = Controls::default();
        frames.iter().enumerate().map(|(k, &b)| c.mouse_fire(k as f64 / 60.0, b)).collect()
    }

    #[test]
    fn a_quick_click_fires_its_level_on_release() {
        assert_eq!(play(&[LEFT, NONE]), [None, Some(Level::High)]);
        assert_eq!(play(&[RIGHT, NONE]), [None, Some(Level::Low)]);
    }

    #[test]
    fn a_held_button_fires_once_the_window_has_passed() {
        let fired = play(&[LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT]);
        assert_eq!(fired.iter().flatten().collect::<Vec<_>>(), [&Level::High], "once: {fired:?}");
        assert_eq!(fired[4], Some(Level::High), "at 4/60 s, the first frame past 60 ms");
    }

    #[test]
    fn both_side_buttons_fire_the_middle_level() {
        let both = Buttons { left: true, right: true, left_down: true, right_down: true, middle: false };
        assert_eq!(play(&[both, NONE]), [Some(Level::Middle), None]);
        // The second one within the window.
        assert_eq!(play(&[LEFT, Buttons { right: true, ..HOLD_LEFT }]), [None, Some(Level::Middle)]);
        assert_eq!(play(&[RIGHT, Buttons { left: true, ..HOLD_RIGHT }]), [None, Some(Level::Middle)]);
        // The middle button alone.
        assert_eq!(play(&[Buttons { middle: true, ..NONE }]), [Some(Level::Middle)]);
    }

    #[test]
    fn a_second_button_after_the_window_is_its_own_shot() {
        let late = Buttons { right: true, right_down: true, ..HOLD_LEFT };
        let hold_both = Buttons { right_down: true, ..HOLD_LEFT };
        let fired = play(&[LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, late, hold_both]);
        assert_eq!(fired.iter().flatten().collect::<Vec<_>>(), [&Level::High], "{fired:?}");
        // The right press after the window starts its own wait.
        assert_eq!(play(&[LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, HOLD_LEFT, late, NONE])[6], Some(Level::Low));
    }

    #[test]
    fn the_middle_button_drops_a_waiting_side_press() {
        assert_eq!(play(&[LEFT, Buttons { middle: true, ..HOLD_LEFT }, NONE]), [None, Some(Level::Middle), None]);
    }

    #[test]
    fn levels_match_the_shot_levels() {
        for (k, level) in Level::ALL.into_iter().enumerate() {
            assert_eq!(level.index(), k);
            assert_eq!(Level::of(SHOT_LEVELS[k]), Some(level));
            // The arena fires a level's wavelength unchanged, so the HUD
            // can tell which level a shot was.
            assert_eq!(Level::of(sim::weapon::shot_wavelength(level.wavelength())), Some(level));
        }
    }
}
