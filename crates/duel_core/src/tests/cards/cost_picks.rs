//! The costs you pick (banish, shuffle back, tribute, banish from the field) and Reprise's pick.

use super::*;
use crate::card::{Cost, Filter};
use crate::game::{CostPick, Prompt, Target};

fn cards(g: &Game, ids: &[&str]) -> Vec<CardId> {
    ids.iter().map(|s| id(g, s)).collect()
}

fn cost_options(g: &Game) -> Vec<CostPick> {
    match &g.queue.prompt {
        Some(Prompt::Cost { options, .. }) => options.clone(),
        other => panic!("no cost to pick: {other:?}"),
    }
}

const SPELL: PlayerAction = PlayerAction::ActivateSpell {
    hand: 0,
    target: None,
};

/// Rest, aimed at the set card.
const REST: PlayerAction = PlayerAction::ActivateSpell {
    hand: 0,
    target: Some(Target::EnemySpellTrap(0)),
};

/// Rest in the hand (banish 2 from the graveyard: destroy a spell/trap) against a set card.
fn rest_with(graveyard: &[&str]) -> Game {
    let mut g = quiet(30, true);
    g.board.player.hand = vec![id(&g, "rest")];
    g.board.player.graveyard = cards(&g, graveyard);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "gl_murder_of_crows"), true, 0);
    g
}

#[test]
fn you_pick_the_cards_a_banish_cost_takes() {
    let mut g = rest_with(&["sexton", "clangbone", "knell_golem"]);
    g.apply(REST).unwrap();
    assert_eq!(cost_options(&g).len(), 3, "{:?}", g.log());
    let golem = id(&g, "knell_golem");
    g.apply(PlayerAction::PayCost {
        pick: CostPick::Card(golem),
    })
    .unwrap();
    assert_eq!(cost_options(&g).len(), 2, "one card left to pick");
    let sexton = id(&g, "sexton");
    g.apply(PlayerAction::PayCost {
        pick: CostPick::Card(sexton),
    })
    .unwrap();
    assert!(g.queue.prompt.is_none());
    assert_eq!(g.board.player.banished, [golem, sexton]);
    assert!(g.board.player.graveyard.contains(&id(&g, "clangbone")));
    assert!(g.board.enemy.spell_traps[0].is_none(), "{:?}", g.log());
}

#[test]
fn no_question_without_a_choice() {
    // Exactly enough, or copies of one card.
    for graveyard in [
        &["sexton", "clangbone"][..],
        &["sexton", "sexton", "sexton"],
    ] {
        let mut g = rest_with(graveyard);
        g.apply(REST).unwrap();
        assert!(g.queue.prompt.is_none(), "{graveyard:?}");
        assert_eq!(g.board.player.banished.len(), 2);
    }
}

#[test]
fn downbeat_asks_which_monster_to_banish_then_negates() {
    let mut g = quiet(29, true);
    let downbeat = costly_downbeat(&mut g);
    g.board.player.spell_traps[0] = set_card(downbeat, true, 0);
    g.board.player.graveyard = cards(&g, &["sexton", "clangbone"]);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_twinblade"));
    g.apply(PlayerAction::EndTurn).unwrap();
    g.apply(PlayerAction::ActivateTrap {
        zone: 0,
        choice: None,
    })
    .unwrap();
    assert_eq!(cost_options(&g).len(), 2);
    let clangbone = id(&g, "clangbone");
    g.apply(PlayerAction::PayCost {
        pick: CostPick::Card(clangbone),
    })
    .unwrap();
    assert_eq!(g.board.player.banished, [clangbone]);
    assert_eq!(g.board.player.graveyard, cards(&g, &["sexton", "downbeat"]));
    let negated = g.log().iter().any(|l| l == "The attack is negated.");
    assert!(negated, "{:?}", g.log());
}

#[test]
fn you_pick_the_monster_a_tribute_cost_takes() {
    let mut g = rest_with(&[]);
    let rest = id(&g, "rest");
    g.reg.edit(rest).effects[0].cost = Some(Cost::Tribute {
        count: 1,
        filter: Filter::default(),
    });
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.player.monsters[2] = monster(id(&g, "clangbone"));
    g.apply(REST).unwrap();
    let mut zones = cost_options(&g);
    zones.sort_by_key(|p| format!("{p:?}"));
    assert_eq!(zones, [CostPick::Zone(0), CostPick::Zone(2)]);
    g.apply(PlayerAction::PayCost {
        pick: CostPick::Zone(0),
    })
    .unwrap();
    assert!(g.board.player.monsters[0].is_none());
    assert!(g.board.player.monsters[2].is_some());
}

/// Reprise in the hand and these banished.
fn reprise_with(banished: &[&str]) -> Game {
    let mut g = quiet(31, true);
    g.board.player.hand = vec![id(&g, "reprise")];
    g.board.player.banished = cards(&g, banished);
    g
}

fn recycle(g: &mut Game, card: &str) {
    let card = id(g, card);
    g.apply(PlayerAction::Recycle { card }).unwrap();
}

#[test]
fn reprise_shuffles_the_ones_you_pick_and_can_stop() {
    let mut g = reprise_with(&["sexton", "clangbone", "knell_golem", "hollow_plate"]);
    g.apply(SPELL).unwrap();
    assert!(g.legal_actions().contains(&PlayerAction::StopRecycling));
    assert_eq!(g.legal_actions().len(), 5, "4 cards, then stop");
    recycle(&mut g, "knell_golem");
    recycle(&mut g, "hollow_plate");
    g.apply(PlayerAction::StopRecycling).unwrap();
    assert!(g.queue.prompt.is_none());
    assert_eq!(g.board.player.banished, cards(&g, &["sexton", "clangbone"]));
    assert_eq!(g.board.player.hand.len(), 1, "2 shuffled: it draws");
}

#[test]
fn reprise_stops_asking_at_three() {
    let mut g = reprise_with(&["sexton", "clangbone", "knell_golem", "hollow_plate"]);
    g.apply(SPELL).unwrap();
    for card in ["sexton", "clangbone", "knell_golem"] {
        recycle(&mut g, card);
    }
    assert!(g.queue.prompt.is_none());
    assert_eq!(g.board.player.banished, cards(&g, &["hollow_plate"]));
}

#[test]
fn reprise_can_shuffle_nothing() {
    let mut g = reprise_with(&["sexton"]);
    g.apply(SPELL).unwrap();
    g.apply(PlayerAction::StopRecycling).unwrap();
    assert_eq!(g.board.player.banished, cards(&g, &["sexton"]));
    assert!(g.board.player.hand.is_empty());
}
