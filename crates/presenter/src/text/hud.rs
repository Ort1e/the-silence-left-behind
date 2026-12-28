//! The fight screen's fixed parts: bars, piles, buttons, the pace of the enemy turn.

use crate::session::{Answers, Speed};
use duel_core::content::Rotation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PileName {
    Graveyard,
    Banished,
    Extra,
    Deck,
    EnemyGraveyard,
    EnemyBanished,
}

super::keys::keys! { "Hud";
pub enum Hud {
    Log,
    ChangePowers,
    /// The run bar: life now, then the most.
    BarLife { life: i32, max: i32 },
    /// The run bar: the floor reached, in this biome.
    BarFloor { n: usize, biome: String },
    /// The run bar's chip on a phone: the floor reached.
    BarFloorShort { n: usize },
    /// The run bar: the memory shards held.
    Shards { n: u32 },
    /// The run bar: how many powers the run has.
    PowersCount { n: usize },
    /// The run bar's button of the run menu.
    RunMenu,
    You,
    Next,
    Skip,
    EndTurn,
    /// Its first pool, which lasts to its turn `last`.
    EnemyTurnPool1 { turns: u32, last: u32 },
    EnemyTurnPool2 { turns: u32, first: u32, last: u32 },
    /// Its last pool, from its turn `first` on.
    EnemyTurnPool3 { turns: u32, first: u32 },
    /// An enemy that loops its pools: they are the acts of its play.
    EnemyTurnAct { turns: u32, act: usize },
    /// The same once its monsters have grown, a cycle or more completed.
    EnemyTurnActGrown { turns: u32, act: usize, atk: i32 },
    Fatigue { n: u32 },
    FatigueNext { n: u32, damage: i32 },
    /// Life points left.
    Life { n: i32 },
    NoPower,
    Energy { energy: u32, max: u32, cost: u32 },
    SpeedManual,
    SpeedSlow,
    SpeedNormal,
    SpeedFast,
    AnswersAlways,
    AnswersWorthIt,
    AnswersNever,
    Muted,
    Sound,
    YourGraveyard,
    YourBanished,
    YourVestiges,
    YourDeck,
    EnemyGraveyard,
    EnemyBanished,
    GraveyardCount,
    BanishedCount,
    VestigesCount,
    DeckCount,
    /// `name`: one of the four above.
    PileCount { name: String, n: i32 },
    PileCloses { title: String },
    LookAtBoard,
    BackToResult,
    Negated,
    YourTurnBanner { turn: u32 },
    EnemyTurnBanner { turn: u32 },
    /// The title card of a boss fight: its name, then how many acts it plays.
    BossEntrance { name: String, acts: u32 },
    /// The title card of a boss fight that plays no act of its own: its name.
    BossName { name: String },
    /// The banner when a boss's next act begins.
    ActBanner { act: u32 },
    /// The enemy's fixed card activates from its usual zone (`fixed_zone`).
    SameSpot,
    PhaseStart,
    PhaseMain,
    PhaseBattle,
    /// The run's relics, behind one chip on a phone.
    RelicsCount { n: usize },
    /// A relic among the others: its name, then its text.
    RelicLine { name: String, text: String },
}}

impl Hud {
    /// `pool`: 0, 1 or 2; `cycles`: the loops of its pools completed; `pool_turns`: the enemy turns each pool lasts.
    pub fn enemy_turn(
        turns: u32,
        rotation: Rotation,
        pool: usize,
        cycles: u32,
        pool_turns: u32,
    ) -> Hud {
        let act = pool + 1;
        let n = pool_turns.max(1);
        match (rotation, pool) {
            (Rotation::Loop { .. }, _) if cycles == 0 => Hud::EnemyTurnAct { turns, act },
            (Rotation::Loop { atk }, _) => Hud::EnemyTurnActGrown {
                turns,
                act,
                atk: atk * cycles as i32,
            },
            (Rotation::Once, 0) => Hud::EnemyTurnPool1 { turns, last: n },
            (Rotation::Once, 1) => Hud::EnemyTurnPool2 {
                turns,
                first: n + 1,
                last: 2 * n,
            },
            (Rotation::Once, _) => Hud::EnemyTurnPool3 {
                turns,
                first: 2 * n + 1,
            },
        }
    }

    pub fn fatigue(n: u32, next_damage: Option<i32>) -> Hud {
        match next_damage {
            Some(damage) => Hud::FatigueNext { n, damage },
            None => Hud::Fatigue { n },
        }
    }

    pub fn enemy_speed(s: Speed) -> Hud {
        match s {
            Speed::Manual => Hud::SpeedManual,
            Speed::Slow => Hud::SpeedSlow,
            Speed::Normal => Hud::SpeedNormal,
            Speed::Fast => Hud::SpeedFast,
        }
    }

    /// The button that says when the fight stops to let you answer.
    pub fn answers(a: Answers) -> Hud {
        match a {
            Answers::Always => Hud::AnswersAlways,
            Answers::WorthIt => Hud::AnswersWorthIt,
            Answers::Never => Hud::AnswersNever,
        }
    }

    pub fn pile_title(p: PileName) -> Hud {
        match p {
            PileName::Graveyard => Hud::YourGraveyard,
            PileName::Banished => Hud::YourBanished,
            PileName::Extra => Hud::YourVestiges,
            PileName::Deck => Hud::YourDeck,
            PileName::EnemyGraveyard => Hud::EnemyGraveyard,
            PileName::EnemyBanished => Hud::EnemyBanished,
        }
    }

