//! Starting a run and moving along its map: new run, powers, map, end of the run, errors.

super::keys::keys! { "Route";
pub enum Route {
    NewRun,
    Class,
    Seed,
    RandomSeed,
    ReplacesRun,
    /// Before the difficulty levels of the chosen traveler.
    Difficulty,
    Start,
    Back,
    BackEsc,
    /// The on-screen key that erases the last digit of the seed.
    EraseDigit,
    StartFight,
    Inventory,
    InventoryDone,
    Equip { max: usize, picked: usize },
    /// On the power marked to start the fights, and on the button that marks another.
    Starts,
    StartWith,
    Choose,
    ToMenu,
    Abandon,
    AbandonTitle,
    AbandonBody,
    FightNode,
    BossNode,
    EliteNode,
    /// The piece of gear an elite or a boss wears.
    Wears { name: String, effect: String },
    FirstElite,
    ChestTitle,
    ChestBody,
    EventTitle,
    EventBody,
    RestTitle,
    RestBody,
    ReminderTitle,
    ReminderBody,
    RunWon,
    RunLost,
    RunWonLine,
    RunLostLine,
    Remembered,
    PowerUnlocked { power: String },
    DoctrineUnlocked { doctrine: String },
    TravelerClosed,
    StartingPower { power: String },
    BestFloor { floor: usize },
    BestWon,
    NoFight,
    CantStart,
    /// The traveler's page and its button on the map.
    Traveler,
    TravelerWaiting { n: u32 },
    TravelerPoints { n: u32 },
    TravelerNoPoint { fights: u32 },
    TravelerNote,
    /// Its note where nothing can be changed.
    TravelerRead,
    TravelerPlace,
    /// On the map, when the run's first point waits.
    TravelerFirstPoint,
    /// On the map, while a branch is open and none was ever chosen.
    TravelerFirstBranch,
    TreeButton,
    TreeNote,
    TreeRoot,
    TreeBranch { stat: String },
    TreeCost { n: u32 },
    /// A power's text with its own cost after it.
    TreeWithCost { text: String, n: u32 },
    TreeNeeds { at: u32, stat: String },
    TreeWaiting { at: u32, stat: String },
    TreeActive,
    TreeChoose { title: String },
    /// On the map, while the run owns its first piece of gear.
    TravelerFirstPiece,
    /// Said when the first ranked enemies are ahead.
    FirstRank,
    /// A node's rank, and what it adds (`RankLife`, `RankAttack`, `RankPools`, joined).
    Rank { n: u32, what: String },
    RankLife { percent: u32 },
    RankAttack { n: i32 },
    RankPools { n: u32 },
    StatVigor,
    StatFocus,
    StatMemory,
    StatVigorEach { life: i32 },
    StatFocusEach,
    StatMemoryEach { percent: u32 },
    StatVigorRest { at: u32, percent: u32 },
    StatFocusEnergy { at: u32, energy: u32 },
    StatMemoryOffer { at: u32, cards: usize },
    StatMemoryRemoval { at: u32 },
    StatReached { line: String },
}}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_route() {
        assert!(Route::KEYS.iter().all(|k| k.group == "Route"));
    }

    #[test]
    fn say_simple_variant() {
        let line = Route::NewRun.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Route");
        assert_eq!(line.name, "NewRun");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Route::Equip { max: 3, picked: 2 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Route");
        assert_eq!(line.name, "Equip");
        assert_eq!(line.values.len(), 2);
        assert_eq!(line.values[0].0, "max");
        assert_eq!(line.values[0].1, "3");
        assert_eq!(line.values[1].0, "picked");
        assert_eq!(line.values[1].1, "2");
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Route::PowerUnlocked {
            power: "Blood Pact".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Route");
        assert_eq!(line.name, "PowerUnlocked");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "power");
        assert_eq!(line.values[0].1, "Blood Pact");
    }
}
