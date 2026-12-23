//! `fixed_zone`: the Gleaners always set Falling Wing in the middle zone, and keep it free for it.

use super::*;
use crate::game::GameEvent;

/// A quiet fight whose enemy sets only this trap, with the Gleaners' fixed zone.
fn setting(seed: u64, player_first: bool, trap: &str) -> Game {
    let mut g = quiet(seed, player_first);
    let def = g.enemy_ai.def_mut();
    def.fixed_zone = test_content().enemy("gleaners").unwrap().fixed_zone.clone();
    let traps = content::Pool {
        traps: vec![trap.to_string()],
        ..Default::default()
    };
    def.pools = [traps.clone(), traps.clone(), traps];
    g
}

/// The zones holding a set card on the enemy's side.
fn set_zones(g: &Game) -> Vec<usize> {
    (0..g.rules.zones)
        .filter(|&z| g.board.enemy.spell_traps[z].is_some())
        .collect()
}

fn enemy_turn(g: &mut Game) {
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(g);
}

#[test]
fn the_gleaners_set_falling_wing_in_the_middle() {
    let f = test_content()
        .enemy("gleaners")
        .unwrap()
        .fixed_zone
        .clone()
        .unwrap();
    assert_eq!((f.card.as_str(), f.zone), ("gl_falling_wing", 1));
    for seed in 0..10 {
        let mut g = setting(seed, true, "gl_falling_wing");
        enemy_turn(&mut g);
        assert_eq!(set_zones(&g), vec![1], "{:?}", g.log());
    }
}

#[test]
fn other_cards_leave_the_middle_free() {
    let mut g = setting(1, true, "gl_murder_of_crows");
    enemy_turn(&mut g);
    assert_eq!(
        set_zones(&g),
        vec![0],
        "the first free zone that isn't the middle"
    );
    // With the other zones full, the middle is used after all.
    let mut g = setting(1, true, "gl_murder_of_crows");
    let wind = id(&g, "gl_wind_tally");
    g.board.enemy.spell_traps[0] = set_card(wind, false, 0);
    g.board.enemy.spell_traps[2] = set_card(wind, false, 0);
    enemy_turn(&mut g);
    assert_eq!(set_zones(&g), vec![0, 1, 2]);
}

/// Falling Wing set in `zone` answers an attack; returns the `SameSpot` events seen.
fn falling_wing_from(zone: usize) -> usize {
    let mut g = setting(6, false, "gl_falling_wing");
    g.stepping = true;
    g.board.enemy.monsters[0] = monster(id(&g, "gl_foehn"));
    g.board.enemy.spell_traps[zone] = set_card(id(&g, "gl_falling_wing"), true, 0);
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    g.take_events();
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert!(
        g.log().iter().any(|l| l.contains("Falling Wing")),
        "{:?}",
        g.log()
    );
    g.take_events()
        .iter()
        .filter(|e| matches!(e, GameEvent::SameSpot { .. }))
        .count()
}

#[test]
fn falling_wing_from_the_middle_says_so() {
    assert_eq!(falling_wing_from(1), 1);
    assert_eq!(falling_wing_from(0), 0, "only from its usual zone");
}
