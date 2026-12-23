use super::*;
use duel_core::test_support::test_content;

fn voice() -> Voice<'static> {
    Voice {
        lang: duel_core::Lang::En,
        content: test_content(),
    }
}

#[test]
fn sentence_keys_group_is_told() {
    assert!(Sentence::KEYS.iter().all(|k| k.group == "Told"));
}

#[test]
fn told_activates_player() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Activates {
        who: Who::Player,
        card,
    }
    .line(v);
    assert_eq!(line.group, "Told");
    assert_eq!(line.name, "Activates");
    assert_eq!(line.values.len(), 1);
    assert_eq!(line.values[0].0, "name");
}

#[test]
fn told_activates_enemy() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Activates {
        who: Who::Enemy,
        card,
    }
    .line(v);
    assert_eq!(line.group, "Told");
    assert_eq!(line.name, "ActivatesEnemy");
}

#[test]
fn told_attacks_directly_player() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Player,
        card,
        target: None,
    }
    .line(v);
    assert_eq!(line.name, "AttacksDirectly");
}

#[test]
fn told_attacks_directly_enemy() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Enemy,
        card,
        target: None,
    }
    .line(v);
    assert_eq!(line.name, "AttacksDirectlyEnemy");
}

#[test]
fn told_attacks_monster_player() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let target = c.cards.id("knight");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Player,
        card,
        target: Some(Attacked::Monster(target)),
    }
    .line(v);
    assert_eq!(line.name, "AttacksMonster");
    assert_eq!(line.values.len(), 2);
    assert_eq!(line.values[0].0, "name");
    assert_eq!(line.values[1].0, "target");
}

#[test]
fn told_attacks_monster_enemy() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let target = c.cards.id("knight");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Enemy,
        card,
        target: Some(Attacked::Monster(target)),
    }
    .line(v);
    assert_eq!(line.name, "AttacksMonsterEnemy");
}

#[test]
fn told_attacks_face_down_player() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Player,
        card,
        target: Some(Attacked::FaceDown),
    }
    .line(v);
    assert_eq!(line.name, "AttacksFaceDown");
}

#[test]
fn told_attacks_face_down_enemy() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Attacks {
        who: Who::Enemy,
        card,
        target: Some(Attacked::FaceDown),
    }
    .line(v);
    assert_eq!(line.name, "AttacksFaceDownEnemy");
}

#[test]
fn told_damage_player() {
    let v = voice();
    let line = Told::Damage {
        who: Who::Player,
        amount: 100,
        left: 20,
    }
    .line(v);
    assert_eq!(line.name, "Damage");
    assert_eq!(line.values.len(), 2);
    assert_eq!(line.values[0].0, "amount");
    assert_eq!(line.values[0].1, "100");
    assert_eq!(line.values[1].0, "left");
    assert_eq!(line.values[1].1, "20");
}

#[test]
fn told_damage_enemy() {
    let v = voice();
    let line = Told::Damage {
        who: Who::Enemy,
        amount: 100,
        left: 20,
    }
    .line(v);
    assert_eq!(line.name, "DamageEnemy");
}

#[test]
fn told_pays_player() {
    let v = voice();
    let line = Told::Pays {
        who: Who::Player,
        amount: 50,
        left: 30,
    }
    .line(v);
    assert_eq!(line.name, "Pays");
}

#[test]
fn told_pays_enemy() {
    let v = voice();
    let line = Told::Pays {
        who: Who::Enemy,
        amount: 50,
        left: 30,
    }
    .line(v);
    assert_eq!(line.name, "PaysEnemy");
}

#[test]
fn told_recovers_player() {
    let v = voice();
    let line = Told::Recovers {
        who: Who::Player,
        amount: 10,
    }
    .line(v);
    assert_eq!(line.name, "Recovers");
}

#[test]
fn told_recovers_enemy() {
    let v = voice();
    let line = Told::Recovers {
        who: Who::Enemy,
        amount: 10,
    }
    .line(v);
    assert_eq!(line.name, "RecoversEnemy");
}

#[test]
fn told_fatigue_player() {
    let v = voice();
    let line = Told::Fatigue {
        who: Who::Player,
        count: 3,
    }
    .line(v);
    assert_eq!(line.name, "Fatigue");
}

#[test]
fn told_fatigue_enemy() {
    let v = voice();
    let line = Told::Fatigue {
        who: Who::Enemy,
        count: 3,
    }
    .line(v);
    assert_eq!(line.name, "FatigueEnemy");
}

#[test]
fn told_sets_monster_player() {
    let v = voice();
    let line = Told::SetsMonster { who: Who::Player }.line(v);
    assert_eq!(line.name, "SetsMonster");
    assert!(line.values.is_empty());
}

#[test]
fn told_sets_monster_enemy() {
    let v = voice();
    let line = Told::SetsMonster { who: Who::Enemy }.line(v);
    assert_eq!(line.name, "SetsMonsterEnemy");
}

#[test]
fn told_sets_card_player() {
    let v = voice();
    let line = Told::SetsCard { who: Who::Player }.line(v);
    assert_eq!(line.name, "SetsCard");
}

#[test]
fn told_sets_card_enemy() {
    let v = voice();
    let line = Told::SetsCard { who: Who::Enemy }.line(v);
    assert_eq!(line.name, "SetsCardEnemy");
}

#[test]
fn told_negated_by_some() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let by = c.cards.id("knight");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Negated { card, by: Some(by) }.line(v);
    assert_eq!(line.name, "NegatedBy");
    assert_eq!(line.values.len(), 2);
}

#[test]
fn told_negated_by_none() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::Negated { card, by: None }.line(v);
    assert_eq!(line.name, "Negated");
    assert_eq!(line.values.len(), 1);
}

#[test]
fn told_to_hand() {
    let c = test_content();
    let card = c.cards.id("sexton");
    let v = Voice {
        lang: duel_core::Lang::En,
        content: c,
    };
    let line = Told::ToHand { card }.line(v);
    assert_eq!(line.name, "ToHand");
}

#[test]
fn told_uses_power() {
    let v = voice();
    let line = Told::UsesPower {
        power: "blood_pact".to_string(),
    }
    .line(v);
    assert_eq!(line.name, "UsesPower");
    assert_eq!(line.values.len(), 1);
    assert_eq!(line.values[0].0, "name");
}
