//! Sound: short recorded cues (CC0, `assets/sound/*.wav`, embedded in the program), with tones
//! generated in code as a fallback, played by an audio device (`device.rs`) or by the browser (`web.rs`). With no audio device (or muted, in tests, or a
//! native build without the `sound` feature) every call does nothing. The volume and the mute are
//! settings, kept in the save (`presenter::Settings`).

// Without the feature the tone generator is only used by the tests.
#![cfg_attr(not(feature = "sound"), allow(dead_code))]

use presenter::Cue;
use std::sync::OnceLock;

#[cfg(not(target_arch = "wasm32"))]
mod device;
#[cfg(not(target_arch = "wasm32"))]
pub use device::Sound;
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::Sound;

const RATE: u32 = 44_100;
/// The loudest a cue gets, at the full volume setting.
const VOLUME: f32 = 0.25;
/// The music's own level, under the cues.
const MUSIC_GAIN: f32 = 0.35;

/// The music's output level for a volume setting from 0 to 1 (out of range is clamped); shared by the desktop and web outputs.
#[cfg(any(feature = "sound", target_arch = "wasm32"))]
fn music_level(loudness: f32) -> f32 {
    loudness.clamp(0.0, 1.0) * MUSIC_GAIN
}

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Noise,
}

/// One note: wave, start frequency, end frequency (a slide), start and length in seconds.
struct Note(Wave, f32, f32, f32, f32);

fn notes(cue: Cue) -> Vec<Note> {
    use Wave::{Noise, Sine, Square};
    match cue {
        Cue::Hover => vec![Note(Sine, 620.0, 660.0, 0.0, 0.025)],
        Cue::Click => vec![Note(Sine, 1200.0, 1200.0, 0.0, 0.03)],
        Cue::Card => vec![
            Note(Sine, 880.0, 880.0, 0.0, 0.07),
            Note(Sine, 1320.0, 1320.0, 0.05, 0.09),
        ],
        Cue::Summon => vec![
            Note(Square, 330.0, 330.0, 0.0, 0.08),
            Note(Square, 495.0, 495.0, 0.07, 0.12),
        ],
        Cue::Attack => vec![
            Note(Noise, 0.0, 0.0, 0.0, 0.12),
            Note(Square, 660.0, 220.0, 0.0, 0.12),
        ],
        Cue::Act => vec![
            Note(Sine, 196.0, 196.0, 0.0, 0.5),
            Note(Sine, 294.0, 294.0, 0.0, 0.5),
            Note(Square, 98.0, 98.0, 0.0, 0.5),
        ],
        Cue::Damage => vec![
            Note(Sine, 160.0, 60.0, 0.0, 0.25),
            Note(Noise, 0.0, 0.0, 0.0, 0.08),
        ],
        Cue::Win => [523.0, 659.0, 784.0, 1047.0]
            .iter()
            .enumerate()
            .map(|(i, &f)| Note(Square, f, f, i as f32 * 0.11, 0.2))
            .collect(),
        Cue::Lose => [392.0, 330.0, 262.0]
            .iter()
            .enumerate()
            .map(|(i, &f)| Note(Sine, f, f * 0.97, i as f32 * 0.22, 0.3))
            .collect(),
    }
}

/// The recorded cue (one WAV per cue, embedded so the web build needs no file access).
fn recording(cue: Cue) -> &'static [u8] {
    match cue {
        Cue::Hover => include_bytes!("../../assets/sound/hover.wav"),
        Cue::Click => include_bytes!("../../assets/sound/click.wav"),
        Cue::Card => include_bytes!("../../assets/sound/card.wav"),
        Cue::Summon => include_bytes!("../../assets/sound/summon.wav"),
        Cue::Attack => include_bytes!("../../assets/sound/attack.wav"),
        Cue::Act => include_bytes!("../../assets/sound/act.wav"),
        Cue::Damage => include_bytes!("../../assets/sound/damage.wav"),
        Cue::Lose => include_bytes!("../../assets/sound/lose.wav"),
        Cue::Win => include_bytes!("../../assets/sound/win.wav"),
    }
}

