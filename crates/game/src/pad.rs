// SPDX-License-Identifier: GPL-3.0-or-later
//! The buttons of a pad the player can choose for each action (see `Settings::buttons`), what
//! each maker calls them, and what is asked of a pad in a frame. Which device it is read from
//! is the frontend's business.

use std::sync::atomic::{AtomicU8, Ordering};

use crate::keys::{Action, Bindings, Pressed};
use crate::lang::{text, text_with};

/// A button of a pad, by its place. The sticks, the cross and Select (the menu) are not among
/// them: they always do the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadButton {
    South,
    East,
    West,
    North,
    /// Over each trigger.
    LeftBumper,
    RightBumper,
    LeftTrigger,
    RightTrigger,
    Start,
    /// A stick, pressed down.
    LeftStick,
    RightStick,
}

impl PadButton {
    pub const ALL: [PadButton; 11] = [
        PadButton::South,
        PadButton::East,
        PadButton::West,
        PadButton::North,
        PadButton::LeftBumper,
        PadButton::RightBumper,
        PadButton::LeftTrigger,
        PadButton::RightTrigger,
        PadButton::Start,
        PadButton::LeftStick,
        PadButton::RightStick,
    ];

    /// What its maker prints on it.
    fn printed(self, maker: Maker) -> &'static str {
        use PadButton::*;
        let of = |xbox, playstation, nintendo| match maker {
            Maker::Xbox => xbox,
            Maker::PlayStation => playstation,
            Maker::Nintendo => nintendo,
        };
        match self {
            South => of("A", text("pad.cross"), "B"),
            East => of("B", text("pad.circle"), "A"),
            West => of("X", text("pad.square"), "Y"),
            North => of("Y", text("pad.triangle"), "X"),
            LeftBumper => of("LB", "L1", "L"),
            RightBumper => of("RB", "R1", "R"),
            LeftTrigger => of("LT", "L2", "ZL"),
            RightTrigger => of("RT", "R2", "ZR"),
            Start => of("Start", "Options", "+"),
            LeftStick => of("LS", "L3", "LS"),
            RightStick => of("RS", "R3", "RS"),
        }
    }
}

/// Who made the pad, for the names of its buttons: those of an Xbox's are the most common, and
/// said of any other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Maker {
    #[default]
    Xbox,
    PlayStation,
    Nintendo,
}

impl Maker {
    /// By the number it has among all makers of USB devices.
    pub fn of_vendor(vendor: Option<u16>) -> Self {
        match vendor {
            Some(0x054c) => Maker::PlayStation,
            Some(0x057e) => Maker::Nintendo,
            _ => Maker::Xbox,
        }
    }
}

static MAKER: AtomicU8 = AtomicU8::new(Maker::Xbox as u8);

/// Names the buttons as this maker does from now on.
pub fn set_maker(maker: Maker) {
    MAKER.store(maker as u8, Ordering::Relaxed);
}

/// Whose names the buttons have.
pub fn maker() -> Maker {
    let made = MAKER.load(Ordering::Relaxed);
    [Maker::Xbox, Maker::PlayStation, Maker::Nintendo].into_iter().find(|&m| m as u8 == made).unwrap_or_default()
}

/// The button that always opens the menu, as the player reads it.
pub fn menu_button() -> &'static str {
    match maker() {
        Maker::Xbox => "Select",
        Maker::PlayStation => "Share",
        Maker::Nintendo => "-",
    }
}

/// The buttons of each action.
pub type Buttons = Bindings<PadButton>;

impl Pressed for PadButton {
    const FAMILY: &'static str = "pad.";
    const ALL: &'static [Self] = &PadButton::ALL;

    fn id(self) -> String {
        format!("{self:?}")
    }

    fn named(name: &str) -> Option<Self> {
        PadButton::ALL.into_iter().find(|b| b.id() == name)
    }

    fn name(self) -> String {
        self.printed(maker()).to_owned()
    }
}

impl Default for Buttons {
    /// Each trigger its cannon. The bomb and the action are under the thumb (user's choice), and
    /// on the bumpers too, for who does not want to let go of the stick that aims.
    fn default() -> Self {
        use PadButton::*;
        let mut of = [const { Vec::new() }; Action::ALL.len()];
        for (action, buttons) in [
            (Action::FireLeft, vec![LeftTrigger]),
            (Action::FireRight, vec![RightTrigger]),
            (Action::Bomb, vec![South, LeftBumper]),
            (Action::Act, vec![East, RightBumper]),
            (Action::Pause, vec![Start]),
            (Action::Restart, vec![North]),
        ] {
            of[action.index()] = buttons;
        }
        Self::new(of)
    }
}

