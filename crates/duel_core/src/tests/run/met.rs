//! Cards met in a run, and the flavor texts revealed at its end.

use super::*;
use crate::game::{GameEvent, Place, Spot, Who};
use std::collections::BTreeSet;

fn moved(card: CardId, who: Who, spot: Spot, face_down: bool) -> GameEvent {
    let at = |spot| Place { who, spot };
    GameEvent::Moved {
        card,
        from: at(Spot::Outside),
        to: at(spot),
        face_down,
    }
}

/// Every card has a text.
fn written() -> Content {
    let mut c = test_content().clone();
    c.set_flavors(|d| format!("About {}.", d.id));
    c
}

/// Every card has a text, and the class's own story is left out: what is revealed was met.
fn met_only() -> Content {
    let mut c = written();
    c.rules.flavor.class_reveals = 0;
    c
}

/// The story of each class comes in its order, a few texts a won run, then no more.
#[test]
fn a_won_run_tells_the_next_of_the_story() {
    let c = written();
    let n = c.rules.flavor.class_reveals;
    for class in &c.archetypes {
        let run = Run::new(&c, &class.id, 5).unwrap();
        assert!(run.met.is_empty(), "the story needs no card met");
        let mut revealed = BTreeSet::new();
        for part in class.story.chunks(n) {
            let new = run.reveal(&c, &revealed);
            let ids: Vec<&str> = new.iter().map(|&i| c.cards.get(i).id.as_str()).collect();
            assert_eq!(ids, part, "{}", class.id);
            revealed.extend(part.iter().cloned());
        }
        assert!(run.reveal(&c, &revealed).is_empty(), "{}", class.id);
    }
}

fn enemy_cards(c: &Content, enemy: &str) -> Vec<CardId> {
    c.cards_from(&format!("enemies/{enemy}"))
}

#[test]
fn only_what_the_player_saw_is_met() {
    let c = test_content();
    let card = enemy_cards(c, "thornledger")[0];
    let class = c.cards.id("sexton");
    let activated = |who, card| GameEvent::Activated {
        who,
        card: Some(card),
        place: None,
    };
    let turned = GameEvent::TurnedUp {
        who: Who::Enemy,
        zone: 0,
        card,
        attack_position: true,
    };
    let cases = [
        (moved(card, Who::Enemy, Spot::Monster(0), false), true),
        (moved(card, Who::Enemy, Spot::Field, false), true),
        (moved(card, Who::Enemy, Spot::Graveyard(0), false), true),
        (turned, true),
        (activated(Who::Enemy, card), true),
        (moved(card, Who::Enemy, Spot::SpellTrap(0), true), false),
        (moved(card, Who::Enemy, Spot::Hand(0), false), false),
        (moved(card, Who::Enemy, Spot::Outside, false), false),
        (moved(class, Who::Enemy, Spot::Graveyard(0), false), false),
        (activated(Who::Player, class), false),
    ];
    for (e, met) in cases {
        let mut run = Run::new(c, "dirgewrought", 1).unwrap();
        run.meet(c, &e);
        assert_eq!(!run.met.is_empty(), met, "{e:?}");
    }
}

/// Neither met nor revealed: their texts stay hidden.
#[test]
fn a_doctrines_enemy_cards_are_left_out() {
    let c = met_only();
    let doctrines: Vec<&str> = c
        .enemies
        .iter()
        .filter(|e| e.doctrine)
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(
        doctrines,
        ["dirgewrought", "gleaners", "lychgate", "ringborn"]
    );
    let mut run = Run::new(&c, "dirgewrought", 5).unwrap();
    for enemy in doctrines {
        for card in enemy_cards(&c, enemy) {
            run.meet(&c, &moved(card, Who::Enemy, Spot::Monster(0), false));
            assert!(run.met.is_empty());
            // A save made before the rule.
            run.met.insert(c.cards.get(card).id.clone());
            assert!(run.reveal(&c, &BTreeSet::new()).is_empty());
            run.met.clear();
        }
    }
}

/// The field spell the boss starts with is seen too.
#[test]
fn the_bosss_first_field_spell_is_met() {
    let c = test_content();
    let boss = c
        .enemies
        .iter()
        .find(|e| e.boss && e.start_field.is_some())
        .expect("a boss with a field");
    let setup = Setup {
        stepping: true,
        ..Setup::default()
    };
    let mut g = fight_with(c, "dirgewrought", &boss.id, 1, &setup).unwrap();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    for e in g.take_events() {
        run.meet(c, &e);
    }
    assert!(
        run.met
            .contains(boss.start_field.as_ref().expect("a field"))
    );
}

#[test]
fn a_won_run_reveals_texts_not_known_yet() {
    let c = met_only();
    let n = c.rules.flavor.boss_reveals;
    let mut run = Run::new(&c, "dirgewrought", 5).unwrap();
    for card in enemy_cards(&c, "thornledger") {
        run.meet(&c, &moved(card, Who::Enemy, Spot::Monster(0), false));
    }
    let staple = c.cards.get(c.staples()[0]).id.clone();
    run.cards = vec!["lyre_wraith".into(), staple.clone()];
    let mut revealed = BTreeSet::new();
    let all = run.met.len() + 1;
    let mut total = 0;
    loop {
        let new = run.reveal(&c, &revealed);
        assert_eq!(new, run.reveal(&c, &revealed), "the same draw");
        assert_eq!(new.len(), n.min(all - total));
        if new.is_empty() {
            break;
        }
        total += new.len();
        for card in new {
            let id = &c.cards.get(card).id;
            assert!(revealed.insert(id.clone()), "{id} twice");
        }
    }
    assert!(revealed.contains(&staple) && !revealed.contains("lyre_wraith"));
    assert_eq!(revealed.len(), all);
    let mut draws = Vec::new();
    for seed in 0..20 {
        run.seed = seed;
        draws.push(run.reveal(&c, &BTreeSet::new()));
    }
    draws.dedup();
    assert!(draws.len() > 10, "the seed decides");
}

#[test]
fn a_card_without_a_text_is_not_drawn() {
    let mut c = test_content().clone();
    c.set_flavors(|_| String::new());
    let mut run = Run::new(&c, "dirgewrought", 5).unwrap();
    for card in enemy_cards(&c, "thornledger") {
        run.meet(&c, &moved(card, Who::Enemy, Spot::Monster(0), false));
    }
    assert!(!run.met.is_empty() && run.reveal(&c, &BTreeSet::new()).is_empty());
}
