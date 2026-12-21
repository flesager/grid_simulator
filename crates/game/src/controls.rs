// SPDX-License-Identifier: GPL-3.0-or-later
//! What the player asks for, read from the mouse and keyboard: moving,
//! aiming, holding the cannons' triggers, pausing, restarting, quitting.
//! The game only sees `Commands`, so other devices (gamepads, later: see
//! docs/ROADMAP.md) can be added here alone.
//!
//! The ship has two cannons. The left button holds the left cannon's
//! trigger (blue), the right button the right cannon's (red); both, or the
//! middle button, hold both, whose waves blend into green. A held trigger
//! fires continuously. Keys 1, 2 and 3 hold the left, both and the right.

use macroquad::prelude::*;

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
    /// The cannons' triggers (left, right): held, or pressed during this
    /// frame (so that a click shorter than a frame still fires).
    pub fire: [bool; 2],
    /// Toggle the pause.
    pub pause: bool,
    /// Start the map over.
    pub restart: bool,
    /// Leave the game.
    pub quit: bool,
}

/// The inputs that hold triggers this frame: each pressed or held.
#[derive(Clone, Copy, Default)]
struct Triggers {
    left_button: bool,
    right_button: bool,
    middle_button: bool,
    /// Keys 1, 2, 3.
    keys: [bool; 3],
}

impl Triggers {
    /// The cannons' triggers they hold: left, right.
    fn cannons(self) -> [bool; 2] {
        let both = self.middle_button || self.keys[1];
        [self.left_button || self.keys[0] || both, self.right_button || self.keys[2] || both]
    }
}

/// Reads the devices.
#[derive(Default)]
pub struct Controls;

impl Controls {
    /// What the player asks for this frame.
    pub fn read(&mut self) -> Commands {
        let button = |b| is_mouse_button_down(b) || is_mouse_button_pressed(b);
        let key = |pair: [KeyCode; 2]| pair.into_iter().any(|k| is_key_down(k) || is_key_pressed(k));
        let triggers = Triggers {
            left_button: button(MouseButton::Left),
            right_button: button(MouseButton::Right),
            middle_button: button(MouseButton::Middle),
            keys: [[KeyCode::Key1, KeyCode::Kp1], [KeyCode::Key2, KeyCode::Kp2], [KeyCode::Key3, KeyCode::Kp3]]
                .map(key),
        };
        Commands {
            move_dir: move_dir(),
            aim: Aim::Pointer(mouse_position().into()),
            fire: triggers.cannons(),
            pause: is_key_pressed(KeyCode::P),
            restart: is_key_pressed(KeyCode::R),
            quit: is_key_pressed(KeyCode::Escape),
        }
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

    #[test]
    fn each_button_holds_its_cannon_and_both_hold_both() {
        let t = Triggers::default();
        assert_eq!(t.cannons(), [false, false]);
        assert_eq!(Triggers { left_button: true, ..t }.cannons(), [true, false]);
        assert_eq!(Triggers { right_button: true, ..t }.cannons(), [false, true]);
        assert_eq!(Triggers { left_button: true, right_button: true, ..t }.cannons(), [true, true]);
        assert_eq!(Triggers { middle_button: true, ..t }.cannons(), [true, true]);
        assert_eq!(Triggers { keys: [true, false, false], ..t }.cannons(), [true, false]);
        assert_eq!(Triggers { keys: [false, true, false], ..t }.cannons(), [true, true]);
        assert_eq!(Triggers { keys: [false, false, true], ..t }.cannons(), [false, true]);
    }
}
