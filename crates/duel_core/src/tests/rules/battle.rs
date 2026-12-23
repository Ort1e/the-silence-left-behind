//! Battles, what a scenario can't say: a target swapped in its zone during the window (engine state), and the phases
//! of each turn as events. The battle rules are scenarios (`scenarios/battle/`, `scenarios/responses/`).

use super::*;
use crate::game::Window;

/// The enemy's Toothbearer attacks the player's monster in zone 0, and a set Downbeat opens the window.
fn attack_on_zone_0(seed: u64, defender: &str) -> Game {
    let mut g = starter(seed, true);
    let (downbeat, lyre_wraith, toothbearer, defender) = (
        id(&g, "downbeat"),
        id(&g, "lyre_wraith"),
        id(&g, "rb_toothbearer"),
        id(&g, defender),
    );
    g.board.player.monsters = vec![None; g.rules.zones];
    g.board.player.monsters[0] = monster(defender);
    g.board.player.graveyard = vec![lyre_wraith];
    g.board.player.spell_traps[0] = set_card(downbeat, true, 0);
    g.board.enemy.monsters[0] = monster(toothbearer);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert!(
        matches!(
            g.queue.window,
            Some(Window::Attack {
                target: Some(0),
                ..
            })
        ),
        "{:?}",
        g.queue.window
    );
    g
}

#[test]
fn a_target_replaced_during_the_window_is_not_attacked() {
    let mut g = attack_on_zone_0(6, "sexton");
    // A response took the target away and another monster came into its zone: not the monster attacked
    // (Knight, 1000 ATK, would lose to Toothbearer).
    let knight = id(&g, "knight");
    let mut other = FieldMonster::new(knight, true);
    other.serial = 1000;
    g.board.player.monsters[0] = Some(other);
    let lp = g.board.player.life_points;
    g.apply(PlayerAction::Pass).unwrap();
    assert_eq!(
        g.board.player.monsters[0].as_ref().map(|m| m.card),
        Some(knight)
    );
    assert_eq!(g.board.player.life_points, lp);
}

#[test]
fn each_turn_goes_through_start_main_battle() {
    use crate::game::Phase;
    let mut g = quiet(6, false);
    g.stepping = true;
    assert_eq!(g.phase(), Phase::Main);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(g.phase(), Phase::Battle);
    g.take_events();
    g.apply(PlayerAction::EndTurn).unwrap();
    let mut phases = vec![];
    while g.outcome.is_none() && !g.legal_actions().contains(&PlayerAction::EndTurn) {
        if g.busy() {
            g.step();
        } else {
            g.apply(PlayerAction::Pass).unwrap();
        }
        for e in g.take_events() {
            if let GameEvent::PhaseStarted { who, phase } = e {
                phases.push((who, phase));
            }
        }
    }
    use Who::{Enemy, Player};
    let want = [
        (Enemy, Phase::Start),
        (Enemy, Phase::Main),
        (Enemy, Phase::Battle),
        (Player, Phase::Start),
        (Player, Phase::Main),
    ];
    assert_eq!(phases, want, "{:?}", g.log());
}
