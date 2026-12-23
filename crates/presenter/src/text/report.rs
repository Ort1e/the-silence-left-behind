//! The report the player sends: its button, its screen, and what became of it.

super::keys::keys! { "Report";
pub enum Report {
    /// The button that opens its screen.
    Open,
    Title,
    Intro,
    /// Above the box where the player writes their own words: how many characters of how many.
    Message { n: usize, max: usize },
    /// In the box while it is empty.
    MessageHint,
    /// What the report holds.
    Holds,
    Copy,
    Save,
    /// Sends the report to the maintainer.
    Send,
    Sending,
    Sent,
    SendFailed { e: String },
    Copied,
    /// Linux: the clipboard's text lasts as long as the game.
    CopiedKeepOpen,
    /// A browser doesn't say whether the copy worked.
    CopiedWeb,
    /// A page that isn't served safely has no clipboard.
    Insecure,
    CopyFailed { e: String },
    /// Where the file was written: shown, never in the report.
    Saved { path: String },
    /// The browser took the file.
    Downloaded { name: String },
    SaveFailed { e: String },
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_report() {
        assert!(Report::KEYS.iter().all(|k| k.group == "Report"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Report::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Report");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Report::Message { n: 50, max: 500 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Report");
        assert_eq!(line.name, "Message");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "50");
        assert_eq!(line.values[1].0, "max");
        assert_eq!(line.values[1].1, "500");
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Report::Saved {
            path: "/tmp/report.txt".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Report");
        assert_eq!(line.name, "Saved");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "path");
        assert_eq!(line.values[0].1, "/tmp/report.txt");
    }
}
