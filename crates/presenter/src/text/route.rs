//! Starting a run and moving along its map: new run, powers, map, end of the run, errors.

super::keys::keys! { "Route";
pub enum Route {
    NewRun,
    Class,
    Seed,
    RandomSeed,
    ReplacesRun,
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
    NoFight,
    CantStart,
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
