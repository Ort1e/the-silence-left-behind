//! What goes wrong with the save, for the player. The detail (`e`, `to`, `why`) comes from the system.

super::keys::keys! { "Notice";
pub enum Notice {
    Unreadable { e: String },
    RunUnreadable,
    RunLost { why: String },
    Newer,
    Damaged { to: String },
    DamagedLocked { e: String },
    WriteFailed { e: String },
    /// The seed typed isn't digits.
    SeedNumber,
    /// Shown while the cards of a screen are being built.
    Preparing,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_notice() {
        assert!(Notice::KEYS.iter().all(|k| k.group == "Notice"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Notice::Newer.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Notice");
        assert_eq!(line.name, "Newer");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Notice::Unreadable {
            e: "IO error".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Notice");
        assert_eq!(line.name, "Unreadable");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "e");
        assert_eq!(line.values[0].1, "IO error");
    }
}
