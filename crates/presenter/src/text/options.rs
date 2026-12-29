//! The options screen, also the pause of a fight or of the map.

use crate::save::TextSize;
use crate::session::Speed;

super::keys::keys! { "Options";
pub enum Options {
    /// The button that opens them, in a fight and on the map.
    Open,
    Title,
    Paused,
    PausedHint,
    Sound,
    Music,
    /// The volume, in percent.
    Volume { n: u8 },
    Mute,
    Muted,
    EnemySpeed,
    Manual,
    Slow,
    Normal,
    Fast,
    SpeedHint,
    Window,
    Windowed,
    Fullscreen,
    /// Whether the records show Mirror Bot's results.
    MirrorBot,
    MirrorHidden,
    MirrorShown,
    /// The size of every text.
    TextSize,
    /// Whether what moves is kept still.
    Motion,
    MotionFull,
    MotionReduced,
    /// Whether the state colors use the colorblind palette.
    Palette,
    PaletteStandard,
    PaletteColorblind,
    TextNormal,
    TextLarge,
    TextLarger,
    Language,
    Controls,
    ControlsShow,
    /// Anonymous balance analytics.
    Analytics,
    AnalyticsOff,
    AnalyticsOn,
    Help,
    Resume,
}}

impl Options {
    pub fn text_size(s: TextSize) -> Options {
        match s {
            TextSize::Normal => Options::TextNormal,
            TextSize::Large => Options::TextLarge,
            TextSize::Larger => Options::TextLarger,
        }
    }

    pub fn speed(s: Speed) -> Options {
        match s {
            Speed::Manual => Options::Manual,
            Speed::Slow => Options::Slow,
            Speed::Normal => Options::Normal,
            Speed::Fast => Options::Fast,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_options() {
        assert!(Options::KEYS.iter().all(|k| k.group == "Options"));
    }

    #[test]
    fn text_size_maps_all_variants() {
        assert!(matches!(
            Options::text_size(TextSize::Normal),
            Options::TextNormal
        ));
        assert!(matches!(
            Options::text_size(TextSize::Large),
            Options::TextLarge
        ));
        assert!(matches!(
            Options::text_size(TextSize::Larger),
            Options::TextLarger
        ));
    }

    #[test]
    fn speed_maps_all_variants() {
        assert!(matches!(Options::speed(Speed::Manual), Options::Manual));
        assert!(matches!(Options::speed(Speed::Slow), Options::Slow));
        assert!(matches!(Options::speed(Speed::Normal), Options::Normal));
        assert!(matches!(Options::speed(Speed::Fast), Options::Fast));
    }

    #[test]
    fn say_simple_variant() {
        let line = Options::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Options");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_field() {
        let line = Options::Volume { n: 80 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Options");
        assert_eq!(line.name, "Volume");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "80");
    }
}
