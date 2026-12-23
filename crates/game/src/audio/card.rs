// SPDX-License-Identifier: GPL-3.0-or-later
//! The sound card. A thread of its own opens it and keeps it open; the card's
//! callback computes the music as it needs it (a small share of a core: see
//! `music`), and reads what the game tells it. It never waits for the game,
//! but for the instant a message takes to be written.

use std::sync::mpsc::{Receiver, Sender, SyncSender, channel, sync_channel};
use std::time::{Duration, Instant};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, ErrorKind, FromSample, SampleFormat, SizedSample, StreamConfig, SupportedBufferSize};
use music::Music;

use super::{Cards, Message, QUEUE};

/// Frames the card asks for at a time, if it can: two of these wait ahead, 20
/// ms, for a shot to be heard as it leaves. A machine too busy for that gets
/// twice as many, once the card ran dry `HICCUPS` times within a stretch.
const PERIOD: u32 = 512;
const SAFE_PERIOD: u32 = 1024;
const HICCUPS: u32 = 4;
/// How long to wait before trying a card that failed again: at first, twice as
/// long each time, and at most. It never gives up: a headset may come back.
const RETRY: Duration = Duration::from_secs(2);
const RETRY_AT_MOST: Duration = Duration::from_secs(60);
/// A card that played this long worked: its failure is a new one.
const WORKED: Duration = Duration::from_secs(30);
/// A card this far ahead of the clock plays nothing for real (ALSA's `null`):
/// it would have a core compute music for nobody.
const TOO_FAR_AHEAD: Duration = Duration::from_secs(3);
/// How long a card is timed before the count starts again.
const STRETCH: Duration = Duration::from_secs(60);

/// Starts the thread that keeps the sound card open.
pub(super) fn start() -> Cards {
    let (cards, opened) = channel();
    let thread = std::thread::Builder::new().name("music".to_owned());
    if let Err(e) = thread.spawn(move || keep_playing(&cards)) {
        eprintln!("game: no music: {e}");
    }
    opened
}

fn keep_playing(cards: &Sender<SyncSender<Message>>) {
    let (mut failures, mut period) = (0, PERIOD);
    loop {
        let start = Instant::now();
        let error = match open(cards, period) {
            // Until the card fails, or for ever.
            Ok((stream, failed)) => {
                let error = failed.recv();
                drop(stream);
                let Ok(error) = error else { return };
                error
            }
            Err(e) => e,
        };
        if error.kind() == ErrorKind::Xrun && period < SAFE_PERIOD {
            // It works, but for being late: again at once, further ahead.
            period = SAFE_PERIOD;
            continue;
        }
        if start.elapsed() > WORKED {
            failures = 0;
        }
        if failures == 0 {
            eprintln!("game: no music for now: {}", first_line(&error.to_string()));
        }
        std::thread::sleep(wait_before_retry(failures));
        failures += 1;
    }
}

/// How long to wait after so many failures in a row, this one aside.
fn wait_before_retry(failures: u32) -> Duration {
    RETRY.saturating_mul(2u32.saturating_pow(failures)).min(RETRY_AT_MOST)
}

fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or_default()
}

/// The sound card playing, and where it says it failed.
type Playing = (cpal::Stream, Receiver<cpal::Error>);

/// Opens the default sound card, and gives its queue to the game.
fn open(cards: &Sender<SyncSender<Message>>, period: u32) -> Result<Playing, cpal::Error> {
    // ALSA writes what goes wrong to the terminal, several lines at each try:
    // to a buffer instead, for this thread, emptied each time.
    #[cfg(target_os = "linux")]
    let _ = alsa::Output::local_error_handler();
    // Not `default_host`, which panics when it finds none.
    let host = cpal::host_from_id(*cpal::ALL_HOSTS.first().ok_or(ErrorKind::HostUnavailable)?)?;
    let device = host.default_output_device().ok_or(ErrorKind::DeviceNotAvailable)?;
    let supported = device.default_output_config()?;
    let mut config: StreamConfig = supported.config();
    if let SupportedBufferSize::Range { min, max } = *supported.buffer_size()
        && (min..=max).contains(&period)
    {
        config.buffer_size = BufferSize::Fixed(period);
    }
    let format = supported.sample_format();
    let (playing, queue) = run_as(&device, format, config).or_else(|_| {
        // As the card likes it, then.
        config.buffer_size = BufferSize::Default;
        run_as(&device, format, config)
    })?;
    // The game may be gone: then nobody listens any more.
    let _ = cards.send(queue);
    Ok(playing)
}

