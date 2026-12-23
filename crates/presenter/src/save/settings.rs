//! The player's settings: kept in the save, a reset keeps them except analytics consent.

use crate::session::{Answers, Speed};
use serde::{Deserialize, Serialize};

/// Whether the player consented to sending anonymous balance analytics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AnalyticsConsent {
    #[default]
    Unasked,
    Accepted,
    Declined,
}

/// How big every text is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TextSize {
    #[default]
    Normal,
    Large,
    Larger,
}

impl TextSize {
    pub const ALL: [TextSize; 3] = [TextSize::Normal, TextSize::Large, TextSize::Larger];

    pub fn percent(self) -> u32 {
        match self {
            TextSize::Normal => 100,
            TextSize::Large => 125,
            TextSize::Larger => 150,
        }
    }

    /// What every font size is multiplied by.
    pub fn factor(self) -> f32 {
        self.percent() as f32 / 100.0
    }
}

/// A new field needs a default: an older save doesn't have it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// In percent, a multiple of `VOLUME_STEP`; 100 is the game's full sound.
    pub volume: u8,
    pub muted: bool,
    /// The music's own level, in percent, a multiple of `VOLUME_STEP`; it also obeys `muted`.
    pub music: u8,
    /// The pace of the enemy turn a fight starts with.
    pub speed: Speed,
    /// When the fight stops to let you answer the enemy.
    pub answers: Answers,
    /// The window fills the screen (not on the web).
    pub fullscreen: bool,
    /// The long-press hint was shown, at the first touch: it is shown only once.
    pub touch_hint: bool,
    /// The records show Mirror Bot's results beside the player's.
    pub show_mirror: bool,
    /// The size of every text.
    pub text_size: TextSize,
    /// No shake, slide or pulse: what moves stays still, the game stays as readable.
    pub reduced_motion: bool,
    /// The colorblind palette: state colors that stay apart for every kind of color vision.
    pub colorblind: bool,
    /// Whether anonymous balance analytics are sent after a finished run.
    pub analytics: AnalyticsConsent,
}

impl Settings {
    pub const VOLUME_STEP: u8 = 10;
    pub const VOLUME_MAX: u8 = 100;

    /// Nothing is heard: muted, or the volume at 0.
    pub fn silent(&self) -> bool {
        self.muted || self.volume == 0
    }

    /// From 0 to 1: what the sound is multiplied by.
    pub fn loudness(&self) -> f32 {
        if self.silent() {
            0.0
        } else {
            f32::from(self.volume.min(Self::VOLUME_MAX)) / f32::from(Self::VOLUME_MAX)
        }
    }

    /// From 0 to 1: what the music is multiplied by.
    pub fn music_loudness(&self) -> f32 {
        if self.muted {
            0.0
        } else {
            f32::from(self.music.min(Self::VOLUME_MAX)) / f32::from(Self::VOLUME_MAX)
        }
    }

    /// `music` set to the nearest step, within the range.
    pub fn with_music(self, music: u8) -> Settings {
        let step = Self::VOLUME_STEP;
        let near = music.min(Self::VOLUME_MAX).saturating_add(step / 2) / step * step;
        Settings {
            music: near.min(Self::VOLUME_MAX),
            ..self
        }
    }

    /// `volume` set to the nearest step, within the range.
    pub fn with_volume(self, volume: u8) -> Settings {
        let step = Self::VOLUME_STEP;
        let near = volume.min(Self::VOLUME_MAX).saturating_add(step / 2) / step * step;
        Settings {
            volume: near.min(Self::VOLUME_MAX),
            ..self
        }
    }
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            volume: Self::VOLUME_MAX,
            muted: false,
            music: 50,
            speed: Speed::Slow,
            answers: Answers::Always,
            fullscreen: false,
            touch_hint: false,
            show_mirror: false,
            text_size: TextSize::Normal,
            reduced_motion: false,
            colorblind: false,
            analytics: AnalyticsConsent::Unasked,
        }
    }
}