impl Buttons {
    /// The help of the game for who holds a pad, on two lines, as `Keys::help`.
    pub fn help(&self, adventure: bool) -> [String; 2] {
        let [left, both, right] = crate::colors::level_names();
        let of = |line, action| text_with(line, &[("key", &self.text(action))]);
        let mut first = vec![text_with("pad.moves", &[("bomb", &self.text(Action::Bomb))])];
        if adventure {
            first.push(of("help.act", Action::Act));
        }
        first.push(of("help.pause", Action::Pause));
        first.push(of(if adventure { "help.checkpoint" } else { "help.restart" }, Action::Restart));
        // Those that have none at first.
        if !self.of(Action::Mute).is_empty() {
            first.push(of("help.music", Action::Mute));
        }
        first.push(text_with("pad.menu", &[("menu", &menu_button())]));
        let together = match self.of(Action::FireBoth) {
            [] => String::new(),
            _ => format!(" ({})", self.text(Action::FireBoth)),
        };
        let fire = text_with(
            "pad.fire",
            &[
                ("left", &left),
                ("both", &both),
                ("right", &right),
                ("left_key", &self.text(Action::FireLeft)),
                ("right_key", &self.text(Action::FireRight)),
            ],
        );
        [first.join("   "), fire + &together]
    }
}

/// A line of help that names the buttons of the menus: the one that chooses, the one that goes
/// back, the one that opens the menu.
pub fn menu_line(key: &'static str) -> String {
    let (ok, back) = (PadButton::South.name(), PadButton::East.name());
    let said = text(key).replace("{ok}", &ok).replace("{back}", &back).replace("{menu}", menu_button());
    debug_assert!(!said.contains('{'), "{key} asks for more: {said}");
    said
}

/// Nearer its middle than that share of its way, a stick is said to be let go: worn ones do not
/// come back to it, and one let go of swings past it.
const LET_GO: f32 = 0.3;

/// The way a stick leans, however far; (0, 0) when it is let go. Down is positive, as on the map.
pub fn leaning((x, y): (f32, f32)) -> (f32, f32) {
    let far = x.hypot(y);
    if !far.is_finite() || far < LET_GO { (0.0, 0.0) } else { (x / far, y / far) }
}

/// Up, down, left, right: a cross, or a stick used as one.
pub type Ways = [bool; 4];

/// The kernel's own names for a cross made of four buttons, in the order of `Ways`; and that it
/// is buttons they are of.
const CROSS_KEYS: std::ops::RangeInclusive<u32> = 0x1_0220..=0x1_0223;

/// Which way of the cross the kernel of Linux says was pressed, whatever a table of known pads
/// makes of it: those written before the kernel had names for them turn the cross of some.
pub fn way_of_the_kernel(code: u32) -> Option<usize> {
    (cfg!(target_os = "linux") && CROSS_KEYS.contains(&code)).then(|| (code - CROSS_KEYS.start()) as usize)
}

/// A stick used as a cross: far enough one way, it is pressed that way, until it comes back.
#[derive(Clone, Copy, Debug, Default)]
pub struct StickAsCross {
    held: Option<usize>,
}

impl StickAsCross {
    /// Presses beyond this share of its way, and lets go under that one.
    const PRESSES: f32 = 0.6;
    const LETS_GO: f32 = 0.4;

    /// The way it is held.
    pub fn held(&self) -> Ways {
        [0, 1, 2, 3].map(|way| self.held == Some(way))
    }

    /// The way just pressed, if one was.
    pub fn read(&mut self, (x, y): (f32, f32)) -> Ways {
        let along = [-y, y, -x, x];
        if self.held.is_some_and(|way| along[way] < Self::LETS_GO) {
            self.held = None;
        }
        let far = (0..4).filter(|&way| along[way] > Self::PRESSES).max_by(|&a, &b| along[a].total_cmp(&along[b]));
        let mut pressed = [false; 4];
        if let Some(way) = far.filter(|_| self.held.is_none()) {
            self.held = Some(way);
            pressed[way] = true;
        }
        pressed
    }
}

