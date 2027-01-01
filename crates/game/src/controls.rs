// SPDX-License-Identifier: GPL-3.0-or-later
//! What the player asks for, read from the mouse, the keyboard and a pad: moving,
//! aiming, holding the cannons' triggers, pausing, restarting, going back
//! to the menu, and the Konami code.
//! The game only sees `Commands`, and the menus `MenuCommands`, whatever they come from.
//!
//! The ship has two cannons. The left button holds the left cannon's
//! trigger (blue), the right button the right cannon's (red); both, or the
//! middle button, hold both, whose waves blend into green. A held trigger
//! fires continuously. The keyboard's keys are the player's to choose (see
//! `game::keys`): by default ZQSD, WASD or the arrows move, 1, 2 and 3
//! hold the left, both and the right, the space bar drops a bomb, E takes a
//! charge or lets it go, P pauses, R restarts, M mutes.
//!
//! On a pad (see `game::pad`), the left stick or the cross moves, the right stick aims, and
//! each trigger is that of its cannon; the buttons of the rest are the player's to choose. The
//! sticks aim as long as the pad is what was used last, the mouse otherwise.

use game::keys::Action;
use game::pad::{Pad, PadButton};
use game::settings::Settings;
use macroquad::prelude::*;

/// Where the player aims.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Aim {
    /// At this point on screen, in pixels (the mouse).
    Pointer(Vec2),
    /// In this direction, any length; (0, 0) keeps the previous aim (a stick).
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
    /// Go back to the menu (Esc, or Select on a pad).
    pub menu: bool,
    /// The Konami code was just typed in full.
    pub konami: bool,
}

/// The keys that go to each side in a menu.
const TO_THE_LEFT: [KeyCode; 3] = [KeyCode::Left, KeyCode::A, KeyCode::Q];
const TO_THE_RIGHT: [KeyCode; 2] = [KeyCode::Right, KeyCode::D];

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
    /// The keys, or the buttons of a pad, of fire left, both, right.
    keys: [bool; 3],
}

impl Triggers {
    /// The cannons' triggers they hold: left, right.
    fn cannons(self) -> [bool; 2] {
        let both = self.middle_button || self.keys[1];
        [self.left_button || self.keys[0] || both, self.right_button || self.keys[2] || both]
    }
}

/// Which side is asked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Left,
    Right,
}

