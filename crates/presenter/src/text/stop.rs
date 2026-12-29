//! The stops of a run: rewards, upgrade, campfire, chest, event, and the run's summary.

/// What a "take this card" or "remove this card" button does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardVerb {
    Take,
    Remove,
    Swap,
    Copy,
}

super::keys::keys! { "Stop";
pub enum Stop {
    Victory,
    DeckLine { size: usize },
    /// A beaten elite's piece, or the shards in its place.
    SpoilsPiece { name: String },
    SpoilsShards { n: u32 },
    TakeUpTo { picks: usize },
    TakeNothing,
    TakeOne,
    TakeMany { n: usize },
    TakeRelic { name: String },
    LeaveRelic,
    BossBeaten,
    SettingOut,
    UpgradeHint,
    PickUpgrade,
    Campfire,
    Continue,
    Rest,
    Prepare,
    FullLife,
    Recover { n: i32 },
    SwapHint,
    RelicsPassive,
    EmptyChest,
    AChest,
    /// The Reminder's title, and what to do there.
    Reminder,
    ShopHint,
    /// The picked relic, with what it does.
    RelicLine { name: String, text: String },
    Price { n: u32 },
    Buy { name: String, price: u32 },
    RemoveForShards { price: u32 },
    NotEnoughShards,
    VestigesFull,
    Leave,
    PickEventCard,
    Kills,
    /// Shown on an event choice whose roll can take the last life.
    MayKill,
    PickRemove,
    PickSwap,
    PickCopy,
    /// Shown on an event choice too dear.
    ShardsMissing { need: u32, have: u32 },
    Take { name: String },
    TakeACard,
    Remove { name: String },
    RemoveACard,
    Swap { name: String },
    SwapACard,
    Copy { name: String },
    CopyACard,
    Replaces { name: String },
    Powers,
    Relics,
    NextFight { life: i32, max: i32 },
    Seed { seed: u64 },
    /// The button of the run's deck, on the map, the stops and in a fight.
    OpenDeck,
    DeckTitle,
    /// Under the title in a fight: the run's deck, not the fight's piles.
    DeckInFight { size: usize },
}}

impl Stop {
    /// The button of the cards picked on a reward screen.
    pub fn take_cards(n: usize) -> Stop {
        match n {
            0 => Stop::TakeNothing,
            1 => Stop::TakeOne,
            n => Stop::TakeMany { n },
        }
    }

    /// The button that does `verb` to the card picked, if one is.
    pub fn pick(verb: CardVerb, name: Option<String>) -> Stop {
        match (verb, name) {
            (CardVerb::Take, Some(name)) => Stop::Take { name },
            (CardVerb::Take, None) => Stop::TakeACard,
            (CardVerb::Remove, Some(name)) => Stop::Remove { name },
            (CardVerb::Remove, None) => Stop::RemoveACard,
            (CardVerb::Swap, Some(name)) => Stop::Swap { name },
            (CardVerb::Swap, None) => Stop::SwapACard,
            (CardVerb::Copy, Some(name)) => Stop::Copy { name },
            (CardVerb::Copy, None) => Stop::CopyACard,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_stop() {
        assert!(Stop::KEYS.iter().all(|k| k.group == "Stop"));
    }

    #[test]
    fn take_cards_zero() {
        assert!(matches!(Stop::take_cards(0), Stop::TakeNothing));
    }

    #[test]
    fn take_cards_one() {
        assert!(matches!(Stop::take_cards(1), Stop::TakeOne));
    }

    #[test]
    fn take_cards_many() {
        let s = Stop::take_cards(5);
        assert!(matches!(s, Stop::TakeMany { n: 5 }));
    }

    #[test]
    fn pick_take_with_name() {
        let s = Stop::pick(CardVerb::Take, Some("Sword".to_string()));
        match s {
            Stop::Take { name } => assert_eq!(name, "Sword"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn pick_take_without_name() {
        assert!(matches!(Stop::pick(CardVerb::Take, None), Stop::TakeACard));
    }

    #[test]
    fn pick_remove_with_name() {
        let s = Stop::pick(CardVerb::Remove, Some("Curse".to_string()));
        match s {
            Stop::Remove { name } => assert_eq!(name, "Curse"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn pick_remove_without_name() {
        assert!(matches!(
            Stop::pick(CardVerb::Remove, None),
            Stop::RemoveACard
        ));
    }

    #[test]
    fn pick_swap_with_name() {
        let s = Stop::pick(CardVerb::Swap, Some("Shield".to_string()));
        match s {
            Stop::Swap { name } => assert_eq!(name, "Shield"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn pick_swap_without_name() {
        assert!(matches!(Stop::pick(CardVerb::Swap, None), Stop::SwapACard));
    }

    #[test]
    fn say_simple_variant() {
        let line = Stop::Victory.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Stop");
        assert_eq!(line.name, "Victory");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Stop::TakeRelic {
            name: "Ring of Power".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Stop");
        assert_eq!(line.name, "TakeRelic");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "name");
        assert_eq!(line.values[0].1, "Ring of Power");
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Stop::NextFight { life: 3, max: 5 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Stop");
        assert_eq!(line.name, "NextFight");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "life");
        assert_eq!(line.values[0].1, "3");
        assert_eq!(line.values[1].0, "max");
        assert_eq!(line.values[1].1, "5");
    }
}
