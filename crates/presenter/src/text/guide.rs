//! The help screen's own words; what it explains is in `data/lang/<code>/help.ron`.

super::keys::keys! { "Guide";
pub enum Guide {
    /// The button under a step of the tutorial that is only read.
    TutorialRead,
    Title,
    Previous,
    Next,
    ShowMe,
    ShowMeTry { line: String, action: String },
    ShowMeFree { line: String, n: u8 },
    ShowMeForbidden { line: String, n: u8 },
    ShowMeDone { line: String },
    ShowMeEnough,
    ShowMeLeave,
    /// The button that leaves the tutorial on every step.
    TutorialSkip,
    ShowMeWrong,
    ShowMeRefused { line: String },
    Page { n: usize, all: usize },
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_guide() {
        assert!(Guide::KEYS.iter().all(|k| k.group == "Guide"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Guide::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Guide");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Guide::ShowMeTry {
            line: "Play a card".to_string(),
            action: "Summon".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Guide");
        assert_eq!(line.name, "ShowMeTry");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "line");
        assert_eq!(line.values[0].1, "Play a card");
        assert_eq!(line.values[1].0, "action");
        assert_eq!(line.values[1].1, "Summon");
    }

    #[test]
    fn say_variant_with_mixed_fields() {
        let line = Guide::ShowMeFree {
            line: "Draw a card".to_string(),
            n: 2,
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Guide");
        assert_eq!(line.name, "ShowMeFree");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "line");
        assert_eq!(line.values[0].1, "Draw a card");
        assert_eq!(line.values[1].0, "n");
        assert_eq!(line.values[1].1, "2");
    }
}
