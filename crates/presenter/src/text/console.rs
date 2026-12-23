//! The console under the journal: what it says back to a command.

super::keys::keys! { "Console";
pub enum Console {
    /// Under the input line.
    Hint,
    /// The list of commands (`help`).
    Commands,
    Unknown { name: String },
    /// The fight is won now (`win`).
    Won,
    /// `win` outside a fight of a run.
    NoFight,
    /// `give` or `win` with no run in progress.
    NoRun,
    Given { card: String },
    /// `give` with no card id.
    GiveWhich,
    NoCard { id: String },
    Unlocked,
    /// The single fight's setup is opened (`fight`).
    Fight,
    /// Said once, the first time a command changes a run.
    Cheated,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_console() {
        assert!(Console::KEYS.iter().all(|k| k.group == "Console"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Console::Hint.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Console");
        assert_eq!(line.name, "Hint");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Console::Unknown {
            name: "foo".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Console");
        assert_eq!(line.name, "Unknown");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "name");
        assert_eq!(line.values[0].1, "foo");
    }
}
