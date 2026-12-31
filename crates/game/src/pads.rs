// SPDX-License-Identifier: GPL-3.0-or-later
//! Reads the pads that are plugged in, whichever the player holds, and tells whether it is one
//! they play with: what they used last.

use game::pad::{Hand, Pad, Seen};
use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::EventHandler;
use macroquad::prelude::*;

#[cfg(feature = "gamepad")]
use plugged::Plugged;

/// How far the mouse has to go in a frame to be what the player uses, in pixels: a table that
/// shakes is not a hand.
const A_HAND: f32 = 2.0;

/// Whether the window is the one in front: the system gives it the mouse and the keyboard only
/// then, but the pads always.
struct Front {
    subscriber: usize,
    is_it: bool,
}

impl Default for Front {
    fn default() -> Self {
        Self { subscriber: register_input_subscriber(), is_it: true }
    }
}

impl Front {
    fn is_it(&mut self) -> bool {
        repeat_all_miniquad_input(self, self.subscriber);
        self.is_it
    }
}

impl EventHandler for Front {
    fn update(&mut self) {}
    fn draw(&mut self) {}
    fn window_minimized_event(&mut self) {
        self.is_it = false;
    }
    fn window_restored_event(&mut self) {
        self.is_it = true;
    }
}

/// The pads, and what the player holds.
#[derive(Default)]
pub struct Pads {
    plugged: Plugged,
    front: Front,
    hand: Hand,
    /// Where the mouse was last frame.
    mouse: Option<Vec2>,
}

impl Pads {
    /// What is asked of the pad this frame.
    pub fn frame(&mut self) -> Pad {
        let (pad, uses_it) = self.plugged.read();
        let mouse: Vec2 = mouse_position().into();
        let moved = self.mouse.replace(mouse).is_some_and(|last| last.distance(mouse) > A_HAND);
        let clicked = [MouseButton::Left, MouseButton::Right, MouseButton::Middle].map(is_mouse_button_pressed);
        let uses_another = moved || clicked.contains(&true) || get_last_key_pressed().is_some();
        let is_in_front = self.front.is_it();
        let was_held = self.hand.holds_a_pad();
        let seen = Seen { is_there: pad.is_there, uses_it, uses_another, is_in_front };
        let (is_held, is_lost) = self.hand.sees(seen);
        if is_held != was_held {
            show_mouse(!is_held);
        }
        // Behind another window, it plays another game.
        let pad = if is_in_front { pad } else { Pad { is_there: pad.is_there, maker: pad.maker, ..Pad::default() } };
        Pad { is_held, is_lost, ..pad }
    }
}

/// Without a library to read them: none.
#[cfg(not(feature = "gamepad"))]
#[derive(Default)]
struct Plugged;

#[cfg(not(feature = "gamepad"))]
impl Plugged {
    fn read(&mut self) -> (Pad, bool) {
        (Pad::default(), false)
    }
}

#[cfg(feature = "gamepad")]
mod plugged {
    use game::pad::{Maker, Pad, PadButton, StickAsCross, Ways, leaning, maker, set_maker, way_of_the_kernel};
    use gilrs::{Axis, Button, EventType, GamepadId, Gilrs, GilrsBuilder};
    use std::time::{Duration, Instant};

    /// The pads the system knows, and the one used last.
    pub struct Plugged {
        /// None when the system lets nobody read them.
        pads: Option<Gilrs>,
        used: Option<GamepadId>,
        /// When that one was last touched.
        since: Option<Instant>,
        stick: StickAsCross,
        /// Its cross, as it is held.
        cross: Ways,
    }

    /// One has to be left alone for so long before another takes its place: some programs show the
    /// system a second one that repeats the first.
    const LEFT_ALONE: Duration = Duration::from_millis(500);

    /// How far down a trigger fires, and lets go: before its end, but not for a finger that rests on it.
    const FIRES: f32 = 0.35;
    const LETS_GO: f32 = 0.25;

    impl Default for Plugged {
        fn default() -> Self {
            let pads = GilrsBuilder::new().set_axis_to_btn(FIRES, LETS_GO).with_force_feedback(false).build();
            let pads = pads.inspect_err(|e| eprintln!("game: no pad can be read: {e}")).ok();
            Self { pads, used: None, since: None, stick: StickAsCross::default(), cross: Ways::default() }
        }
    }

