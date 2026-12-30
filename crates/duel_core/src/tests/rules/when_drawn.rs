//! `WhenDrawn` where a scenario can't go: the bot, the enemy's deck and the opening hand. The rules themselves: scenarios
//! `triggers/a_drawn_curse_summons_itself` and those beside it.

use super::*;
use crate::bot;

/// The player's second turn, with Stage Fright drawn.
fn cursed() -> Game {
    let mut g = quiet(21, true);
    let curse = id(&g, "stage_fright");
    g.board.player.deck.push(curse);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    g
}

#[test]
fn the_bot_summons_what_it_must() {
    let mut g = cursed();
    let curse = id(&g, "stage_fright");
    assert!(g.board.player.hand.contains(&curse));
    let legal = g.legal_actions();
    assert!(!legal.is_empty());
    assert!(
        legal
            .iter()
            .all(|a| matches!(a, PlayerAction::NormalSummon { .. }))
    );
    let a = bot::choose(&g, &legal);
    g.apply(a).unwrap();
    assert!(g.board.player.graveyard.contains(&curse));
    assert!(g.legal_actions().contains(&PlayerAction::EndTurn));
}

#[test]
fn the_enemy_has_none() {
    let mut g = quiet(21, true);
    let curse = id(&g, "rotting_burden");
    g.board.enemy.deck.push(curse);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(!g.board.enemy.graveyard.contains(&curse));
}

/// An opening hand of curses, with the player first: they resolve before the first turn's own moves.
#[test]
fn a_curse_of_the_opening_hand_resolves_before_the_first_move() {
    let c = test_content();
    let curse = c.cards.find("rotting_burden").unwrap();
    let mut g = Game::new(
        c.rules.clone(),
        c.cards.clone(),
        c.enemy("gleaners").unwrap().clone(),
        21,
        PlayerSetup {
            deck: vec![curse; 8],
            player_first: Some(true),
            ..PlayerSetup::default()
        },
    );
    // Several at once: you are only asked their order.
    for _ in 0..3 {
        let legal = g.legal_actions();
        if legal.contains(&PlayerAction::EndTurn) {
            break;
        }
        g.apply(legal[0].clone()).unwrap();
    }
    assert!(g.board.player.graveyard.contains(&curse));
    assert!(g.board.player.monsters.iter().all(Option::is_none));
}
