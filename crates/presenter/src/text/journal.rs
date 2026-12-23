//! The journal over a run's screens: its title and buttons. The journal itself is English (`session/journal`).

super::keys::keys! { "Journal";
pub enum Journal {
    Title,
    /// Under the title: what it is, and in what language.
    Hint,
    /// Under the title in a fight.
    HintFight,
    Page { n: usize, all: usize },
    Older,
    Newer,
    /// Nothing written yet.
    Empty,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_journal() {
        assert!(Journal::KEYS.iter().all(|k| k.group == "Journal"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Journal::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Journal");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Journal::Page { n: 1, all: 5 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Journal");
        assert_eq!(line.name, "Page");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "1");
        assert_eq!(line.values[1].0, "all");
        assert_eq!(line.values[1].1, "5");
    }
}