    impl Plugged {
        /// What is asked of the one used last, and whether one was used this frame.
        pub fn read(&mut self) -> (Pad, bool) {
            let mut pad = Pad::default();
            let Some(pads) = &mut self.pads else { return (pad, false) };
            let mut is_used = false;
            while let Some(event) = pads.next_event() {
                if let EventType::ButtonReleased(button, code) = event.event
                    && self.used == Some(event.id)
                    && let Some(way) = way_of(button, code.into_u32())
                {
                    self.cross[way] = false;
                }
                let uses = match event.event {
                    EventType::ButtonPressed(..) => true,
                    // Pushed on purpose: one that is worn never stops trembling.
                    EventType::AxisChanged(axis, far, _) => STICKS.contains(&axis) && far.abs() > 0.5,
                    _ => false,
                };
                if !uses {
                    continue;
                }
                if self.used != Some(event.id) {
                    if self.used.is_some() && self.since.is_some_and(|at| at.elapsed() < LEFT_ALONE) {
                        continue;
                    }
                    (self.used, self.cross) = (Some(event.id), Ways::default());
                    set_maker(Maker::of_vendor(pads.gamepad(event.id).vendor_id()));
                }
                (self.since, is_used) = (Some(Instant::now()), true);
                if let EventType::ButtonPressed(button, code) = event.event {
                    pad.menu |= button == Button::Select;
                    if let Some(way) = way_of(button, code.into_u32()) {
                        (pad.cross_pressed[way], self.cross[way]) = (true, true);
                        continue;
                    }
                    if let Some(k) = PadButton::ALL.iter().position(|&b| read_as(b) == button) {
                        pad.pressed[k] = true;
                    }
                }
            }
            pad.maker = maker();
            pad.is_there = pads.gamepads().next().is_some();
            let Some(it) = self.used.and_then(|id| pads.connected_gamepad(id)) else {
                // Unplugged: until another one is used, or this one again.
                let was = self.used.take();
                pad.is_there &= was.is_none();
                return (pad, is_used);
            };
            let stick = |x, y| (it.value(x), -it.value(y));
            let left = stick(Axis::LeftStickX, Axis::LeftStickY);
            pad.left = leaning(left);
            pad.right = leaning(stick(Axis::RightStickX, Axis::RightStickY));
            pad.stick_pressed = self.stick.read(left);
            pad.stick = self.stick.held();
            pad.cross = self.cross;
            pad.held = PadButton::ALL.map(|b| it.is_pressed(read_as(b)));
            (pad, is_used)
        }
    }

    const CROSS: [Button; 4] = [Button::DPadUp, Button::DPadDown, Button::DPadLeft, Button::DPadRight];

    const STICKS: [Axis; 4] = [Axis::LeftStickX, Axis::LeftStickY, Axis::RightStickX, Axis::RightStickY];

    /// Which way of the cross a button is, if it is one.
    fn way_of(button: Button, code: u32) -> Option<usize> {
        way_of_the_kernel(code).or_else(|| CROSS.iter().position(|&b| b == button))
    }

    /// What the library calls a button: a bumper is a trigger there, and a trigger the second one.
    fn read_as(button: PadButton) -> Button {
        match button {
            PadButton::South => Button::South,
            PadButton::East => Button::East,
            PadButton::West => Button::West,
            PadButton::North => Button::North,
            PadButton::LeftBumper => Button::LeftTrigger,
            PadButton::RightBumper => Button::RightTrigger,
            PadButton::LeftTrigger => Button::LeftTrigger2,
            PadButton::RightTrigger => Button::RightTrigger2,
            PadButton::Start => Button::Start,
            PadButton::LeftStick => Button::LeftThumb,
            PadButton::RightStick => Button::RightThumb,
        }
    }

    /// What a pad one holds does to the game, told: `cargo test -p game what_it_reads -- --ignored --nocapture`.
    #[test]
    #[ignore = "a tool: it tells what is done to a pad, for ten seconds"]
    fn what_it_reads() {
        let mut plugged = Plugged::default();
        let mut last = Pad::default();
        for _ in 0..600 {
            let (pad, is_used) = plugged.read();
            if pad != last {
                let on = |all: &[bool]| (0..all.len()).filter(|&k| all[k]).collect::<Vec<_>>();
                let named = |all: &[bool]| on(all).into_iter().map(|k| PadButton::ALL[k]).collect::<Vec<_>>();
                println!(
                    "there {}, used {is_used}, sticks {:.2?} {:.2?}, cross {:?} pressed {:?}, as one {:?}, held {:?} pressed {:?}, menu {}",
                    pad.is_there,
                    pad.left,
                    pad.right,
                    on(&pad.cross),
                    on(&pad.cross_pressed),
                    on(&pad.stick_pressed),
                    named(&pad.held),
                    named(&pad.pressed),
                    pad.menu
                );
            }
            last = pad;
            std::thread::sleep(std::time::Duration::from_millis(16));
        }
    }
}
