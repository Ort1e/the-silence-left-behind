//! The generic relics' hooks.

use super::*;

fn relic(id: &str) -> content::RelicDef {
    test_content().relic("dirgewrought", id).unwrap().clone()
}

/// A fight from its start, at `life`.
fn opening(relics: &[&str], life: i32, player_first: bool) -> Game {
    let setup = Setup {
        relics: relics.iter().map(|s| (*s).to_owned()).collect(),
        player_first: Some(player_first),
        player_life: Some(life),
        ..Setup::default()
    };
    fight_with(test_content(), "dirgewrought", "ringborn", 4, &setup).unwrap()
}

/// An empty board with one relic.
fn quiet_with(id: &str, player_first: bool) -> Game {
    let mut g = quiet(21, player_first);
    g.board.player.perks.owned = vec![relic(id)];
    g.enemy_ai.def_mut().tag_out = false;
    g
}

fn strong(g: &Game, id_: &str, atk: i32) -> Option<FieldMonster> {
    let mut m = FieldMonster::new(id(g, id_), true);
    m.atk_override = Some(atk);
    Some(m)
}

#[test]
fn every_neutral_relic_is_found_once_and_no_event_one() {
    let c = test_content();
    let neutral = c.relics.iter().filter(|r| !r.event_only).count();
    let mut run = crate::run::Run::new(c, "dirgewrought", 8).unwrap();
    run.relics.clear();
    for _ in 0..neutral {
        assert!(run.find_generic_relic(c).is_some());
    }
    assert_eq!(run.find_generic_relic(c), None);
    let all: std::collections::HashSet<_> = run.relics.iter().collect();
    assert_eq!(all.len(), neutral);
}

#[test]
fn flask_heals_up_to_the_maximum() {
    for (life, want) in [(3000, 3500), (7800, 8000), (8000, 8000)] {
        let g = opening(&["travelers_flask"], life, true);
        assert_eq!(g.board.player.life_points, want);
    }
}

#[test]
fn compass_draws_on_the_first_turn_only() {
    let base = opening(&[], 8000, true);
    let mut g = opening(&["worn_compass"], 8000, true);
    assert_eq!(g.board.player.hand.len(), base.board.player.hand.len() + 1);
    let hand = g.board.player.hand.len();
    g.enemy_ai.def_mut().pools = Default::default();
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.player.hand.len(), hand + 1, "the normal draw");
    // Going second: the extra card comes with the first draw.
    let setup = |relics: &[&str]| {
        let mut g = opening(relics, 8000, false);
        run_out_windows(&mut g);
        g.board.player.hand.len()
    };
    assert_eq!(setup(&["worn_compass"]), setup(&[]) + 1);
}

#[test]
fn thorn_lowers_the_first_battle_damage_only() {
    let mut g = quiet_with("iron_thorn", true);
    g.board.enemy.monsters[0] = strong(&g, "rb_toothbearer", 1200);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert_eq!(g.board.player.life_points, 8000 - 200);
    g.apply(PlayerAction::EndTurn).unwrap();
    let after = g.board.player.life_points;
    assert_eq!(after, 8000 - 200 - 1200);
}

#[test]
fn thorn_is_used_up_by_a_small_hit_but_not_by_burn() {
    let mut g = quiet_with("iron_thorn", true);
    // Burns 200 a turn, before the attacks.
    let ledger = id(&g, "tl_scorched_ledger");
    g.board.enemy.field_spell = set_card(ledger, false, 0);
    let burn = match g.card(ledger).effects[0].action {
        Action::BurnEachTurn(v) => v,
        _ => panic!("Scorched Ledger burns"),
    };
    g.board.enemy.monsters[0] = strong(&g, "rb_toothbearer", 200);
    g.board.enemy.monsters[1] = strong(&g, "rb_toothbearer", 200);
    g.apply(PlayerAction::EndTurn).unwrap();
    assert_eq!(g.board.player.life_points, 8000 - burn - 200);
}

#[test]
fn charm_boosts_the_first_summon_until_the_end_of_the_turn() {
    let mut g = quiet_with("hunters_charm", true);
    g.board.player.hand = vec![id(&g, "sexton"), id(&g, "second_breath")];
    g.board.player.graveyard = vec![id(&g, "hollow_plate")];
    let summon = PlayerAction::NormalSummon {
        hand: 0,
        tributes: vec![],
        defense: false,
    };
    g.apply(summon).unwrap();
    while g.queue.prompt.is_some() {
        g.apply(g.legal_actions().last().unwrap().clone()).unwrap();
    }
    let base = g.card(id(&g, "sexton")).atk;
    assert_eq!(g.atk(Who::Player, 0), base + 300);
    let hand = g
        .board
        .player
        .hand
        .iter()
        .position(|&c| c == id(&g, "second_breath"));
    let breath = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::ActivateSpell { hand: h, .. } if Some(*h) == hand));
    g.apply(breath.unwrap()).unwrap();
    // The revived monster's position is asked first.
    g.apply(PlayerAction::SummonPosition { defense: false })
        .unwrap();
    let second = g.board.player.monsters[1].as_ref().unwrap().card;
    assert_eq!(g.atk(Who::Player, 1), g.card(second).atk, "only the first");
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.atk(Who::Player, 0), base);
}

#[test]
fn coin_heals_on_the_first_loss_only() {
    let mut g = quiet_with("ashen_coin", false);
    g.board.player.life_points = 5000;
    g.board.enemy.monsters[0] = strong(&g, "rb_toothbearer", 3000);
    for (zone, want) in [(0, 5000 + 800 - 1000), (1, 4800 - 1000)] {
        g.board.player.monsters[zone] = strong(&g, "sexton", 2000);
        g.apply(PlayerAction::Attack {
            attacker: zone,
            target: Some(0),
        })
        .unwrap();
        assert_eq!(g.board.player.life_points, want);
    }
}

#[test]
fn bell_weakens_enemies_until_the_end_of_their_first_turn() {
    let mut g = opening(&["quiet_bell"], 8000, true);
    g.enemy_ai.def_mut().pools = Default::default();
    g.enemy_ai.def_mut().tag_out = false;
    g.board.enemy.monsters[0] = strong(&g, "rb_toothbearer", 1500);
    g.board.enemy.monsters[1] = strong(&g, "rb_toothbearer", 100);
    assert_eq!(g.atk(Who::Enemy, 0), 500);
    assert_eq!(g.atk(Who::Enemy, 1), 0, "never under 0");
    let lp = g.board.player.life_points;
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.player.life_points, lp - 500);
    assert_eq!(g.atk(Who::Enemy, 0), 1500);
}
