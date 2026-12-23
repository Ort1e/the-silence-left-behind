//! Face-down monsters, what a scenario can't say: the name hidden in the text, and a field effect waiting (no real
//! Burrower has one). The rules: scenarios `enemies/face_down_*`, `enemies/unearth_*`.

use super::*;
use crate::card::{Effect, Emerge, Trigger};
use crate::game::Target;

/// A Ringborn monster (1400 / 400, or so) made into a burrower that burns 300 when it emerges.
fn burrower(g: &mut Game, s: &str, when: Emerge, action: Action) -> CardId {
    g.enemy_ai.def_mut().tag_out = false;
    let c = id(g, s);
    let d = g.reg.edit(c);
    d.burrow = Some(when);
    (d.atk, d.def, d.defense_position) = (1400, 1000, false);
    d.effects = vec![Effect {
        trigger: Trigger::OnEmerge,
        action,
        once_per_turn: false,
        once_per_fight: false,
        shared_answer: false,
        cost: None,
        mandatory: false,
        if_life_at_most: None,
    }];
    c
}

/// A player turn (the enemy went first), with a set enemy monster in zone 0 and Sexton (1900) against it.
fn set_up(when: Emerge, action: Action) -> (Game, CardId) {
    let mut g = quiet(5, false);
    let c = burrower(&mut g, "rb_toothbearer", when, action);
    g.board.enemy.monsters[0] = FieldMonster {
        face_down: true,
        ..monster(c).unwrap()
    }
    .into();
    g.board.enemy.monsters[0].as_mut().unwrap().attack_position = false;
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    (g, c)
}

#[test]
fn face_down_effects_hit_it_and_its_name_is_hidden() {
    let (mut g, c) = set_up(Emerge::TurnStart, Action::Burn(300));
    let target = Target::EnemyMonster(0);
    assert_eq!(g.target_name(&target), "enemy's face-down monster (zone 1)");
    g.powers = test_content()
        .archetype("dirgewrought")
        .unwrap()
        .powers
        .clone();
    g.power = g.powers.iter().position(|p| p.id == "cadenza").unwrap();
    g.board.player.energy = 3;
    let attack = PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    };
    assert!(!g.describe(&attack).contains(&g.name(c)));
    let a = PlayerAction::UsePower {
        choice: Some(target),
    };
    assert!(g.legal_actions().contains(&a));
    g.apply(a).unwrap();
    assert_eq!(g.board.enemy.graveyard, [c]);
}

#[test]
fn its_field_effects_wait_until_it_is_face_up() {
    let (mut g, c) = set_up(Emerge::AllyDestroyed, Action::Burn(300));
    g.reg.edit(c).effects[0].trigger = Trigger::Continuous;
    g.reg.edit(c).effects[0].action = Action::BurnEachTurn(500);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.player.life_points, 8000);
}
