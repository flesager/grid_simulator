// SPDX-License-Identifier: GPL-3.0-or-later
//! What the player can choose to do each action with (see `Settings::keys` and
//! `Settings::buttons`): keys of the keyboard here, buttons of a pad in `pad`; and the names of
//! the keys, to save them as text and show them.

use crate::lang::{text, text_with};
use macroquad::prelude::KeyCode;

/// What a key, or a button, can do in a game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    /// Hold the left cannon's trigger (blue).
    FireLeft,
    /// Hold both triggers (green).
    FireBoth,
    /// Hold the right cannon's trigger (red).
    FireRight,
    /// Drop a bomb.
    Bomb,
    /// Take the charge of a well, or let it go.
    Act,
    Pause,
    Restart,
    /// The music on or off, in the menus too.
    Mute,
}

impl Action {
    const COUNT: usize = Action::Mute as usize + 1;

    /// Every action, in the order the settings list them.
    pub const ALL: [Action; Self::COUNT] = [
        Action::MoveUp,
        Action::MoveDown,
        Action::MoveLeft,
        Action::MoveRight,
        Action::FireLeft,
        Action::FireBoth,
        Action::FireRight,
        Action::Bomb,
        Action::Act,
        Action::Pause,
        Action::Restart,
        Action::Mute,
    ];

    /// Its place in `ALL`.
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// How the settings file names it.
    fn id(self) -> &'static str {
        match self {
            Action::MoveUp => "up",
            Action::MoveDown => "down",
            Action::MoveLeft => "left",
            Action::MoveRight => "right",
            Action::FireLeft => "fire_left",
            Action::FireBoth => "fire_both",
            Action::FireRight => "fire_right",
            Action::Bomb => "bomb",
            Action::Act => "action",
            Action::Pause => "pause",
            Action::Restart => "restart",
            Action::Mute => "mute",
        }
    }

    /// How the settings screen names it.
    pub fn label(self) -> &'static str {
        match self {
            Action::MoveUp => text("action.up"),
            Action::MoveDown => text("action.down"),
            Action::MoveLeft => text("action.left"),
            Action::MoveRight => text("action.right"),
            Action::FireLeft => text("action.fire_left"),
            Action::FireBoth => text("action.fire_both"),
            Action::FireRight => text("action.fire_right"),
            Action::Bomb => text("action.bomb"),
            Action::Act => text("action.action"),
            Action::Pause => text("action.pause"),
            Action::Restart => text("action.restart"),
            Action::Mute => text("action.mute"),
        }
    }
}

/// Something the player presses: a key, or a button of a pad.
pub trait Pressed: Copy + PartialEq + 'static {
    /// What its lines of the settings file begin with.
    const FAMILY: &'static str;
    /// All those there are to choose from.
    const ALL: &'static [Self];

    /// How the settings file writes it.
    fn id(self) -> String;

    /// The one with this name, as the settings file writes it.
    fn named(name: &str) -> Option<Self>;

    /// Its name for the player.
    fn name(self) -> String;
}

/// What does each action: any of them does it.
#[derive(Clone, Debug, PartialEq)]
pub struct Bindings<K> {
    of: [Vec<K>; Action::COUNT],
}

/// The keys of each action. Esc (the menu) and the mouse buttons are not among them.
pub type Keys = Bindings<KeyCode>;

impl Pressed for KeyCode {
    const FAMILY: &'static str = "key.";
    const ALL: &'static [Self] = ALL_KEYS;

    fn id(self) -> String {
        format!("{self:?}")
    }

    fn named(name: &str) -> Option<Self> {
        ALL_KEYS.iter().copied().find(|k| k.id() == name)
    }

    fn name(self) -> String {
        key_name(self)
    }
}

impl Default for Keys {
    /// ZQSD and WASD (AZERTY and QWERTY) and the arrows to move, 1 2 3 to
    /// fire, the space bar, E, P, R, M.
    fn default() -> Self {
        use KeyCode::*;
        Self {
            of: [
                vec![W, Z, Up],
                vec![S, Down],
                vec![A, Q, Left],
                vec![D, Right],
                vec![Key1, Kp1],
                vec![Key2, Kp2],
                vec![Key3, Kp3],
                vec![Space],
                vec![E],
                vec![P],
                vec![R],
                vec![M],
            ],
        }
    }
}

impl<K: Pressed> Bindings<K> {
    /// Those of each action, in the order of `Action::ALL`.
    pub(crate) fn new(of: [Vec<K>; Action::COUNT]) -> Self {
        Self { of }
    }

