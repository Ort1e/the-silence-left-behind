//! The credits screen's words: who made the game and what it uses. The names of people and tools are in
//! `data/lang/<code>/text.ron` like the rest; the icon authors come from `assets/CREDITS.md`.

super::keys::keys! { "Credits";
pub enum Credits {
    Title,
    DesignHeading,
    /// The author and the role.
    Design,
    IllustrationsHeading,
    Illustrations,
    IconsHeading,
    /// The distinct authors of the icons, read from `assets/CREDITS.md`.
    Icons { authors: String },
    ToolsHeading,
    Engine,
    Font,
    Sounds,
    Music,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_credits() {
        assert!(Credits::KEYS.iter().all(|k| k.group == "Credits"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Credits::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Credits");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Credits::Icons {
            authors: "Alice, Bob".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Credits");
        assert_eq!(line.name, "Icons");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "authors");
        assert_eq!(line.values[0].1, "Alice, Bob");
    }
}