/// What the player did in a frame, for `Hand`.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// A pad is plugged in, and was used.
    pub is_there: bool,
    pub uses_it: bool,
    /// The mouse or the keyboard was.
    pub uses_another: bool,
    /// The window is the one in front.
    pub is_in_front: bool,
}

/// What the player holds: a pad, or the mouse and the keyboard.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hand {
    holds_a_pad: bool,
    was_in_front: bool,
}

impl Hand {
    pub fn holds_a_pad(&self) -> bool {
        self.holds_a_pad
    }

    /// Whether they hold a pad now, and whether it just stopped saying anything.
    pub fn sees(&mut self, seen: Seen) -> (bool, bool) {
        let had = self.holds_a_pad;
        let went_behind = std::mem::replace(&mut self.was_in_front, seen.is_in_front) && !seen.is_in_front;
        if !seen.is_there {
            self.holds_a_pad = false;
        } else if seen.is_in_front {
            // Behind another window, it plays another game.
            self.holds_a_pad = seen.uses_it || had && !seen.uses_another;
        }
        (self.holds_a_pad, had && (went_behind || !seen.is_there))
    }
}

/// What is asked of the pad this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pad {
    /// One is plugged in.
    pub is_there: bool,
    /// It is what the player holds: what they last used, over the mouse and the keyboard.
    pub is_held: bool,
    pub maker: Maker,
    /// It was, and it says nothing more: unplugged, its battery empty, or another window came
    /// in front.
    pub is_lost: bool,
    /// The way each stick leans (see `leaning`).
    pub left: (f32, f32),
    pub right: (f32, f32),
    /// The cross: held, and pressed during this frame.
    pub cross: Ways,
    pub cross_pressed: Ways,
    /// The same for the left stick, as a cross.
    pub stick: Ways,
    pub stick_pressed: Ways,
    /// Each button, by its place in `PadButton::ALL`: held, and pressed during this frame.
    pub held: [bool; PadButton::ALL.len()],
    pub pressed: [bool; PadButton::ALL.len()],
    /// Select was pressed during this frame.
    pub menu: bool,
}

impl Pad {
    /// Whether a button of `action` is held, or was pressed during this frame.
    pub fn holds(&self, buttons: &Buttons, action: Action) -> bool {
        buttons.of(action).iter().any(|&b| self.held[b as usize] || self.pressed[b as usize])
    }

    /// Whether a button of `action` was pressed during this frame.
    pub fn presses(&self, buttons: &Buttons, action: Action) -> bool {
        buttons.of(action).iter().any(|&b| self.pressed[b as usize])
    }

    /// Whether this button was pressed during this frame.
    pub fn has_pressed(&self, button: PadButton) -> bool {
        self.pressed[button as usize]
    }

    /// The first button pressed during this frame, to choose one in the settings.
    pub fn any_pressed(&self) -> Option<PadButton> {
        PadButton::ALL.into_iter().find(|&b| self.has_pressed(b))
    }