    /// Those of `action`.
    pub fn of(&self, action: Action) -> &[K] {
        &self.of[action.index()]
    }

    /// `key` alone does `action` from now on. Any other action it did
    /// loses it; if that leaves the other action with none, it takes those
    /// `action` had (the two swap), or, if there were none, the first that does nothing, as
    /// long as there is one.
    pub fn bind(&mut self, action: Action, key: K) {
        let old = std::mem::replace(&mut self.of[action.index()], vec![key]);
        let robbed = (0..self.of.len()).find(|&k| k != action.index() && self.of[k].contains(&key));
        let Some(k) = robbed else { return };
        self.of[k].retain(|&other| other != key);
        if self.of[k].is_empty() {
            self.of[k].extend(old.into_iter().filter(|&other| other != key));
        }
        if self.of[k].is_empty() {
            let free = K::ALL.iter().find(|k| !self.of.iter().any(|keys| keys.contains(k)));
            self.of[k].extend(free);
        }
    }

    /// Them all as lines of the settings file: `key.up = W Z Up`.
    pub fn to_text(&self) -> String {
        let line = |&a: &Action| {
            let names: Vec<String> = self.of(a).iter().map(|&k| k.id()).collect();
            format!("{}{} = {}\n", K::FAMILY, a.id(), names.join(" "))
        };
        Action::ALL.iter().map(line).collect()
    }

    /// Reads one line of the settings file, if it gives an action's keys:
    /// unknown names are left out; a line whose names are all unknown
    /// changes nothing, but an empty one means none. One read here is
    /// taken from any other action that had it (each does one thing).
    pub fn read_line(&mut self, key: &str, value: &str) {
        let Some(id) = key.strip_prefix(K::FAMILY) else { return };
        let Some(action) = Action::ALL.into_iter().find(|a| a.id() == id) else { return };
        let names: Vec<&str> = value.split_whitespace().collect();
        let keys: Vec<K> = names.iter().copied().filter_map(K::named).collect();
        if keys.is_empty() && !names.is_empty() {
            return;
        }
        for (k, others) in self.of.iter_mut().enumerate() {
            if k != action.index() {
                others.retain(|other| !keys.contains(other));
            }
        }
        self.of[action.index()] = keys;
    }

    /// Those of `action` as the player reads them: "1/num 1".
    pub fn text(&self, action: Action) -> String {
        let names: Vec<String> = self.of(action).iter().map(|&k| k.name()).collect();
        if names.is_empty() { "-".to_owned() } else { names.join("/") }
    }
}

impl Keys {
    /// For settings saved before there was an action key: it takes E, a second key of the
    /// bomb then, or the first of a few that does nothing else.
    pub fn add_the_action_key(&mut self) {
        use KeyCode::*;
        let bomb = Action::Bomb.index();
        self.of[Action::Act.index()].clear();
        if self.of[bomb].len() > 1 {
            self.of[bomb].retain(|&k| k != E);
        }
        let mut first = [E, F, G, C, V, X].iter().chain(ALL_KEYS);
        let free = first.find(|k| !self.of.iter().any(|keys| keys.contains(k))).copied();
        self.of[Action::Act.index()].extend(free);
    }

    /// The moving keys as the player reads them: "ZQSD/WASD/arrows" for
    /// the defaults (each set of up, left, down, right in turn).
    pub fn moves_text(&self) -> String {
        let order = [Action::MoveUp, Action::MoveLeft, Action::MoveDown, Action::MoveRight];
        let arrows = [KeyCode::Up, KeyCode::Left, KeyCode::Down, KeyCode::Right];
        let has_arrows = order.iter().zip(arrows).all(|(&a, k)| self.of(a).contains(&k));
        // The other keys (arrows aside: named together, when all four
        // move), each action's in turn; an action with fewer repeats its
        // last.
        let others = order.map(|a| {
            let keys: Vec<KeyCode> = self.of(a).iter().copied().filter(|k| !arrows.contains(k)).collect();
            keys
        });
        let longest = others.iter().map(Vec::len).max().unwrap_or(0);
        let mut sets: Vec<String> = (0..longest)
            .map(|k| {
                let set =
                    others.clone().map(|keys| keys.get(k).or(keys.last()).map_or("-".to_owned(), |&key| key_name(key)));
                if set.iter().all(|n| n.chars().count() == 1) { set.concat() } else { set.join(",") }
            })
            .collect();
        sets.dedup();
        if has_arrows {
            sets.push(text("keys.arrows").to_owned());
        }
        if sets.is_empty() { "-".to_owned() } else { sets.join("/") }
    }

