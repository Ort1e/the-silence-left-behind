//! The fight's question bar: what is asked, the buttons that answer, the end of the fight.

use crate::intent::Verb;

/// What a held card asks the player to choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Attack,
    Materials,
    Target,
}

super::keys::keys! { "Ask";
pub enum Ask {
    /// A question of the fight, in a sentence of its own.
    Question { text: String },
    Victory,
    Defeat,
    PickNextPowerTitle,
    PickNextPower,
    ActivateTag,
    ActivateOrCancel,
    ActivateOrLet,
    ActivateOrLetMore { more: usize },
    EnemyTurn,
    HandLimit,
    YourTurn,
    /// A drawn card that must be normal summoned (`MustNormalSummon`).
    MustSummon { name: String },
    YourTurnWith { lines: String },
    Activate { label: String },
    UseIt,
    LetAttack,
    LetResolve,
    SkipEffect,
    Confirm,
    Cancel,
    /// The `?` next to a question: what the help says about it.
    Help,
    NewFight,
    ReplaySeed,
    ChooseWhat,
    HeldAttack { name: String },
    HeldAttackOf { name: String, k: usize, n: usize },
    HeldMaterials { name: String },
    HeldMaterialsOf { name: String, k: usize, n: usize },
    HeldTarget { name: String },
    HeldTargetOf { name: String, k: usize, n: usize },
    Power,
    Card,
    /// An answering card, and where it is.
    InGraveyard { name: String },
    InBanished { name: String },
    VerbSummon,
    VerbSummonDefense,
    VerbActivate,
    VerbSet,
    VerbAttack,
    VerbPosition,
    VerbDiscard,
    VerbTake,
    VerbChoose,
    VerbEndTurn,
    VerbPass,
    VerbDecline,
    VerbPick,
    VerbDone,
    /// A localized verb and the card, power or button it applies to.
    VerbWith { verb: String, name: String },
}}

impl Ask {
    /// "Name: choose ... (2 of 3)."
    pub fn held(name: String, what: Choice, picked_of: Option<(usize, usize)>) -> Ask {
        match (what, picked_of) {
            (Choice::Attack, None) => Ask::HeldAttack { name },
            (Choice::Attack, Some((k, n))) => Ask::HeldAttackOf { name, k, n },
            (Choice::Materials, None) => Ask::HeldMaterials { name },
            (Choice::Materials, Some((k, n))) => Ask::HeldMaterialsOf { name, k, n },
            (Choice::Target, None) => Ask::HeldTarget { name },
            (Choice::Target, Some((k, n))) => Ask::HeldTargetOf { name, k, n },
        }
    }

