//! A drawn card that must be summoned (`WhenDrawn`, `MustNormalSummon`) and the bot. The rules themselves: scenarios
//! `triggers/a_drawn_curse_must_be_summoned` and the four beside it; the opening hand can't be set by a scenario.

use super::*;
use crate::bot;

/// The player's second turn, with Rotting Burden drawn.
fn cursed() -> Game {
    let mut g = quiet(21, true);
    let curse = id(&g, "rotting_burden");
    g.board.player.deck.push(curse);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    g
}

#[test]
fn the_bot_summons_what_it_must() {
    let mut g = cursed();
    let curse = id(&g, "rotting_burden");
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
    assert!(g.legal_actions().contains(&PlayerAction::EndTurn));
}