    /// The help of the game, on two lines: moving and the game's keys,
    /// then firing and its colors. In the adventure, the restart key goes
    /// back to the last checkpoint.
    pub fn help(&self, adventure: bool) -> [String; 2] {
        let [left, both, right] = crate::colors::level_names();
        let of = |line, action| text_with(line, &[("key", &self.text(action))]);
        let moves = text_with("help.moves", &[("moves", &self.moves_text()), ("bomb", &self.text(Action::Bomb))]);
        let mut first = vec![moves];
        if adventure {
            first.push(of("help.act", Action::Act));
        }
        first.push(of("help.pause", Action::Pause));
        first.push(of(if adventure { "help.checkpoint" } else { "help.restart" }, Action::Restart));
        // Another action may have had its key already.
        if !self.of(Action::Mute).is_empty() {
            first.push(of("help.music", Action::Mute));
        }
        first.push(text("help.menu").to_owned());
        let fire = text_with(
            "help.fire",
            &[
                ("left", &left),
                ("both", &both),
                ("right", &right),
                ("left_key", &self.text(Action::FireLeft)),
                ("both_key", &self.text(Action::FireBoth)),
                ("right_key", &self.text(Action::FireRight)),
            ],
        );
        [first.join("   "), fire]
    }
}

/// A key's name for the player: as the settings file writes it, but
/// "1" for `Key1` and "num 1" for `Kp1`.
pub fn key_name(key: KeyCode) -> String {
    let name = format!("{key:?}");
    if let Some(digit) = name.strip_prefix("Key") {
        digit.to_owned()
    } else if let Some(rest) = name.strip_prefix("Kp") {
        text_with("keys.num", &[("key", &rest)])
    } else {
        name
    }
}

