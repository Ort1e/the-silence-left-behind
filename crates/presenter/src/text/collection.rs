//! The collection: every card seen so far, the powers and the relics.

super::keys::keys! { "Collection";
pub enum Collection {
    Title,
    /// What a face-down slot is.
    Hint,
    CardsSeen { n: usize, all: usize },
    FlavorsRevealed { n: usize, all: usize },
    /// A page and how many of its cards were seen.
    Page { name: String, n: usize, all: usize },
    /// The page of the cards no class owns.
    Generic,
    PowersAndRelics,
    Enemies,
    Powers,
    Relics,
    Relic,
    /// A class's relic owned from the start of a run, never found in a chest.
    StarterRelic,
    Unlocked,
    Locked,
    /// A relic not found yet: its name stays hidden.
    NotFound,
    /// An enemy none of whose cards was seen: its name stays hidden.
    Unmet,
    /// An unfound piece of gear: a boss or the Reminder shows it.
    FromRoad,
    /// A signature piece: who wears it.
    WornBy { name: String },
    WornByStranger,
    /// A piece's number in the binder, and its slot.
    Numbered { n: usize, slot: String },
    SetFound { n: usize, all: usize },
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_collection() {
        assert!(Collection::KEYS.iter().all(|k| k.group == "Collection"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Collection::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Collection");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Collection::CardsSeen { n: 5, all: 20 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Collection");
        assert_eq!(line.name, "CardsSeen");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "5");
        assert_eq!(line.values[1].0, "all");
        assert_eq!(line.values[1].1, "20");
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Collection::Page {
            name: "Dirgewrought".to_string(),
            n: 3,
            all: 10,
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Collection");
        assert_eq!(line.name, "Page");
        assert_eq!(line.values.len(), 3);
        assert_eq!(line.values[0].0, "name");
        assert_eq!(line.values[0].1, "Dirgewrought");
    }
}
