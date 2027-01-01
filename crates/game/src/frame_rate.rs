// SPDX-License-Identifier: GPL-3.0-or-later
//! How many frames a second the game draws: an average, still long enough to be read; and the most it
//! may draw, for who wants a cooler or a quieter computer.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// The most frames a second that the settings offer: as many as the screen shows, first.
pub const LIMITS: [Option<u32>; 4] = [None, Some(120), Some(60), Some(30)];

/// Averaged over the last so many seconds.
const OVER: f32 = 1.0;
/// The number shown changes once in so many seconds.
const CHANGES_EVERY: f32 = 0.5;

/// The frames of the last second.
#[derive(Default)]
pub struct FrameRate {
    /// How long each took, in seconds, the oldest first.
    frames: VecDeque<f32>,
    /// Since the number shown changed.
    since: f32,
    shown: Option<u32>,
}

impl FrameRate {
    /// Counts a frame that took so long, in seconds.
    pub fn count(&mut self, took: f32) {
        // A long stop is one slow second, and the clock of the system may be set back.
        let took = took.clamp(0.0, OVER);
        self.frames.push_back(took);
        let mut all: f32 = self.frames.iter().sum();
        // The least that makes a second.
        while let Some(first) = self.frames.front().filter(|&&first| all - first >= OVER) {
            all -= first;
            self.frames.pop_front();
        }
        self.since += took;
        if all > 0.0 && (self.shown.is_none() || self.since >= CHANGES_EVERY) {
            self.shown = Some((self.frames.len() as f32 / all).round() as u32);
            self.since = 0.0;
        }
    }

    /// Frames a second, once one was counted.
    pub fn shown(&self) -> Option<u32> {
        self.shown
    }
}

/// Holds the game back to so many frames a second.
#[derive(Default)]
pub struct Limiter {
    /// When the next frame is due.
    due: Option<Instant>,
}

impl Limiter {
    /// Waits for the next frame to be due, if there is a limit.
    pub fn wait(&mut self, limit: Option<u32>) {
        let wait = self.holds_for(limit, Instant::now());
        if wait > Duration::ZERO {
            std::thread::sleep(wait);
        }
    }

    /// How long to wait from `now` on. One late frame does not hurry the next ones.
    fn holds_for(&mut self, limit: Option<u32>, now: Instant) -> Duration {
        let Some(limit) = limit else {
            self.due = None;
            return Duration::ZERO;
        };
        let each = Duration::from_secs(1) / limit.max(1);
        let due = self.due.filter(|&due| due + each > now).unwrap_or(now);
        self.due = Some(due + each);
        due.saturating_duration_since(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_is_held_and_one_late_frame_hurries_nobody() {
        let (mut limiter, start) = (Limiter::default(), Instant::now());
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut now = at(0);
        // Frames of 3 ms each, at 50 a second.
        for _ in 0..50 {
            now += Duration::from_millis(3);
            now += limiter.holds_for(Some(50), now);
        }
        let took = (now - start).as_millis();
        assert!((970..=1010).contains(&took), "{took} ms for 50 frames");
        // One that took long, then no two at once.
        now += Duration::from_millis(500);
        assert_eq!(limiter.holds_for(Some(50), now), Duration::ZERO);
        assert!(limiter.holds_for(Some(50), now + Duration::from_millis(3)) >= Duration::from_millis(16));
        assert_eq!(limiter.holds_for(None, now), Duration::ZERO);
    }

    #[test]
    fn frames_of_all_lengths_give_one_steady_number() {
        let mut rate = FrameRate::default();
        assert_eq!(rate.shown(), None);
        // 60 a second, one in two late.
        let mut said = Vec::new();
        for k in 0..600 {
            rate.count(if k % 2 == 0 { 0.012 } else { 1.0 / 30.0 - 0.012 });
            said.push(rate.shown().expect("a number"));
        }
        assert!(said[120..].iter().all(|n| (59..=61).contains(n)), "{said:?}");
    }

    #[test]
    fn it_changes_twice_a_second_and_forgets_what_is_older_than_one() {
        let mut rate = FrameRate::default();
        (0..240).for_each(|_| rate.count(1.0 / 120.0));
        assert_eq!(rate.shown(), Some(120));
        let mut said = vec![120];
        for _ in 0..60 {
            rate.count(1.0 / 30.0);
            said.push(rate.shown().expect("a number"));
        }
        assert_eq!(said.last(), Some(&30));
        said.dedup();
        assert!(said.len() <= 4, "{said:?}");
        // A long stop, then as before.
        rate.count(5.0);
        (0..90).for_each(|_| rate.count(1.0 / 60.0));
        assert_eq!(rate.shown(), Some(60));
        // The clock set back an hour does not freeze it.
        rate.count(-3600.0);
        (0..90).for_each(|_| rate.count(1.0 / 30.0));
        assert_eq!(rate.shown(), Some(30));
    }
}