/// Every key a player can choose (Esc, which opens the menu, and F3, which
/// shows the frame rate, aside).
pub const ALL_KEYS: &[KeyCode] = &[
    KeyCode::Space,
    KeyCode::Apostrophe,
    KeyCode::Comma,
    KeyCode::Minus,
    KeyCode::Period,
    KeyCode::Slash,
    KeyCode::Key0,
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Semicolon,
    KeyCode::Equal,
    KeyCode::A,
    KeyCode::B,
    KeyCode::C,
    KeyCode::D,
    KeyCode::E,
    KeyCode::F,
    KeyCode::G,
    KeyCode::H,
    KeyCode::I,
    KeyCode::J,
    KeyCode::K,
    KeyCode::L,
    KeyCode::M,
    KeyCode::N,
    KeyCode::O,
    KeyCode::P,
    KeyCode::Q,
    KeyCode::R,
    KeyCode::S,
    KeyCode::T,
    KeyCode::U,
    KeyCode::V,
    KeyCode::W,
    KeyCode::X,
    KeyCode::Y,
    KeyCode::Z,
    KeyCode::LeftBracket,
    KeyCode::Backslash,
    KeyCode::RightBracket,
    KeyCode::GraveAccent,
    KeyCode::World1,
    KeyCode::World2,
    KeyCode::Enter,
    KeyCode::Tab,
    KeyCode::Backspace,
    KeyCode::Insert,
    KeyCode::Delete,
    KeyCode::Right,
    KeyCode::Left,
    KeyCode::Down,
    KeyCode::Up,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::CapsLock,
    KeyCode::ScrollLock,
    KeyCode::NumLock,
    KeyCode::PrintScreen,
    KeyCode::Pause,
    KeyCode::F1,
    KeyCode::F2,
    KeyCode::F4,
    KeyCode::F5,
    KeyCode::F6,
    KeyCode::F7,
    KeyCode::F8,
    KeyCode::F9,
    KeyCode::F10,
    KeyCode::F11,
    KeyCode::F12,
    KeyCode::F13,
    KeyCode::F14,
    KeyCode::F15,
    KeyCode::F16,
    KeyCode::F17,
    KeyCode::F18,
    KeyCode::F19,
    KeyCode::F20,
    KeyCode::F21,
    KeyCode::F22,
    KeyCode::F23,
    KeyCode::F24,
    KeyCode::F25,
    KeyCode::Kp0,
    KeyCode::Kp1,
    KeyCode::Kp2,
    KeyCode::Kp3,
    KeyCode::Kp4,
    KeyCode::Kp5,
    KeyCode::Kp6,
    KeyCode::Kp7,
    KeyCode::Kp8,
    KeyCode::Kp9,
    KeyCode::KpDecimal,
    KeyCode::KpDivide,
    KeyCode::KpMultiply,
    KeyCode::KpSubtract,
    KeyCode::KpAdd,
    KeyCode::KpEnter,
    KeyCode::KpEqual,
    KeyCode::LeftShift,
    KeyCode::LeftControl,
    KeyCode::LeftAlt,
    KeyCode::LeftSuper,
    KeyCode::RightShift,
    KeyCode::RightControl,
    KeyCode::RightAlt,
    KeyCode::RightSuper,
    KeyCode::Menu,
    KeyCode::Back,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_read_back_what_they_write() {
        let mut keys = Keys::default();
        keys.bind(Action::Pause, KeyCode::F5);
        let mut read = Keys::default();
        for line in keys.to_text().lines() {
            let (k, v) = line.split_once('=').unwrap();
            read.read_line(k.trim(), v.trim());
        }
        assert_eq!(read, keys);
        assert!(ALL_KEYS.iter().all(|&k| KeyCode::named(&k.id()) == Some(k)));
    }

    #[test]
    fn every_action_is_in_its_place() {
        assert!(Action::ALL.iter().enumerate().all(|(k, a)| a.index() == k));
    }

    #[test]
    fn a_key_does_one_thing_and_keys_swap() {
        let mut keys = Keys::default();
        keys.bind(Action::FireBoth, KeyCode::Space);
        keys.bind(Action::Pause, KeyCode::Space);
        assert_eq!(keys.of(Action::Pause), [KeyCode::Space]);
        // Fire both lost its only key: it takes the old keys of pause.
        assert_eq!(keys.of(Action::FireBoth), [KeyCode::P]);
        // Moving up keeps its other keys when one of them goes elsewhere.
        keys.bind(Action::Restart, KeyCode::Z);
        assert_eq!(keys.of(Action::MoveUp), [KeyCode::W, KeyCode::Up]);
    }

    #[test]
    fn a_swap_survives_saving() {
        let mut keys = Keys::default();
        keys.bind(Action::Restart, KeyCode::P);
        let mut read = Keys::default();
        for line in keys.to_text().lines() {
            let (k, v) = line.split_once('=').unwrap();
            read.read_line(k.trim(), v.trim());
        }
        assert_eq!(read, keys);
        assert_eq!(read.of(Action::Pause), [KeyCode::R]);
        // A hand-written file giving a key twice: the last line has it.
        let mut doubled = Keys::default();
        doubled.read_line("key.restart", "P");
        assert_eq!(doubled.of(Action::Pause), Vec::<KeyCode>::new());
        assert_eq!(doubled.of(Action::Restart), [KeyCode::P]);
    }

    #[test]
    fn settings_from_before_the_action_key_give_it_one() {
        let with = |line: &str| {
            let mut keys = Keys::default();
            keys.read_line("key.bomb", line);
            keys.add_the_action_key();
            (keys.of(Action::Bomb).to_vec(), keys.of(Action::Act).to_vec())
        };
        assert_eq!(with("Space E"), (vec![KeyCode::Space], vec![KeyCode::E]));
        assert_eq!(with("Space"), (vec![KeyCode::Space], vec![KeyCode::E]));
        assert_eq!(with("E"), (vec![KeyCode::E], vec![KeyCode::F]), "the bomb keeps its only key");
    }

    #[test]
    fn bad_lines_change_nothing() {
        let mut keys = Keys::default();
        keys.read_line("key.up", "Nonsense");
        keys.read_line("key.jump", "J");
        keys.read_line("palette", "classic");
        assert_eq!(keys, Keys::default());
    }

    #[test]
    fn the_help_names_every_moving_key() {
        assert_eq!(Keys::default().moves_text(), "WASD/ZQSD/arrows");
        let mut keys = Keys::default();
        keys.bind(Action::MoveUp, KeyCode::I);
        // Up has one key now: it stands in every set.
        assert_eq!(keys.moves_text(), "IASD/IQSD");
    }

    #[test]
    fn the_help_leaves_the_music_out_when_no_key_mutes_it() {
        let mut keys = Keys::default();
        assert!(keys.help(false)[0].contains("   M music   "));
        keys.read_line("key.restart", "M");
        assert!(!keys.help(false)[0].contains("music"), "{:?}", keys.help(false));
    }

    #[test]
    fn esc_and_f3_are_the_games_own() {
        assert!(!ALL_KEYS.contains(&KeyCode::Escape) && !ALL_KEYS.contains(&KeyCode::F3));
    }

    #[test]
    fn names_for_the_player() {
        assert_eq!(key_name(KeyCode::Key1), "1");
        assert_eq!(key_name(KeyCode::Kp2), "num 2");
        assert_eq!(key_name(KeyCode::Up), "Up");
    }
}