/// Plays the samples as the card wants them written.
fn run_as(
    device: &cpal::Device,
    format: SampleFormat,
    config: StreamConfig,
) -> Result<(Playing, SyncSender<Message>), cpal::Error> {
    match format {
        SampleFormat::F32 => run::<f32>(device, config),
        SampleFormat::I16 => run::<i16>(device, config),
        SampleFormat::U16 => run::<u16>(device, config),
        SampleFormat::I32 => run::<i32>(device, config),
        SampleFormat::U8 => run::<u8>(device, config),
        SampleFormat::F64 => run::<f64>(device, config),
        _ => Err(ErrorKind::UnsupportedConfig.into()),
    }
}

fn run<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
) -> Result<(Playing, SyncSender<Message>), cpal::Error> {
    let (queue, messages) = sync_channel(QUEUE);
    let (failed, failures) = channel();
    let too_fast = failed.clone();
    let channels = usize::from(config.channels.max(1));
    let quick = matches!(config.buffer_size, BufferSize::Fixed(PERIOD));
    let mut music = Music::new(crate::clock_seed(), config.sample_rate);
    // Silent until told how loud.
    music.set_volume(0.0);
    let (mut pace, mut hiccups) = (Pace::new(config.sample_rate), Hiccups::default());
    let stream = device.build_output_stream(
        config,
        move |out: &mut [T], _| {
            if pace.is_too_fast(out.len() / channels, Instant::now()) {
                if pace.told {
                    // Until it is closed.
                    std::thread::sleep(Duration::from_millis(20));
                } else {
                    pace.told = true;
                    let message = "the sound card plays nothing for real";
                    let _ = too_fast.send(cpal::Error::with_message(ErrorKind::DeviceNotAvailable, message));
                }
                return;
            }
            hear(&mut music, &messages);
            fill(&mut music, out, channels);
        },
        move |error: cpal::Error| match error.kind() {
            // It ran dry, and plays on; not if it goes on like that.
            ErrorKind::Xrun if !(quick && hiccups.are_too_many(Instant::now())) => {}
            // News.
            ErrorKind::DeviceChanged | ErrorKind::RealtimeDenied => {}
            _ => {
                let _ = failed.send(error);
            }
        },
        None,
    )?;
    stream.play()?;
    Ok(((stream, failures), queue))
}

/// How many times a card ran dry, over a stretch at a time.
#[derive(Default)]
struct Hiccups {
    since: Option<Instant>,
    count: u32,
}

impl Hiccups {
    /// Counts one more, and tells whether there are too many.
    fn are_too_many(&mut self, now: Instant) -> bool {
        if self.since.is_none_or(|since| now - since > STRETCH) {
            (self.since, self.count) = (Some(now), 0);
        }
        self.count += 1;
        self.count == HICCUPS
    }
}

/// What a card asked for, against the time that passed, over a stretch at a
/// time: no card runs exactly by the clock, and what a real one gains must not
/// add up over the hours.
struct Pace {
    rate: u32,
    /// When the stretch under way began, and the frames asked for since.
    since: Option<Instant>,
    frames: u64,
    /// The music's thread was told that it is too fast.
    told: bool,
}

impl Pace {
    fn new(rate: u32) -> Self {
        Self { rate: rate.max(1), since: None, frames: 0, told: false }
    }

    /// Whether the card, asking for so many frames more at `now`, is far ahead
    /// of the clock.
    fn is_too_fast(&mut self, frames: usize, now: Instant) -> bool {
        let passed = now.saturating_duration_since(*self.since.get_or_insert(now));
        if passed > STRETCH {
            (self.since, self.frames) = (Some(now), 0);
            return self.told;
        }
        self.frames += frames as u64;
        self.told || self.frames as f64 / f64::from(self.rate) > (passed + TOO_FAR_AHEAD).as_secs_f64()
    }
}

/// Takes what waits in the queue. Asks for no memory: the queue's was taken
/// when it was built.
fn hear(music: &mut Music, messages: &Receiver<Message>) {
    for message in messages.try_iter().take(QUEUE) {
        match message {
            Message::Moment(moment) => music.hear(moment),
            Message::Accent(accent) => music.accent(accent),
            Message::Volume(volume) => music.set_volume(volume),
        }
    }
}