    /// The short name before a pile's count.
    pub fn pile_count(p: PileName) -> Hud {
        match p {
            PileName::Graveyard | PileName::EnemyGraveyard => Hud::GraveyardCount,
            PileName::Banished | PileName::EnemyBanished => Hud::BanishedCount,
            PileName::Extra => Hud::VestigesCount,
            PileName::Deck => Hud::DeckCount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;
    use duel_core::content::Rotation;

    #[test]
    fn keys_group_is_hud() {
        assert!(Hud::KEYS.iter().all(|k| k.group == "Hud"));
    }

    #[test]
    fn enemy_turn_once_pool_0() {
        let h = Hud::enemy_turn(3, Rotation::Once, 0, 0, 2);
        assert!(matches!(h, Hud::EnemyTurnPool1 { turns: 3, last: 2 }));
    }

    #[test]
    fn enemy_turn_once_pool_1() {
        let h = Hud::enemy_turn(3, Rotation::Once, 1, 0, 2);
        assert!(matches!(
            h,
            Hud::EnemyTurnPool2 {
                turns: 3,
                first: 3,
                last: 4
            }
        ));
    }

    #[test]
    fn enemy_turn_once_pool_2() {
        let h = Hud::enemy_turn(3, Rotation::Once, 2, 0, 2);
        assert!(matches!(h, Hud::EnemyTurnPool3 { turns: 3, first: 5 }));
    }

    #[test]
    fn enemy_turn_loop_first_cycle() {
        let h = Hud::enemy_turn(3, Rotation::Loop { atk: 100 }, 0, 0, 2);
        assert!(matches!(h, Hud::EnemyTurnAct { turns: 3, act: 1 }));
    }

    #[test]
    fn enemy_turn_loop_after_cycles() {
        let h = Hud::enemy_turn(3, Rotation::Loop { atk: 100 }, 0, 2, 2);
        assert!(matches!(
            h,
            Hud::EnemyTurnActGrown {
                turns: 3,
                act: 1,
                atk: 200
            }
        ));
    }

    #[test]
    fn enemy_turn_pool_turns_min_one() {
        let h = Hud::enemy_turn(3, Rotation::Once, 0, 0, 0);
        assert!(matches!(h, Hud::EnemyTurnPool1 { turns: 3, last: 1 }));
    }

    #[test]
    fn fatigue_without_next_damage() {
        let h = Hud::fatigue(5, None);
        assert!(matches!(h, Hud::Fatigue { n: 5 }));
    }

    #[test]
    fn fatigue_with_next_damage() {
        let h = Hud::fatigue(5, Some(100));
        assert!(matches!(h, Hud::FatigueNext { n: 5, damage: 100 }));
    }

    #[test]
    fn enemy_speed_maps_all_variants() {
        assert!(matches!(Hud::enemy_speed(Speed::Manual), Hud::SpeedManual));
        assert!(matches!(Hud::enemy_speed(Speed::Slow), Hud::SpeedSlow));
        assert!(matches!(Hud::enemy_speed(Speed::Normal), Hud::SpeedNormal));
        assert!(matches!(Hud::enemy_speed(Speed::Fast), Hud::SpeedFast));
    }

    #[test]
    fn answers_maps_all_variants() {
        assert!(matches!(Hud::answers(Answers::Always), Hud::AnswersAlways));
        assert!(matches!(
            Hud::answers(Answers::WorthIt),
            Hud::AnswersWorthIt
        ));
        assert!(matches!(Hud::answers(Answers::Never), Hud::AnswersNever));
    }

    #[test]
    fn pile_title_maps_all_variants() {
        assert!(matches!(
            Hud::pile_title(PileName::Graveyard),
            Hud::YourGraveyard
        ));
        assert!(matches!(
            Hud::pile_title(PileName::Banished),
            Hud::YourBanished
        ));
        assert!(matches!(
            Hud::pile_title(PileName::Extra),
            Hud::YourVestiges
        ));
        assert!(matches!(Hud::pile_title(PileName::Deck), Hud::YourDeck));
        assert!(matches!(
            Hud::pile_title(PileName::EnemyGraveyard),
            Hud::EnemyGraveyard
        ));
        assert!(matches!(
            Hud::pile_title(PileName::EnemyBanished),
            Hud::EnemyBanished
        ));
    }

    #[test]
    fn pile_count_maps_player_piles() {
        assert!(matches!(
            Hud::pile_count(PileName::Graveyard),
            Hud::GraveyardCount
        ));
        assert!(matches!(
            Hud::pile_count(PileName::Banished),
            Hud::BanishedCount
        ));
        assert!(matches!(
            Hud::pile_count(PileName::Extra),
            Hud::VestigesCount
        ));
        assert!(matches!(Hud::pile_count(PileName::Deck), Hud::DeckCount));
    }

    #[test]
    fn pile_count_maps_enemy_piles() {
        assert!(matches!(
            Hud::pile_count(PileName::EnemyGraveyard),
            Hud::GraveyardCount
        ));
        assert!(matches!(
            Hud::pile_count(PileName::EnemyBanished),
            Hud::BanishedCount
        ));
    }

    #[test]
    fn say_simple_variant() {
        let line = Hud::EndTurn.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Hud");
        assert_eq!(line.name, "EndTurn");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_fields() {
        let line = Hud::Life { n: 20 }.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Hud");
        assert_eq!(line.name, "Life");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "n");
        assert_eq!(line.values[0].1, "20");
    }
}
