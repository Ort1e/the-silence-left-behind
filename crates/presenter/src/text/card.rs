//! Words about a card that its data or the board hold as a code.

use duel_core::Rarity;

super::keys::keys! { "Card";
pub enum CardWord {
    Common,
    Uncommon,
    Rare,
    Unique,
    /// The first word of a curse's type line.
    Curse,
    /// The name of a card the player may not know.
    FaceDown,
    /// The player's own face-down card.
    Set,
    Defending,
    Counters { n: u32 },
    Materials { n: usize },
    CannotAttack,
    /// A monster whose effects are negated.
    Negated,
    Level { n: u8 },
    /// What kind of card it is, then one more thing about it.
    TypeLine { line: String, more: String },
    /// The same card several times.
    Copies { n: usize, name: String },
    /// A flavor text, once revealed; before, `Hidden`.
    Flavor { text: String },
    Hidden,
    /// A monster's ATK or DEF, `value` alone or with its printed one.
    Atk { value: String },
    Def { value: String },
    ChangedFrom { now: i32, printed: i32 },
    CortegeRating { n: u8 },
    /// The heading over what acts on a monster.
    Effects,
    /// One thing acting on it: `what` it changes, and where from.
    FromCard { name: String, what: String },
    ThisTurn { what: String },
    SetByEffect { what: String },
    PoolsLooped { what: String },
    FromRank { what: String },
    FromRelics { what: String },
    AtkChange { n: String },
    DefChange { n: String },
    Equipped { name: String },
    NoAttackTurns { n: u8 },
    Burns { n: i32 },
}}

impl CardWord {
    pub fn rarity(r: Rarity) -> CardWord {
        match r {
            Rarity::Common => CardWord::Common,
            Rarity::Uncommon => CardWord::Uncommon,
            Rarity::Rare => CardWord::Rare,
            Rarity::Unique => CardWord::Unique,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_card() {
        assert!(CardWord::KEYS.iter().all(|k| k.group == "Card"));
    }

    #[test]
    fn rarity_maps_all_variants() {
        assert_eq!(CardWord::rarity(Rarity::Common), CardWord::Common);
        assert_eq!(CardWord::rarity(Rarity::Uncommon), CardWord::Uncommon);
        assert_eq!(CardWord::rarity(Rarity::Rare), CardWord::Rare);
        assert_eq!(CardWord::rarity(Rarity::Unique), CardWord::Unique);
    }

    #[test]
    fn say_simple_variant_produces_correct_line() {
        let line = CardWord::Common.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Card");
        assert_eq!(line.name, "Common");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields_produces_values() {
        let line = CardWord::Counters { n: 3 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Card");
        assert_eq!(line.name, "Counters");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "3");
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = CardWord::TypeLine {
            line: "Monster".to_string(),
            more: "Level 3".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Card");
        assert_eq!(line.name, "TypeLine");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "line");
        assert_eq!(line.values[0].1, "Monster");
        assert_eq!(line.values[1].0, "more");
        assert_eq!(line.values[1].1, "Level 3");
    }
}
