//! The Symbiotes: what they gain from each other, and what is lost with one of them.

use super::*;

/// A player turn against these Symbiotes, with Sexton (1900 ATK) on the field.
fn symbiotes(theirs: &[&str]) -> Game {
    let mut g = quiet(5, false);
    g.enemy_ai.def_mut().tag_out = false;
    for (z, s) in theirs.iter().enumerate() {
        g.board.enemy.monsters[z] = monster(id(&g, s));
    }
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    g
}

fn atk(g: &Game, zone: usize) -> i32 {
    g.atk(Who::Enemy, zone)
}

#[test]
fn atk_grows_with_the_group_and_falls_with_it() {
    let mut g = symbiotes(&["sy_vinelet", "sy_nectar_stag", "sy_mosscap"]);
    // Vinelet: 2 others x 200, and Nectar Stag's 300, which doesn't boost itself.
    let all = (atk(&g, 0), atk(&g, 1), atk(&g, 2));
    assert_eq!(all, (1400 + 400 + 300, 1600, 1300 + 300));
    g.board.enemy.field_spell = set_card(id(&g, "sy_shared_canopy"), false, 0);
    let all = (atk(&g, 0), atk(&g, 1), atk(&g, 2));
    assert_eq!(all, (2100 + 200, 1600 + 200, 1600 + 200));
    attack(&mut g, 1);
    assert!(g.board.enemy.monsters[1].is_none(), "{:?}", g.log());
    assert_eq!((atk(&g, 0), atk(&g, 2)), (1400 + 200 + 100, 1300 + 100));
}

#[test]
fn barkbrother_protects_another_one_once_per_turn() {
    let mut g = symbiotes(&["sy_mosscap", "sy_barkbrother"]);
    g.board.player.monsters[1] = monster(with_atk(&mut g, "clangbone", 1900));
    let lp = g.board.enemy.life_points;
    attack(&mut g, 0);
    assert!(g.board.enemy.monsters[0].is_some(), "{:?}", g.log());
    assert_eq!(
        g.board.enemy.life_points,
        lp - 600,
        "the damage goes through"
    );
    let again = PlayerAction::Attack {
        attacker: 1,
        target: Some(0),
    };
    g.apply(again).unwrap();
    assert!(g.board.enemy.monsters[0].is_none());
}

#[test]
fn barkbrother_does_not_protect_itself() {
    let mut g = symbiotes(&["sy_mosscap", "sy_barkbrother"]);
    g.board.enemy.monsters[1].as_mut().unwrap().attack_position = true;
    attack(&mut g, 1);
    assert!(g.board.enemy.monsters[1].is_none());
}

#[test]
fn mosscap_heals_when_another_one_is_summoned_never_above_the_start() {
    let mut g = symbiotes(&["sy_mosscap"]);
    let max = g.enemy_ai.def.life_points;
    g.board.enemy.life_points = max - 500;
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(&["sy_vinelet"]);
    }
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.enemy.life_points, max - 200, "{:?}", g.log());
    g.board.player.monsters = vec![None; 3];
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(&["sy_burrfang"]);
    }
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.enemy.life_points, max);
}

#[test]
fn colony_heart_feeds_on_a_death_in_the_player_turn() {
    let mut g = symbiotes(&["sy_colony_heart", "sy_mosscap"]);
    g.board.enemy.life_points = 3000;
    g.board.player.turn_boosts.push((Default::default(), 500));
    attack(&mut g, 1);
    // Mosscap: 1300 + 300 against 2400.
    assert_eq!(g.board.enemy.life_points, 3000 - 800 + 500, "{:?}", g.log());
}

/// An enemy turn with only Pollen Drift to play, from this much life below the start.
fn pollen_drift(missing: i32) -> (Game, bool) {
    let mut g = symbiotes(&[]);
    g.board.enemy.life_points -= missing;
    for p in &mut g.enemy_ai.def_mut().pools {
        p.spells = vec!["sy_pollen_drift".to_owned()];
    }
    g.board.player.monsters = vec![None; 3];
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    let played = g.log().iter().any(|l| l.contains("Pollen Drift"));
    (g, played)
}

#[test]
fn a_heal_spell_is_not_played_at_full_life() {
    let max = symbiotes(&[]).enemy_ai.def.life_points;
    let (g, played) = pollen_drift(0);
    assert!(!played, "{:?}", g.log());
    let (g, played) = pollen_drift(200);
    assert!(played, "partly wasted: still played");
    assert_eq!(g.board.enemy.life_points, max);
}

#[test]
fn a_heal_trigger_at_full_life_is_kept_for_later() {
    let mut g = symbiotes(&["sy_colony_heart", "sy_mosscap", "sy_vinelet"]);
    g.board.player.monsters[1] = monster(with_atk(&mut g, "clangbone", 1900));
    // In defense: destroyed without damage.
    for z in [1, 2] {
        g.board.enemy.monsters[z].as_mut().unwrap().attack_position = false;
    }
    let max = g.board.enemy.life_points;
    attack(&mut g, 1);
    assert!(g.board.enemy.monsters[1].is_none(), "{:?}", g.log());
    assert!(
        !g.log().iter().any(|l| l.contains("recover")),
        "{:?}",
        g.log()
    );
    g.board.enemy.life_points = max - 800;
    let again = PlayerAction::Attack {
        attacker: 1,
        target: Some(2),
    };
    g.apply(again).unwrap();
    assert!(g.board.enemy.monsters[2].is_none(), "{:?}", g.log());
    assert_eq!(g.board.enemy.life_points, max - 300, "{:?}", g.log());
}

#[test]
fn mosscap_does_not_trigger_at_full_life() {
    let mut g = symbiotes(&["sy_mosscap"]);
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(&["sy_vinelet"]);
    }
    g.board.player.monsters = vec![None; 3];
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.enemy.monsters[1].is_some());
    assert!(
        !g.log().iter().any(|l| l.contains("recover")),
        "{:?}",
        g.log()
    );
}
