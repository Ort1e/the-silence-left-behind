//! The generic staples and the event cards.

use super::*;
use crate::content::GENERIC;
use crate::run::reward::reward_pool;

/// Your turn, `hand` in your hand, an empty board.
fn with_hand(hand: &[&str]) -> Game {
    let mut g = quiet(21, false);
    g.board.player.hand = hand.iter().map(|s| id(&g, s)).collect();
    g
}

fn activations(g: &Game, card: &str) -> Vec<PlayerAction> {
    let c = id(g, card);
    let mut out = g.legal_actions();
    out.retain(
        |a| matches!(a, PlayerAction::ActivateSpell { hand, .. } if g.board.player.hand[*hand] == c),
    );
    out
}

#[test]
fn no_reward_holds_them_and_the_staple_pool_has_no_event_card() {
    let c = test_content();
    let pool = reward_pool(c, "dirgewrought", 0);
    let staples = c.staples();
    assert_eq!(staples.len(), 9);
    let events = c.event_cards();
    assert_eq!(events.len(), 2);
    assert!(events.iter().all(|id| !staples.contains(id)));
    assert!(c.cards_from(GENERIC).iter().all(|id| !pool.contains(id)));
}

#[test]
fn cold_embers_discards_one_and_draws_two() {
    let mut g = with_hand(&["cold_embers"]);
    assert!(
        activations(&g, "cold_embers").is_empty(),
        "nothing to discard but itself"
    );
    g = with_hand(&["cold_embers", "sexton", "reprise"]);
    let deck = g.board.player.deck.len();
    g.apply(activations(&g, "cold_embers")[0].clone()).unwrap();
    assert!(matches!(g.queue.prompt, Some(Prompt::DiscardCost { .. })));
    assert_eq!(
        g.board.player.deck.len(),
        deck,
        "nothing drawn before the cost"
    );
    let hand = g
        .board
        .player
        .hand
        .iter()
        .position(|&c| c == id(&g, "reprise"));
    g.apply(PlayerAction::DiscardCost {
        hand: hand.unwrap(),
    })
    .unwrap();
    assert_eq!(g.board.player.deck.len(), deck - 2);
    assert_eq!(g.board.player.hand.len(), 3);
    let want = [id(&g, "reprise"), id(&g, "cold_embers")];
    assert_eq!(g.board.player.graveyard, want, "the cost, then the spell");
}

#[test]
fn a_second_copy_pays_for_the_first() {
    let mut g = with_hand(&["cold_embers", "cold_embers"]);
    g.apply(activations(&g, "cold_embers")[0].clone()).unwrap();
    assert!(g.queue.prompt.is_none(), "one card: nothing to ask");
    assert_eq!(g.board.player.graveyard.len(), 2);
}

#[test]
fn a_negated_spell_has_its_cost_paid() {
    let mut g = with_hand(&["cold_embers", "sexton", "reprise"]);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_sovereign_of_the_ring"));
    let deck = g.board.player.deck.len();
    g.apply(activations(&g, "cold_embers")[0].clone()).unwrap();
    g.apply(PlayerAction::DiscardCost { hand: 0 }).unwrap();
    assert_eq!(g.board.player.deck.len(), deck, "negated: no draw");
    let mut graveyard = g.board.player.graveyard.clone();
    graveyard.sort_unstable();
    let mut want = vec![id(&g, "sexton"), id(&g, "cold_embers")];
    want.sort_unstable();
    assert_eq!(graveyard, want);
}

#[test]
fn fallen_trunk_destroys_the_chosen_monster() {
    let mut g = with_hand(&["fallen_trunk", "sexton"]);
    assert!(activations(&g, "fallen_trunk").is_empty(), "no target");
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.board.enemy.monsters[2] = monster(id(&g, "rb_sandwarden"));
    let acts = activations(&g, "fallen_trunk");
    assert_eq!(acts.len(), 2);
    g.apply(acts[1].clone()).unwrap();
    assert!(g.board.enemy.monsters[2].is_none() && g.board.enemy.monsters[0].is_some());
    assert!(g.board.player.hand.is_empty());
}

