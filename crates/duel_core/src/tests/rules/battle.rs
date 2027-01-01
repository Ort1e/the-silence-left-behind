//! Battles, what a scenario can't say: a target swapped in its zone during the window (engine state), and the phases
//! of each turn as events. The battle rules are scenarios (`scenarios/battle/`, `scenarios/responses/`).

use super::*;
use crate::game::{Assault, HeldAttack, Window};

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
fn a_target_replaced_during_the_window_is_attacked_again() {
    let mut g = attack_on_zone_0(6, "sexton");
    // A response took the target away and another monster came into its zone: the attack is declared
    // again, at the new monster (Knight, 1000 ATK, loses to Toothbearer's 1100).
    let knight = id(&g, "knight");
    let mut other = FieldMonster::new(knight, true);
    other.serial = 1000;
    g.board.player.monsters[0] = Some(other);
    let lp = g.board.player.life_points;
    g.apply(PlayerAction::Pass).unwrap();
    // The redeclared attack opens its window again (the set Downbeat can answer it).
    assert!(matches!(g.queue.window, Some(Window::Attack { .. })));
    g.apply(PlayerAction::Pass).unwrap();
    assert!(g.board.player.monsters[0].is_none(), "{:?}", g.log());
    assert_eq!(g.board.player.life_points, lp - 100, "{:?}", g.log());
}

/// The player's held attack on zone 0, waiting for its answers (engine state a response changed).
fn held_player_attack(g: &mut Game) {
    g.board.player.monsters[0] = monster(id(g, "sexton"));
    g.board.player.monsters[0].as_mut().unwrap().attacked = true;
    g.queue.attack = Some(HeldAttack {
        attack: Assault {
            who: Who::Player,
            zone: 0,
            target: Some(0),
        },
        negated: false,
        protected: false,
    });
}

/// A response took the attack's target away and another monster came into its zone.
fn target_replaced(g: &mut Game) {
    let mut knight = FieldMonster::new(id(g, "knight"), true);
    knight.serial = 1000;
    g.board.enemy.monsters[0] = Some(knight);
}

#[test]
fn a_changed_attack_is_declared_again_at_a_new_target() {
    let mut g = quiet(6, false);
    g.stepping = true;
    held_player_attack(&mut g);
    target_replaced(&mut g);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert!(
        matches!(g.queue.prompt, Some(Prompt::Redeclare { .. })),
        "{:?}",
        g.queue.prompt
    );
    let acts = g.legal_actions();
    assert!(acts.contains(&PlayerAction::Attack {
        attacker: 0,
        target: Some(0)
    }));
    assert!(acts.contains(&PlayerAction::Pass));
    // Redeclared at the new target: the battle happens (Sexton's 600 loses to Knight's 1000).
    let lp = g.board.enemy.life_points;
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(g.board.enemy.life_points, lp, "{:?}", g.log());
    assert!(g.board.player.monsters[0].is_none(), "{:?}", g.log());
    assert!(g.board.enemy.monsters[0].is_some());
}

#[test]
fn an_attack_not_redeclared_counts_as_spent() {
    let mut g = quiet(6, false);
    g.stepping = true;
    held_player_attack(&mut g);
    target_replaced(&mut g);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert!(matches!(g.queue.prompt, Some(Prompt::Redeclare { .. })));
    let lp = g.board.enemy.life_points;
    g.apply(PlayerAction::Pass).unwrap();
    assert!(g.queue.prompt.is_none());
    assert_eq!(g.board.enemy.life_points, lp, "{:?}", g.log());
    assert!(g.board.enemy.monsters[0].is_some(), "{:?}", g.log());
    // Not redeclared: the monster has spent its attack this turn.
    assert!(g.board.player.monsters[0].as_ref().unwrap().attacked);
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
