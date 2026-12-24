// SPDX-License-Identifier: GPL-3.0-or-later
//! What the player asks for, read from the mouse and keyboard: moving,
//! aiming, holding the cannons' triggers, pausing, restarting, going back
//! to the menu, and the Konami code.
//! The game only sees `Commands`, so other devices (gamepads, later: see
//! docs/ROADMAP.md) can be added here alone.
//!
//! The ship has two cannons. The left button holds the left cannon's
//! trigger (blue), the right button the right cannon's (red); both, or the
//! middle button, hold both, whose waves blend into green. A held trigger
//! fires continuously. The keyboard's keys are the player's to choose (see
//! `game::keys`): by default ZQSD, WASD or the arrows move, 1, 2 and 3
//! hold the left, both and the right, the space bar drops a bomb, E takes a
//! charge or lets it go, P pauses, R restarts, M mutes.

use game::keys::{Action, Keys};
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
    /// Drop a bomb: pressed during this frame.
    pub bomb: bool,
    /// Take the charge of a well, or let it go: pressed during this frame.
    pub action: bool,
    /// Toggle the pause.
    pub pause: bool,
    /// Start the map over.
    pub restart: bool,
    /// Go back to the menu (Esc).
    pub menu: bool,
    /// The Konami code was just typed in full.
    pub konami: bool,
    /// Show or hide the frame rate (F3).
    pub toggle_fps: bool,
}

/// How long the menu listens to nothing after the window opens, in seconds.
const DEAF_AT_START: f64 = 0.6;

/// The Konami code: up, up, down, down, left, right, left, right, B, A
/// (Q stands for A too, on AZERTY keyboards).
const KONAMI: [&[KeyCode]; 10] = [
    &[KeyCode::Up],
    &[KeyCode::Up],
    &[KeyCode::Down],
    &[KeyCode::Down],
    &[KeyCode::Left],
    &[KeyCode::Right],
    &[KeyCode::Left],
    &[KeyCode::Right],
    &[KeyCode::B],
    &[KeyCode::A, KeyCode::Q],
];

/// How far into the Konami code the keys typed so far go.
#[derive(Default)]
struct Konami {
    at: usize,
}

impl Konami {
    /// Takes a key typed; true when it completes the code.
    fn feed(&mut self, key: KeyCode) -> bool {
        if KONAMI[self.at].contains(&key) {
            self.at += 1;
        } else if key == KeyCode::Up {
            // An up too many: the last two keys typed are still "up, up"
            // after two ups or more; otherwise this one starts the code.
            self.at = if self.at == 2 { 2 } else { 1 };
        } else {
            self.at = 0;
        }
        let done = self.at == KONAMI.len();
        if done {
            self.at = 0;
        }
        done
    }
}

/// The inputs that hold triggers this frame: each pressed or held.
#[derive(Clone, Copy, Default)]
struct Triggers {
    left_button: bool,
    right_button: bool,
    middle_button: bool,
    /// The keys of fire left, both, right.
    keys: [bool; 3],
}

impl Triggers {
    /// The cannons' triggers they hold: left, right.
    fn cannons(self) -> [bool; 2] {
        let both = self.middle_button || self.keys[1];
        [self.left_button || self.keys[0] || both, self.right_button || self.keys[2] || both]
    }
}

/// What the player asks for in a menu this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuCommands {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Use the item picked (Enter, Space).
    pub confirm: bool,
    /// Go back (Esc).
    pub back: bool,
    /// Where the pointer is, if it moved this frame (the mouse picks the
    /// item under it only when it moves, so as not to fight the keys).
    pub pointer: Option<Vec2>,
    /// The pointer clicked this frame, where it is.
    pub click: Option<Vec2>,
    /// A key pressed this frame, if any (to choose a key in the settings).
    pub key: Option<KeyCode>,
}

/// Reads the devices.
#[derive(Default)]
pub struct Controls {
    konami: Konami,
    /// Fire held since a menu: ignored until every trigger is let go, so
    /// that the click picking "Play" does not fire.
    fire_held_over: bool,
    /// Where the pointer was last frame, in a menu.
    last_pointer: Option<Vec2>,
    /// The keys of each action, as the settings have them.
    keys: Keys,
}

impl Controls {
    /// The triggers held now are ignored until they are all let go (when
    /// a game starts or resumes from a menu).
    pub fn ignore_held_fire(&mut self) {
        self.fire_held_over = true;
    }

    /// Forgets how far into the Konami code the keys typed so far go (a
    /// new game).
    pub fn reset_konami(&mut self) {
        self.konami = Konami::default();
    }