/// What the player asks for in a menu this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MenuCommands {
    pub up: bool,
    pub down: bool,
    pub left: bool,
    pub right: bool,
    /// Left or right is held, whatever with: to go through many pages.
    pub held_side: Option<Side>,
    /// Use the item picked (Enter, Space; the lower button of a pad, Start).
    pub confirm: bool,
    /// Go back (Esc; the right button of a pad, Select).
    pub back: bool,
    /// Where the pointer is, if it moved this frame (the mouse picks the
    /// item under it only when it moves, so as not to fight the keys).
    pub pointer: Option<Vec2>,
    /// The pointer clicked this frame, where it is.
    pub click: Option<Vec2>,
    /// A key pressed this frame, if any (to choose a key in the settings).
    pub key: Option<KeyCode>,
    /// The same for a button of a pad.
    pub button: Option<PadButton>,
    /// Select, that no action can have: it opens the menu, and leaves whatever asks for a button.
    pub select: bool,
    /// Whether a pad is what the player holds, for what the help says; whether there is one.
    pub with_pad: bool,
    pub has_pad: bool,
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

    /// A menu opens: the pointer's last place is forgotten, so that it
    /// only picks an item once it moves in this menu.
    pub fn open_menu(&mut self) {
        self.last_pointer = None;
    }

    /// What the player asks for in a menu this frame.
    pub fn read_menu(&mut self, pad: &Pad) -> MenuCommands {
        let any = |keys: &[KeyCode]| keys.iter().any(|&k| is_key_pressed(k));
        let pointer: Vec2 = mouse_position().into();
        let moved = self.last_pointer.is_some_and(|last| last != pointer);
        self.last_pointer = Some(pointer);
        // The Enter that launched the game, or a click under way, is not for
        // the menu that opens under it.
        if get_time() < DEAF_AT_START {
            return MenuCommands::default();
        }
        let holds =
            |way: usize, keys: &[KeyCode]| pad.cross[way] || pad.stick[way] || keys.iter().any(|&k| is_key_down(k));
        let held_side = match (holds(2, &TO_THE_LEFT), holds(3, &TO_THE_RIGHT)) {
            (true, false) => Some(Side::Left),
            (false, true) => Some(Side::Right),
            _ => None,
        };
        let [up, down, left, right] = [0, 1, 2, 3].map(|way| pad.cross_pressed[way] || pad.stick_pressed[way]);
        MenuCommands {
            up: up || any(&[KeyCode::Up, KeyCode::W, KeyCode::Z]),
            down: down || any(&[KeyCode::Down, KeyCode::S]),
            left: left || any(&TO_THE_LEFT),
            right: right || any(&TO_THE_RIGHT),
            held_side,
            confirm: any(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space])
                || pad.has_pressed(PadButton::South)
                || pad.has_pressed(PadButton::Start),
            back: any(&[KeyCode::Escape]) || pad.menu || pad.has_pressed(PadButton::East),
            // Hidden as long as one holds a pad.
            pointer: (moved && !pad.is_held).then_some(pointer),
            click: is_mouse_button_pressed(MouseButton::Left).then_some(pointer),
            key: get_last_key_pressed(),
            button: pad.any_pressed(),
            select: pad.menu,
            with_pad: pad.is_held,
            has_pad: pad.is_there,
        }
    }

    /// The same where one reads page after page: there, the button that goes back is for the
    /// page before, not to leave it all.
    pub fn read_pages(&mut self, pad: &Pad) -> MenuCommands {
        let input = self.read_menu(pad);
        if pad.has_pressed(PadButton::East) && !pad.menu {
            return MenuCommands { back: is_key_pressed(KeyCode::Escape), left: true, ..input };
        }
        input
    }

    /// The same for the warning, that only Esc and Select leave: the button that goes back
    /// would leave the game.
    pub fn read_warning(&mut self, pad: &Pad) -> MenuCommands {
        MenuCommands { back: is_key_pressed(KeyCode::Escape) || pad.menu, ..self.read_menu(pad) }
    }

    /// Whether the player asks to mute the music, or to hear it again: with its key on any
    /// screen, with its button in a game only, where it is not one of the menus' too.
    pub fn read_mute(settings: &Settings, pad: &Pad, in_a_game: bool) -> bool {
        let pad = if in_a_game { *pad } else { Pad::default() };
        Self::pressed(settings, &pad, Action::Mute)
    }

    /// Whether the player asks to see the frame rate, or to hide it (F3), on any screen.
    pub fn read_frame_rate() -> bool {
        is_key_pressed(KeyCode::F3)
    }

    /// Whether a key of `action`, or its button, was pressed this frame.
    fn pressed(Settings { keys, buttons, .. }: &Settings, pad: &Pad, action: Action) -> bool {
        keys.of(action).iter().any(|&k| is_key_pressed(k)) || pad.presses(buttons, action)
    }

    /// Movement direction from the keyboard and the buttons; the pad's stick or cross without them.
    fn move_dir(Settings { keys, buttons, .. }: &Settings, pad: &Pad) -> (f32, f32) {
        let down = |action| {
            let by_key = keys.of(action).iter().any(|&k| is_key_down(k));
            (by_key || pad.holds(buttons, action)) as i32 as f32
        };
        let right = down(Action::MoveRight) - down(Action::MoveLeft);
        let south = down(Action::MoveDown) - down(Action::MoveUp);
        if (right, south) == (0.0, 0.0) { pad.moves() } else { (right, south) }
    }

    /// What the player asks for in a game this frame, with the keys and the buttons of the
    /// settings. `is_still`: it is paused, or over. Only then does a pad start over: its button
    /// is under a thumb that is after another.
    pub fn read(&mut self, settings: &Settings, pad: &Pad, is_still: bool) -> Commands {
        let pressed = |pad, action| Self::pressed(settings, pad, action);
        let button = |b| is_mouse_button_down(b) || is_mouse_button_pressed(b);
        let held = |action| {
            let by_key = settings.keys.of(action).iter().any(|&k| is_key_down(k) || is_key_pressed(k));
            by_key || pad.holds(&settings.buttons, action)
        };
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
        let none = Pad::default();
        Commands {
            move_dir: Self::move_dir(settings, pad),
            aim: if pad.is_held { Aim::Direction(pad.right) } else { Aim::Pointer(mouse_position().into()) },
            fire,
            bomb: pressed(pad, Action::Bomb),
            action: pressed(pad, Action::Act),
            pause: pressed(pad, Action::Pause),
            restart: pressed(if is_still { pad } else { &none }, Action::Restart),
            menu: is_key_pressed(KeyCode::Escape) || pad.menu,
            konami: get_last_key_pressed().or(typed_on(pad)).is_some_and(|key| self.konami.feed(key)),
        }
    }
}

/// What was pressed on a pad this frame, as the key of the code it stands for.
fn typed_on(pad: &Pad) -> Option<KeyCode> {
    use KeyCode::*;
    let way = [Up, Down, Left, Right].into_iter().zip(pad.cross_pressed).find(|(_, pressed)| *pressed);
    let button = pad.any_pressed().map(|b| match b {
        PadButton::East => B,
        PadButton::South => A,
        _ => Unknown,
    });
    way.map(|(key, _)| key).or(button)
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
    fn it_can_be_typed_on_a_pad() {
        let cross = |k: usize| Pad { cross_pressed: [0, 1, 2, 3].map(|way| way == k), ..Pad::default() };
        let button = |b: PadButton| Pad { pressed: PadButton::ALL.map(|other| other == b), ..Pad::default() };
        let mut code: Vec<Pad> = [0, 0, 1, 1, 2, 3, 2, 3].map(cross).into();
        code.extend([PadButton::East, PadButton::South].map(button));
        let mut k = Konami::default();
        let done: Vec<bool> = code.iter().filter_map(typed_on).map(|key| k.feed(key)).collect();
        assert_eq!((done.len(), done.last()), (10, Some(&true)));
        assert_eq!(typed_on(&Pad::default()), None);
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
