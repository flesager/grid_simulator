// SPDX-License-Identifier: GPL-3.0-or-later
//! The music's way out of the game. The game only drops messages into a queue
//! and never waits; the music is computed elsewhere, on the sound card's own
//! thread (see `card`).
//!
//! Without a sound card, with one that fails, hangs or is pulled out, or built
//! without the `sound` feature, the game goes on without music.

use std::sync::mpsc::{Receiver, SyncSender};

use music::{Accent, Moment, Scene};

use crate::soundtrack::Soundtrack;

#[cfg(feature = "sound")]
mod card;
#[cfg(not(feature = "sound"))]
mod card {
    //! No sound: a card that never comes.
    pub fn start() -> super::Cards {
        std::sync::mpsc::channel().1
    }
}

/// Messages that can wait for the card: more than a second of a busy game.
#[cfg(any(test, feature = "sound"))]
const QUEUE: usize = 512;

/// Where the queue of each card that opens is given to the game.
type Cards = Receiver<SyncSender<Message>>;

/// What the music is told.
#[cfg_attr(not(feature = "sound"), allow(dead_code))]
enum Message {
    Moment(Moment),
    Accent(Accent),
    Volume(f32),
}

/// The music, as the game sees it.
#[derive(Default)]
pub struct Audio {
    /// The cards that open, once there was something to hear.
    cards: Option<Cards>,
    /// The queue of the card that plays, if any.
    queue: Option<SyncSender<Message>>,
    /// The volume it was last told.
    volume: Option<f32>,
}

impl Audio {
    /// Tells the music how things stand in the `game`, if there is one, on the
    /// `scene` that shows, at a `volume` from 0 to 1. To call each frame; never
    /// waits. The sound card is only opened once there is something to hear.
    pub fn frame(&mut self, game: Option<&mut Soundtrack>, scene: Scene, volume: f32) {
        if self.cards.is_none() && volume > 0.0 {
            self.cards = Some(card::start());
        }
        if let Some(queue) = self.cards.as_ref().and_then(|c| c.try_iter().last()) {
            (self.queue, self.volume) = (Some(queue), None);
        }
        // A full queue is a card that stopped: what it misses is lost.
        let tell = |message| self.queue.as_ref().is_some_and(|q| q.try_send(message).is_ok());
        if self.volume != Some(volume) && tell(Message::Volume(volume)) {
            self.volume = Some(volume);
        }
        let Some(game) = game else {
            tell(Message::Moment(Moment::default()));
            return;
        };
        tell(Message::Moment(game.moment(scene)));
        for accent in game.accents() {
            tell(Message::Accent(accent));
        }
    }
}

impl Audio {
    /// Something happened outside of a game: in a menu.
    pub fn accent(&mut self, accent: Accent) {
        if let Some(queue) = &self.queue {
            let _ = queue.try_send(Message::Accent(accent));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::{channel, sync_channel};

    #[test]
    fn a_silent_volume_opens_no_sound_card() {
        let mut audio = Audio::default();
        audio.frame(None, Scene::Menu, 0.0);
        assert!(audio.cards.is_none());
    }

    #[test]
    fn a_card_that_stopped_never_holds_the_game() {
        let (queue, messages) = sync_channel(QUEUE);
        let mut audio = Audio { cards: Some(channel().1), queue: Some(queue), volume: None };
        // An hour of frames that nobody takes, then a card that is gone.
        for _ in 0..200_000 {
            audio.frame(Some(&mut Soundtrack::default()), Scene::Play, 0.5);
        }
        assert_eq!(messages.try_iter().count(), QUEUE);
        drop(messages);
        audio.frame(None, Scene::Menu, 0.2);
        assert_eq!(audio.volume, Some(0.5), "not told");
    }
}