#[test]
fn root_pry_hits_spells_traps_and_the_field_spell() {
    let mut g = with_hand(&["root_pry", "sexton"]);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    assert!(activations(&g, "root_pry").is_empty(), "no spell or trap");
    g.board.enemy.spell_traps[1] = set_card(id(&g, "rb_yield"), true, 0);
    g.board.enemy.field_spell = set_card(id(&g, "rb_overgrown_ring"), false, 0);
    let acts = activations(&g, "root_pry");
    assert_eq!(acts.len(), 2);
    g.apply(acts[0].clone()).unwrap();
    assert!(g.board.enemy.spell_traps[1].is_none() || g.board.enemy.field_spell.is_none());
    assert!(g.board.player.hand.is_empty(), "the discard is its cost");
}

#[test]
fn root_pry_needs_a_card_to_discard() {
    let mut g = with_hand(&["root_pry"]);
    g.board.enemy.spell_traps[1] = set_card(id(&g, "rb_yield"), true, 0);
    assert!(activations(&g, "root_pry").is_empty());
}

#[test]
fn second_breath_revives_any_monster() {
    let mut g = with_hand(&["second_breath"]);
    g.board.player.graveyard = vec![id(&g, "reprise")];
    assert!(activations(&g, "second_breath").is_empty(), "no monster");
    let golem = id(&g, "hollow_plate");
    g.board.player.graveyard.push(golem);
    g.apply(activations(&g, "second_breath")[0].clone())
        .unwrap();
    // The special summon asks its battle position first.
    g.apply(PlayerAction::SummonPosition { defense: false })
        .unwrap();
    assert!(
        g.board
            .player
            .monsters
            .iter()
            .flatten()
            .any(|m| m.card == golem)
    );
}

#[test]
fn the_blade_goes_on_the_chosen_monster_and_pierces() {
    let mut g = with_hand(&["rust_eaten_blade"]);
    assert!(activations(&g, "rust_eaten_blade").is_empty(), "no monster");
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.player.monsters[1] = monster(id(&g, "clangbone"));
    g.board.enemy.monsters[0] = Some(FieldMonster::new(id(&g, "rb_toothbearer"), false));
    let before = g.atk(Who::Player, 1);
    let acts = activations(&g, "rust_eaten_blade");
    assert_eq!(acts.len(), 2);
    g.apply(acts[1].clone()).unwrap();
    assert_eq!(g.atk(Who::Player, 1), before + 700);
    let (lp, def) = (g.board.enemy.life_points, g.def(Who::Enemy, 0));
    g.apply(PlayerAction::Attack {
        attacker: 1,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(g.board.enemy.life_points, lp - (before + 700 - def));
}

#[test]
fn the_blade_falls_with_its_monster() {
    let mut g = with_hand(&["rust_eaten_blade"]);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.apply(activations(&g, "rust_eaten_blade")[0].clone())
        .unwrap();
    let mut boss = FieldMonster::new(id(&g, "rb_toothbearer"), true);
    boss.atk_override = Some(5000);
    g.board.enemy.monsters[0] = Some(boss);
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert!(g.board.player.monsters[0].is_none());
    assert!(g.board.player.spell_traps.iter().all(Option::is_none));
    assert!(
        g.board
            .player
            .graveyard
            .contains(&id(&g, "rust_eaten_blade"))
    );
}

#[test]
fn black_water_negates_an_attack_for_free() {
    let mut g = quiet(6, true);
    g.board.player.spell_traps[0] = set_card(id(&g, "black_water"), true, 0);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.apply(PlayerAction::EndTurn).unwrap();
    let lp = g.board.player.life_points;
    g.apply(PlayerAction::ActivateSet {
        zone: 0,
        choice: None,
    })
    .unwrap();
    assert_eq!(g.board.player.life_points, lp);
    assert_eq!(g.board.player.graveyard, [id(&g, "black_water")]);
}