    pub fn verb(v: Verb) -> Ask {
        match v {
            Verb::Summon => Ask::VerbSummon,
            Verb::SummonDefense => Ask::VerbSummonDefense,
            Verb::Activate => Ask::VerbActivate,
            Verb::Set => Ask::VerbSet,
            Verb::Attack => Ask::VerbAttack,
            Verb::Position => Ask::VerbPosition,
            Verb::Discard => Ask::VerbDiscard,
            Verb::Take => Ask::VerbTake,
            Verb::Choose => Ask::VerbChoose,
            Verb::EndTurn => Ask::VerbEndTurn,
            Verb::Pass => Ask::VerbPass,
            Verb::Decline => Ask::VerbDecline,
            Verb::Pick => Ask::VerbPick,
            Verb::Done => Ask::VerbDone,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::keys::Say;

    #[test]
    fn keys_group_is_ask() {
        assert!(Ask::KEYS.iter().all(|k| k.group == "Ask"));
    }

    #[test]
    fn held_attack_without_pick() {
        let a = Ask::held("Sword".to_string(), Choice::Attack, None);
        assert!(matches!(a, Ask::HeldAttack { .. }));
    }

    #[test]
    fn held_attack_with_pick() {
        let a = Ask::held("Sword".to_string(), Choice::Attack, Some((2, 3)));
        assert!(matches!(a, Ask::HeldAttackOf { k: 2, n: 3, .. }));
    }

    #[test]
    fn held_materials_without_pick() {
        let a = Ask::held("Golem".to_string(), Choice::Materials, None);
        assert!(matches!(a, Ask::HeldMaterials { .. }));
    }

    #[test]
    fn held_materials_with_pick() {
        let a = Ask::held("Golem".to_string(), Choice::Materials, Some((1, 2)));
        assert!(matches!(a, Ask::HeldMaterialsOf { k: 1, n: 2, .. }));
    }

    #[test]
    fn held_target_without_pick() {
        let a = Ask::held("Arrow".to_string(), Choice::Target, None);
        assert!(matches!(a, Ask::HeldTarget { .. }));
    }

    #[test]
    fn held_target_with_pick() {
        let a = Ask::held("Arrow".to_string(), Choice::Target, Some((3, 5)));
        assert!(matches!(a, Ask::HeldTargetOf { k: 3, n: 5, .. }));
    }

    #[test]
    fn held_preserves_name() {
        let a = Ask::held("Blade".to_string(), Choice::Attack, None);
        match a {
            Ask::HeldAttack { name } => assert_eq!(name, "Blade"),
            _ => panic!("wrong variant"),
        }
    }

    #[test]
    fn verb_maps_all_variants() {
        assert!(matches!(Ask::verb(Verb::Summon), Ask::VerbSummon));
        assert!(matches!(
            Ask::verb(Verb::SummonDefense),
            Ask::VerbSummonDefense
        ));
        assert!(matches!(Ask::verb(Verb::Activate), Ask::VerbActivate));
        assert!(matches!(Ask::verb(Verb::Set), Ask::VerbSet));
        assert!(matches!(Ask::verb(Verb::Attack), Ask::VerbAttack));
        assert!(matches!(Ask::verb(Verb::Position), Ask::VerbPosition));
        assert!(matches!(Ask::verb(Verb::Discard), Ask::VerbDiscard));
        assert!(matches!(Ask::verb(Verb::Take), Ask::VerbTake));
        assert!(matches!(Ask::verb(Verb::Choose), Ask::VerbChoose));
        assert!(matches!(Ask::verb(Verb::EndTurn), Ask::VerbEndTurn));
        assert!(matches!(Ask::verb(Verb::Pass), Ask::VerbPass));
        assert!(matches!(Ask::verb(Verb::Decline), Ask::VerbDecline));
        assert!(matches!(Ask::verb(Verb::Pick), Ask::VerbPick));
        assert!(matches!(Ask::verb(Verb::Done), Ask::VerbDone));
    }

    #[test]
    fn say_simple_variant() {
        let line = Ask::Victory.line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Ask");
        assert_eq!(line.name, "Victory");
        assert!(line.values.is_empty());
    }

    #[test]
    fn say_variant_with_string_field() {
        let line = Ask::Question {
            text: "Choose a target".to_string(),
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Ask");
        assert_eq!(line.name, "Question");
        assert_eq!(line.values.len(), 1);
        assert_eq!(line.values[0].0, "text");
        assert_eq!(line.values[0].1, "Choose a target");
    }

    #[test]
    fn say_variant_with_multiple_fields() {
        let line = Ask::HeldAttackOf {
            name: "Sword".to_string(),
            k: 2,
            n: 3,
        }
        .line(crate::text::Voice {
            lang: duel_core::Lang::En,
            content: duel_core::test_support::test_content(),
        });
        assert_eq!(line.group, "Ask");
        assert_eq!(line.name, "HeldAttackOf");
        assert_eq!(line.values.len(), 3);
        assert_eq!(line.values[0].0, "name");
        assert_eq!(line.values[0].1, "Sword");
        assert_eq!(line.values[1].0, "k");
        assert_eq!(line.values[1].1, "2");
        assert_eq!(line.values[2].0, "n");
        assert_eq!(line.values[2].1, "3");
    }
}
