// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use Instrument::*;

const RATE: f32 = 48000.0;
const TONES: [Instrument; 23] = [
    Pad,
    Arp,
    Bell,
    Bass,
    Riff,
    Stab,
    Lead,
    Shot(Color::Blue),
    Shot(Color::Green),
    Shot(Color::Red),
    Shot(Color::Violet),
    Drone,
    BossRiff,
    BossLead(0),
    BossLead(1),
    BossLead(2),
    Siren,
    Trill,
    Blow,
    Zap,
    Ping,
    Ring,
    Morph,
];
/// Nothing ducks.
const STILL: [[f32; 2]; LAYERS] = [[1.0; 2]; LAYERS];

fn note(instrument: Instrument) -> Note {
    let pitch = if matches!(instrument, Drum(_)) { 0 } else { 60 };
    Note { layer: Layer::Accents, instrument, pitch, from: pitch, velocity: 1.0, length: 0.5, pan: 0.0, open: 0.0 }
}

/// The left side of what the synth plays over so many seconds.
fn listen(synth: &mut Synth, seconds: f32) -> Vec<f32> {
    let mut heard = Vec::new();
    while (heard.len() as f32) < seconds * synth.rate {
        let mut buses = [[[0.0; BLOCK]; 2]; LAYERS];
        synth.render(&STILL, &mut buses);
        heard.extend((0..BLOCK).map(|k| buses.iter().map(|b| b[0][k]).sum::<f32>()));
    }
    heard
}

#[test]
fn every_instrument_sounds_then_ends() {
    let drums = super::Drum::ALL.map(Drum);
    let mut synth = Synth::new(RATE, 1);
    for instrument in TONES.into_iter().chain(drums) {
        synth.play(note(instrument));
        let heard = listen(&mut synth, 0.4);
        let peak = heard.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!((0.02..1.5).contains(&peak), "{instrument:?}: a peak of {peak}");
        listen(&mut synth, 8.0);
        assert_eq!(synth.playing(), 0, "{instrument:?} never ends");
    }
}

#[test]
fn notes_start_and_end_without_a_click() {
    let peak = |s: &[f32]| s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    let steepest = |s: &[f32]| s.windows(2).fold(0.0f32, |m, w| m.max((w[1] - w[0]).abs()));
    let mut synth = Synth::new(RATE, 1);
    for instrument in TONES {
        synth.play(note(instrument));
        let heard = listen(&mut synth, 6.0);
        assert!(heard[0].abs() < 0.03 * peak(&heard), "{instrument:?} starts at {}", heard[0]);
        // Let go, it never moves faster than while it is held, nor stops
        // short.
        let (held, let_go) = heard.split_at((0.5 * RATE) as usize - 2 * BLOCK);
        assert!(steepest(let_go) <= 1.05 * steepest(held), "{instrument:?} ends with a click");
        let last = heard.iter().rposition(|v| *v != 0.0).expect("some sound");
        assert!(peak(&heard[last - 8..=last]) < 1e-3, "{instrument:?} stops short");
    }
}

#[test]
fn a_slide_goes_from_a_note_to_the_other() {
    let mut synth = Synth::new(RATE, 1);
    // How many times it goes up through zero in a second.
    let mut pitch = |pitch, from| {
        synth.play(Note { pitch, from, length: 1.0, ..note(Siren) });
        let heard = listen(&mut synth, 1.0);
        synth.clear();
        let up = heard.windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        up as f32
    };
    let (low, high) = (pitch(48, 48), pitch(60, 60));
    let slid = pitch(60, 48);
    assert!(low < 0.6 * high && slid < 0.9 * high && slid > 1.1 * low, "{low}, {high}, {slid}");
}

#[test]
fn a_closed_hat_cuts_the_open_one() {
    let mut synth = Synth::new(RATE, 1);
    let mut ring = |then: Option<super::Drum>| {
        synth.play(note(Drum(super::Drum::Open)));
        listen(&mut synth, 0.05);
        then.into_iter().for_each(|d| synth.play(Note { velocity: 0.1, ..note(Drum(d)) }));
        listen(&mut synth, 0.05);
        let rest: f32 = listen(&mut synth, 0.1).iter().map(|v| v * v).sum();
        synth.clear();
        rest
    };
    let (alone, cut) = (ring(None), ring(Some(super::Drum::Hat)));
    assert!(cut < 0.05 * alone, "{cut}, {alone}");
}

#[test]
fn a_flood_of_notes_never_runs_out_of_voices_nor_blows_up() {
    let mut synth = Synth::new(RATE, 1);
    for k in 0..2000 {
        for instrument in [Bell, Pad, Riff, Drum(super::Drum::Impact)] {
            let pitch = 40 + k % 40;
            synth.play(Note { pitch, from: 60, velocity: 0.3, open: 4.0, ..note(instrument) });
        }
        let mut buses = [[[0.0; BLOCK]; 2]; LAYERS];
        synth.render(&STILL, &mut buses);
        assert!(buses.iter().flatten().flatten().all(|v| v.is_finite() && v.abs() < 30.0));
    }
    listen(&mut synth, 10.0);
    assert_eq!(synth.playing(), 0);
}