    /// The way it moves: the left stick, or the cross.
    pub fn moves(&self) -> (f32, f32) {
        if self.left != (0.0, 0.0) {
            return self.left;
        }
        let [up, down, left, right] = self.cross.map(|held| held as i32 as f32);
        (right - left, down - up)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_is_in_its_place_and_reads_back() {
        assert!(PadButton::ALL.iter().enumerate().all(|(k, &b)| b as usize == k));
        assert!(PadButton::ALL.iter().all(|&b| PadButton::named(&b.id()) == Some(b)));
        let mut buttons = Buttons::default();
        buttons.bind(Action::Bomb, PadButton::East);
        assert_eq!(buttons.of(Action::Act), [PadButton::RightBumper], "a button does one thing");
        let mut read = Buttons::default();
        for line in buttons.to_text().lines() {
            let (k, v) = line.split_once('=').unwrap();
            read.read_line(k.trim(), v.trim());
        }
        assert_eq!(read, buttons);
    }

    #[test]
    fn each_maker_has_names_of_its_own_and_none_twice() {
        for maker in [Maker::Xbox, Maker::PlayStation, Maker::Nintendo] {
            let names = PadButton::ALL.map(|b| b.printed(maker));
            assert!((0..names.len()).all(|k| !names[..k].contains(&names[k])), "{maker:?}: {names:?}");
        }
        assert_eq!(Maker::of_vendor(Some(0x054c)), Maker::PlayStation);
        assert_eq!((Maker::of_vendor(Some(0x045e)), Maker::of_vendor(None)), (Maker::Xbox, Maker::Xbox));
    }

    #[test]
    fn a_stick_let_go_does_not_drift() {
        assert_eq!(leaning((0.2, -0.2)), (0.0, 0.0));
        assert_eq!(leaning((f32::NAN, 0.0)), (0.0, 0.0));
        let (x, y) = leaning((0.0, -1.0));
        assert_eq!((x, y), (0.0, -1.0));
        // In a corner of its box, no longer than one; and the way it leans is kept.
        let (x, y) = leaning((1.0, 1.0));
        assert!((x.hypot(y) - 1.0).abs() < 1e-5 && (x - y).abs() < 1e-6);
    }

    #[test]
    fn a_stick_pushed_once_moves_once_in_a_menu() {
        let mut stick = StickAsCross::default();
        let down = [false, true, false, false];
        assert_eq!(stick.read((0.0, 0.5)), [false; 4]);
        assert_eq!(stick.read((0.1, 0.9)), down);
        assert_eq!(stick.read((0.1, 1.0)), [false; 4], "held");
        assert_eq!(stick.read((0.0, 0.5)), [false; 4], "trembling");
        assert_eq!(stick.read((0.0, 0.9)), [false; 4]);
        stick.read((0.0, 0.0));
        assert_eq!(stick.read((0.0, 0.9)), down, "again");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_cross_is_the_one_of_the_kernel() {
        // BTN_DPAD_UP, DOWN, LEFT, RIGHT of linux/input-event-codes.h, under EV_KEY.
        let ways = [0x220, 0x221, 0x222, 0x223].map(|code| way_of_the_kernel(1 << 16 | code));
        assert_eq!(ways, [Some(0), Some(1), Some(2), Some(3)]);
        // BTN_SOUTH; a hat, that is an axis.
        assert_eq!((way_of_the_kernel(1 << 16 | 0x130), way_of_the_kernel(3 << 16 | 0x10)), (None, None));
    }

    #[test]
    fn the_cross_moves_when_the_stick_is_let_go() {
        let mut pad = Pad { cross: [true, false, false, true], ..Pad::default() };
        assert_eq!(pad.moves(), (1.0, -1.0));
        pad.left = (-0.5, 0.0);
        assert_eq!(pad.moves(), (-0.5, 0.0));
    }

    #[test]
    fn what_was_used_last_is_what_one_holds() {
        let still = Seen { is_there: true, uses_it: false, uses_another: false, is_in_front: true };
        let used = Seen { uses_it: true, ..still };
        let mut hand = Hand::default();
        assert_eq!(hand.sees(still), (false, false), "plugged in, no more");
        assert_eq!(hand.sees(used), (true, false));
        assert_eq!(hand.sees(still), (true, false));
        assert_eq!(hand.sees(Seen { uses_another: true, ..still }), (false, false));
        // Unplugged in use: said once.
        hand.sees(used);
        let gone = Seen { is_there: false, ..still };
        assert_eq!((hand.sees(gone), hand.sees(gone)), ((false, true), (false, false)));
        assert_eq!(hand.sees(still), (false, false), "back, but not used yet");
        // Another window comes in front, where the pad goes on being used.
        hand.sees(used);
        let behind = Seen { is_in_front: false, ..used };
        assert_eq!((hand.sees(behind), hand.sees(behind)), ((true, true), (true, false)));
        assert_eq!(hand.sees(still), (true, false), "as it was");
    }

    #[test]
    fn no_action_loses_its_last_button() {
        let mut buttons = Buttons::default();
        buttons.bind(Action::FireBoth, PadButton::Start);
        assert_eq!(buttons.of(Action::Pause), [PadButton::West], "the first that did nothing");
        buttons.bind(Action::Mute, PadButton::RightStick);
        let [first, fire] = buttons.help(false);
        assert!(first.contains("RS ") && fire.contains("(Start)"), "{first}, {fire}");
    }

    #[test]
    fn its_help_names_all_one_can_do() {
        let [first, fire] = Buttons::default().help(true);
        for said in ["A/LB", "B/RB", "Start", "Y ", "Select"] {
            assert!(first.contains(said), "{said}: {first}");
        }
        assert!(fire.contains("LT") && fire.contains("RT"), "{fire}");
        assert!(!menu_line("pad.settings_footer").contains('{'));
    }
}
