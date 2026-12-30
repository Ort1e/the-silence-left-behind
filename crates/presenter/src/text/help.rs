//! The help: the keys and what the pointer does, the map's legend, the seed of a fight.

super::keys::keys! { "Help";
pub enum Help {
    /// The button that opens it.
    Open,
    Title,
    Keys,
    Pointer,
    /// The names of the keys.
    KeyEndTurn,
    KeySkip,
    KeyEnter,
    KeyCancel,
    KeyHand,
    KeyDeck,
    KeyLog,
    KeyTraveler,
    KeyOlder,
    KeyNewer,
    KeyMenu,
    KeySeed,
    KeyRead,
    /// What each key does.
    EndTurn,
    Skip,
    Enter,
    Cancel,
    Hand,
    Deck,
    Log,
    /// The traveler's page.
    Traveler,
    Older,
    Newer,
    Mute,
    /// What the menu key opens.
    Menu,
    Help,
    Seed,
    Read,
    /// The controller: its panel's title, the names of its buttons, and what those do that no key
    /// does alike.
    Controller,
    PadMoveName,
    PadClickName,
    PadCancelName,
    PadEndTurnName,
    PadSkipName,
    PadEnterName,
    PadLogName,
    PadPagesName,
    PadDeckName,
    PadMenuName,
    PadMuteName,
    PadReadName,
    PadMove,
    PadClick,
    PadPages,
    PadMenu,
    /// What the pointer does.
    Drag,
    Point,
    Beside,
    /// The seed, in a fight's HUD: the single fight's, or the run's.
    FightSeed { n: u64 },
    RunSeed { n: u64 },
    /// The map's legend.
    Legend,
    LegendFight,
    LegendElite,
    LegendBoss,
    LegendChest,
    LegendEvent,
    LegendRest,
    LegendReminder,
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_help() {
        assert!(Help::KEYS.iter().all(|k| k.group == "Help"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Help::Title.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Help");
        assert_eq!(line.name, "Title");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_u64_field() {
        let line = Help::FightSeed { n: 12345 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Help");
        assert_eq!(line.name, "FightSeed");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "12345");
    }

    #[test]
    fn say_variant_with_run_seed() {
        let line = Help::RunSeed { n: 99999 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Help");
        assert_eq!(line.name, "RunSeed");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "99999");
    }
}