/// Decodes a 16-bit mono WAV at `RATE` into samples whose loudest peak is `VOLUME`.
fn decode(bytes: &[u8]) -> Option<Vec<f32>> {
    let mut reader = hound::WavReader::new(std::io::Cursor::new(bytes)).ok()?;
    let spec = reader.spec();
    if spec.channels != 1 || spec.sample_rate != RATE || spec.bits_per_sample != 16 {
        return None;
    }
    let mut out: Vec<f32> = reader
        .samples::<i16>()
        .map(|v| v.map(|v| f32::from(v) / 32768.0))
        .collect::<Result<_, _>>()
        .ok()?;
    let peak = out.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    if out.is_empty() || peak <= 0.0 {
        return None;
    }
    out.iter_mut().for_each(|v| *v *= VOLUME / peak);
    Some(out)
}

/// The cue as mono samples: the recording, or the generated tones if it can't be read.
pub fn samples(cue: Cue) -> Vec<f32> {
    static CACHE: [OnceLock<Vec<f32>>; 9] = [const { OnceLock::new() }; 9];
    let mut out = CACHE[cue as usize]
        .get_or_init(|| decode(recording(cue)).unwrap_or_else(|| synth(cue)))
        .clone();
    if cue == Cue::Hover {
        // Heard all the time: much softer than what happens in the fight.
        out.iter_mut().for_each(|v| *v *= 0.3);
    }
    out
}

/// The generated tones: notes summed, each with a short attack and a linear fade out.
fn synth(cue: Cue) -> Vec<f32> {
    let notes = notes(cue);
    let end = notes.iter().map(|n| n.3 + n.4).fold(0.0, f32::max);
    let mut out = vec![0.0; (end * RATE as f32) as usize + 1];
    // A fixed noise generator: the same cue always sounds the same.
    let mut seed: u32 = 0x9E37_79B9;
    for Note(wave, f0, f1, start, len) in notes {
        let (first, count) = ((start * RATE as f32) as usize, (len * RATE as f32) as usize);
        let mut phase = 0.0_f32;
        for i in 0..count {
            let t = i as f32 / count as f32;
            phase = (phase + (f0 + (f1 - f0) * t) / RATE as f32).fract();
            let v = match wave {
                Wave::Sine => (phase * std::f32::consts::TAU).sin(),
                Wave::Square => {
                    if phase < 0.5 {
                        0.5
                    } else {
                        -0.5
                    }
                }
                Wave::Noise => {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * 0.4
                }
            };
            let envelope = (i as f32 / 200.0).min(1.0) * (1.0 - t);
            out[first + i] += v * envelope * VOLUME;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_level_follows_the_setting_and_stays_under_the_cues() {
        assert_eq!(music_level(0.0), 0.0);
        assert_eq!(music_level(-1.0), 0.0);
        assert_eq!(music_level(1.0), MUSIC_GAIN);
        assert_eq!(music_level(7.0), MUSIC_GAIN);
    }

    #[test]
    fn every_cue_is_short_and_never_clips() {
        for cue in [
            Cue::Hover,
            Cue::Click,
            Cue::Card,
            Cue::Summon,
            Cue::Attack,
            Cue::Act,
            Cue::Damage,
            Cue::Lose,
            Cue::Win,
        ] {
            let s = samples(cue);
            assert!(
                !s.is_empty() && s.len() < RATE as usize,
                "{cue:?}: under a second"
            );
            assert!(s.iter().all(|v| v.abs() <= 1.0), "{cue:?} clips");
            assert_eq!(s, samples(cue), "{cue:?} is the same every time");
            assert!(
                decode(recording(cue)).is_some(),
                "{cue:?}: recording unreadable"
            );
        }
    }
}