/// Fills what the card asks for: the first two of its channels, or both sides
/// in one.
fn fill<T: SizedSample + FromSample<f32>>(music: &mut Music, out: &mut [T], channels: usize) {
    for frame in out.chunks_mut(channels) {
        let [left, right] = music.next_frame();
        match frame {
            [only] => *only = T::from_sample((left + right) / 2.0),
            [l, r, others @ ..] => {
                (*l, *r) = (T::from_sample(left), T::from_sample(right));
                others.fill(T::EQUILIBRIUM);
            }
            [] => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::audio::Audio;
    use crate::soundtrack::Soundtrack;
    use music::Scene;

    #[test]
    fn a_card_that_failed_is_tried_again_for_ever_once_a_minute_in_the_end() {
        let waits: Vec<u64> = (0..8).map(|n| wait_before_retry(n).as_secs()).collect();
        assert_eq!(waits, [2, 4, 8, 16, 32, 60, 60, 60]);
        assert_eq!(wait_before_retry(u32::MAX), RETRY_AT_MOST);
    }

    #[test]
    fn a_card_that_often_runs_dry_is_told_once() {
        let start = Instant::now();
        let told = |every: u64| {
            let mut hiccups = Hiccups::default();
            (0..100).filter(|k| hiccups.are_too_many(start + Duration::from_secs(k * every))).count()
        };
        assert_eq!(told(40), 0, "now and then");
        assert!(told(1) >= 1, "all the time");
    }

    #[test]
    fn a_card_that_runs_ahead_of_the_clock_is_told_from_a_real_one() {
        let start = Instant::now();
        // Real ones, exact or one percent fast, a second ahead at the start:
        // left alone all day long.
        for speed in [1.0, 1.01] {
            let mut pace = Pace::new(48_000);
            assert!(!pace.is_too_fast(48_000, start));
            let blocks = (24.0 * 3600.0 * 48_000.0 * speed / 1024.0) as u64;
            let at = |block: u64| start + Duration::from_secs_f64(block as f64 * 1024.0 / 48_000.0 / speed);
            assert!((0..blocks).all(|k| !pace.is_too_fast(1024, at(k))), "{speed} times as fast");
        }
        // One that never waits is found out within seconds of music, even
        // after an hour as a real one.
        let mut pace = Pace::new(48_000);
        assert!((0..3600).all(|k| !pace.is_too_fast(48_000, start + Duration::from_secs(k))));
        let blocks = (0..5000).take_while(|_| !pace.is_too_fast(1024, start + Duration::from_secs(3600))).count();
        assert!(blocks < 300, "after {blocks} blocks");
    }

    #[test]
    fn every_channel_layout_is_filled() {
        for channels in [1, 2, 6] {
            let mut music = Music::new(1, 48_000);
            let mut out = vec![7i16; channels * 48_000];
            fill(&mut music, &mut out, channels);
            assert!(out.chunks(channels).all(|f| f[2.min(channels)..].iter().all(|&v| v == 0)));
            assert!(out.iter().any(|&v| v != 7 && v.abs() > 100), "{channels} channels");
        }
    }

    /// Opens a real output: only with ALSA told to use a card that is none,
    /// never the machine's own, for it would be heard. For example with
    /// `ALSA_CONFIG_PATH` naming a file that says `pcm.!default { type null }`,
    /// an empty one (no card is found), or one ALSA cannot read. Look at the
    /// terminal, for one line at most, and at the processor.
    #[test]
    #[ignore = "opens the default sound card: set ALSA_CONFIG_PATH first"]
    fn the_output_runs_or_fails_without_holding_the_game() {
        assert!(std::env::var_os("ALSA_CONFIG_PATH").is_some(), "never on the machine's own card");
        let mut audio = Audio::default();
        let mut slowest = Duration::ZERO;
        for _ in 0..1000 {
            let start = Instant::now();
            audio.frame(Some(&mut Soundtrack::default()), Scene::Play, 0.5);
            slowest = slowest.max(start.elapsed());
            std::thread::sleep(Duration::from_millis(10));
        }
        println!("a card opened: {}; slowest frame: {slowest:?}", audio.queue.is_some());
        assert!(slowest < Duration::from_millis(5));
    }
}