    /// Uses these keys from now on.
    pub fn set_keys(&mut self, keys: Keys) {
        self.keys = keys;
    }

    /// A menu opens: the pointer's last place is forgotten, so that it
    /// only picks an item once it moves in this menu.
    pub fn open_menu(&mut self) {
        self.last_pointer = None;
    }

    /// What the player asks for in a menu this frame.
    pub fn read_menu(&mut self) -> MenuCommands {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
        let pointer: Vec2 = mouse_position().into();
        let moved = self.last_pointer.is_some_and(|last| last != pointer);
        self.last_pointer = Some(pointer);
        // The Enter that launched the game, or a click under way, is not for
        // the menu that opens under it.
        if get_time() < DEAF_AT_START {
            return MenuCommands::default();
        }
        MenuCommands {
            up: any(&[KeyCode::Up, KeyCode::W, KeyCode::Z]),
            down: any(&[KeyCode::Down, KeyCode::S]),
            left: any(&[KeyCode::Left, KeyCode::A, KeyCode::Q]),
            right: any(&[KeyCode::Right, KeyCode::D]),
            confirm: any(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]),
            back: any(&[KeyCode::Escape]),
            pointer: moved.then_some(pointer),
            click: is_mouse_button_pressed(MouseButton::Left).then_some(pointer),
            key: get_last_key_pressed(),
        }
    }

    /// Whether the player asks to mute the music, or to hear it again, on any
    /// screen.
    pub fn read_mute(keys: &Keys) -> bool {
        keys.of(Action::Mute).iter().any(|&k| is_key_pressed(k))
    }

    /// Whether a key of `action` was pressed this frame.
    fn pressed(&self, action: Action) -> bool {
        self.keys.of(action).iter().any(|&k| is_key_pressed(k))
    }

    /// Movement direction from the keyboard.
    fn move_dir(&self) -> (f32, f32) {
        let down = |action| self.keys.of(action).iter().any(|&k| is_key_down(k)) as i32 as f32;
        let right = down(Action::MoveRight) - down(Action::MoveLeft);
        let south = down(Action::MoveDown) - down(Action::MoveUp);
        (right, south)
    }

    /// What the player asks for in a game this frame.
    pub fn read(&mut self) -> Commands {
        let button = |b| is_mouse_button_down(b) || is_mouse_button_pressed(b);
        let held = |action| self.keys.of(action).iter().any(|&k| is_key_down(k) || is_key_pressed(k));
        let triggers = Triggers {
            left_button: button(MouseButton::Left),
            right_button: button(MouseButton::Right),
            middle_button: button(MouseButton::Middle),
            keys: [Action::FireLeft, Action::FireBoth, Action::FireRight].map(held),
        };
        let mut fire = triggers.cannons();
        if self.fire_held_over {
            if fire.contains(&true) {
                fire = [false; 2];
            } else {
                self.fire_held_over = false;
            }
        }
        Commands {
            move_dir: self.move_dir(),
            aim: Aim::Pointer(mouse_position().into()),
            fire,
            bomb: self.pressed(Action::Bomb),
            action: self.pressed(Action::Act),
            pause: self.pressed(Action::Pause),
            restart: self.pressed(Action::Restart),
            menu: is_key_pressed(KeyCode::Escape),
            toggle_fps: is_key_pressed(KeyCode::F3),
            konami: get_last_key_pressed().is_some_and(|key| self.konami.feed(key)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_konami_code_is_up_up_down_down_left_right_left_right_b_a() {
        use KeyCode::*;
        let typed = |keys: &[KeyCode]| {
            let mut k = Konami::default();
            keys.iter().map(|&key| k.feed(key)).collect::<Vec<_>>()
        };
        let code = [Up, Up, Down, Down, Left, Right, Left, Right, B, A];
        assert_eq!(typed(&code).last(), Some(&true));
        assert_eq!(typed(&[Up, Up, Down, Down, Left, Right, Left, Right, B, Q]).last(), Some(&true), "AZERTY");
        assert!(!typed(&[Up, Down, Down, Left, Right, Left, Right, B, A]).contains(&true), "missing an up");
        // A slip starts over; an up after a slip starts the code again.
        let mut slipped = vec![Up, Up, Down, Up];
        slipped.extend([Up, Down, Down, Left, Right, Left, Right, B, A]);
        assert_eq!(typed(&slipped).last(), Some(&true));
        // One up too many, as players often type.
        assert_eq!(typed(&[Up, Up, Up, Down, Down, Left, Right, Left, Right, B, A]).last(), Some(&true));
    }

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
