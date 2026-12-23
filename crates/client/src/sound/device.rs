//! The native audio output. Not there in tests and headless runs: they stay silent.

#[cfg(feature = "sound")]
use super::{RATE, samples};
use presenter::Cue;

#[cfg(feature = "sound")]
type Device = rodio::MixerDeviceSink;
#[cfg(not(feature = "sound"))]
type Device = ();

/// The looping track: recorded, CC0 (`assets/sound/LICENSE-music.txt`).
#[cfg(feature = "sound")]
static MUSIC: &[u8] = include_bytes!("../../assets/sound/music.ogg");

pub struct Sound {
    sink: Option<Device>,
    #[cfg(feature = "sound")]
    music: Option<rodio::Player>,
}

impl Sound {
    /// Opens the default audio device; without one the game stays silent.
    pub fn open() -> Sound {
        #[cfg(feature = "sound")]
        let sink = rodio::DeviceSinkBuilder::open_default_sink()
            .map_err(|e| eprintln!("No sound: {e}"))
            .ok()
            .map(|mut s| {
                s.log_on_drop(false);
                s
            });
        #[cfg(not(feature = "sound"))]
        let sink = None;
        #[cfg(feature = "sound")]
        let music = sink.as_ref().and_then(start_music);
        Sound {
            sink,
            #[cfg(feature = "sound")]
            music,
        }
    }

    /// The music follows the volume setting and the mute: 0 is silence. A track that cannot be read
    /// leaves the game without music.
    pub fn set_music(&self, loudness: f32) {
        #[cfg(feature = "sound")]
        if let Some(music) = &self.music {
            music.set_volume(super::music_level(loudness));
        }
        #[cfg(not(feature = "sound"))]
        let _ = loudness;
    }

    /// `loudness`: from 0 (nothing is played) to 1, the volume setting (`Fight::loudness`).
    pub fn play(&self, cue: Cue, loudness: f32) {
        let Some(sink) = &self.sink else { return };
        if loudness <= 0.0 {
            return;
        }
        #[cfg(feature = "sound")]
        if let (Some(channels), Some(rate)) =
            (std::num::NonZero::new(1), std::num::NonZero::new(RATE))
        {
            let mut wave = samples(cue);
            let k = loudness.min(1.0);
            wave.iter_mut().for_each(|v| *v *= k);
            let buffer = rodio::buffer::SamplesBuffer::new(channels, rate, wave);
            sink.mixer().add(buffer);
        }
        #[cfg(not(feature = "sound"))]
        let _ = (sink, cue);
    }
}

/// Plays the track from the start, again and again without a gap, silent until `set_music`.
#[cfg(feature = "sound")]
fn start_music(sink: &Device) -> Option<rodio::Player> {
    let track = rodio::Decoder::new_looped(std::io::Cursor::new(MUSIC))
        .map_err(|e| eprintln!("No music: {e}"))
        .ok()?;
    let player = rodio::Player::connect_new(sink.mixer());
    player.set_volume(0.0);
    player.append(track);
    Some(player)
}
