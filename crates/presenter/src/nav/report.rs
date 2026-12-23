//! What the report's screen holds: what was asked of it, and how it went.

/// What the player asked to be done with the report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Export {
    Copy,
    Save,
    /// To the maintainer's server.
    Send,
}

/// How it went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Exported {
    /// On its way: the server hasn't answered.
    Sending,
    Sent,
    SendFailed(String),
    Copied,
    /// Linux: paste while the game is still open.
    CopiedKeepOpen,
    /// A browser doesn't say whether the copy worked.
    CopiedWeb,
    /// The page has no clipboard.
    Insecure,
    CopyFailed(String),
    /// The file written, for the screen only.
    Saved(String),
    /// The name of the file the browser took.
    Downloaded(String),
    SaveFailed(String),
}

/// The most characters of the player's own words: the screen and the server both keep to it, the hosting is small.
pub const MESSAGE_MAX: usize = 1500;

/// The report's screen, open.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReportPanel {
    /// Waiting for the export system.
    pub asked: Option<Export>,
    pub done: Option<Exported>,
    /// What the player wrote, at most `MESSAGE_MAX` characters.
    pub message: String,
}

impl ReportPanel {
    /// Adds typed `words`: control characters are left out (a newline stays), and what passes the limit.
    pub fn type_in(&mut self, words: &str) {
        let room = MESSAGE_MAX.saturating_sub(self.message.chars().count());
        let kept = words.chars().filter(|c| !c.is_control() || *c == '\n');
        self.message.extend(kept.take(room));
    }

    pub fn erase(&mut self) {
        self.message.pop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_message_keeps_to_its_limit_and_to_printable_characters() {
        let mut p = ReportPanel::default();
        p.type_in("a\u{8}b\nc\r");
        assert_eq!(p.message, "ab\nc");
        p.type_in(&"é".repeat(2 * MESSAGE_MAX));
        assert_eq!(p.message.chars().count(), MESSAGE_MAX);
        p.erase();
        assert_eq!(p.message.chars().count(), MESSAGE_MAX - 1);
    }
}
