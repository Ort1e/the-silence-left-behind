//! The start menu and the reset question.

super::keys::keys! { "Menu";
pub enum Menu {
    Intro,
    Continue { class: String, cleared: usize, all: usize },
    NewRun,
    ResetProgression,
    Options,
    Help,
    Credits,
    Collection,
    /// Gear or Collection, with something found and not looked at yet.
    WithNew { name: String },
    Quit,
    /// The button that switches the language: names the one in use.
    Language,
    ResetTitle,
    ResetErases,
    ResetFinal,
    Cancel,
    EraseAll,
    TutorialTitle,
    TutorialIntro,
    TutorialPlay,
    TutorialSkip,
    /// The entry that replays it, in the menu and the help.
    Tutorial,
    /// One-time analytics consent prompt.
    AnalyticsTitle,
    AnalyticsBody,
    AnalyticsAccept,
    AnalyticsDecline,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_menu() {
        assert!(Menu::KEYS.iter().all(|k| k.group == "Menu"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Menu::Intro.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Menu");
        assert_eq!(line.name, "Intro");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Menu::Continue {
            class: "Dirgewrought".to_string(),
            cleared: 3,
            all: 5,
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Menu");
        assert_eq!(line.name, "Continue");
        assert_eq!(line.values.len(), 3);
        assert_eq!(line.values[0].0, "class");
        assert_eq!(line.values[0].1, "Dirgewrought");
        assert_eq!(line.values[1].0, "cleared");
        assert_eq!(line.values[1].1, "3");
        assert_eq!(line.values[2].0, "all");
        assert_eq!(line.values[2].1, "5");
    }
}
