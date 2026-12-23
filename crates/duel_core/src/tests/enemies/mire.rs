//! The Mire: what it does when there is something to take, and when there is nothing.

use super::*;

/// Your turn against the Mire's pools replaced by one list for all three.
fn mire(monsters: &[&str], spells: &[&str]) -> Game {
    let mut g = quiet(5, false);
    g.enemy_ai.def_mut().tag_out = false;
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(monsters);
        p.spells = spells.iter().map(|s| s.to_string()).collect();
    }
    g
}

fn enemy_turn(g: &mut Game) {
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(g);
}

#[test]
fn it_keeps_its_spells_and_effects_for_something_to_take() {
    let mut g = mire(&["mi_peat_maw"], &["mi_silt_grip", "mi_peat_swallow"]);
    let before = g.log().len();
    enemy_turn(&mut g);
    let new = &g.log()[before..];
    assert!(!new.iter().any(|l| l.contains("activate")), "{new:?}");
    // Its once per fight wasn't spent: the next one finds something to return.
    // The pool doesn't summon a card already on the field.
    g.board.enemy.monsters = vec![None; 3];
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    enemy_turn(&mut g);
    assert!(g.board.player.monsters[0].is_none(), "{:?}", g.log());
}

#[test]
fn its_summon_holds_your_strongest_monster() {
    let mut g = mire(&["mi_reed_lurker"], &[]);
    g.board.player.monsters[0] = monster(id(&g, "clangbone"));
    g.board.player.monsters[1] = monster(id(&g, "sexton"));
    // Face-up defense walls: the lurker has nothing to attack.
    for m in g.board.player.monsters.iter_mut().flatten() {
        m.def_override = Some(3000);
        m.attack_position = false;
    }
    enemy_turn(&mut g);
    let held: Vec<bool> = g
        .board
        .player
        .monsters
        .iter()
        .flatten()
        .map(|m| m.cannot_attack)
        .collect();
    assert_eq!(held, [false, true], "{:?}", g.log());
}

#[test]
fn the_peat_maw_returns_a_monster_once_per_fight() {
    let mut g = mire(&["mi_peat_maw"], &[]);
    let sexton = with_atk(&mut g, "sexton", 1900);
    for m in g.board.player.monsters.iter_mut().take(2) {
        *m = monster(sexton);
    }
    enemy_turn(&mut g);
    assert_eq!(
        g.board.player.monsters.iter().flatten().count(),
        1,
        "{:?}",
        g.log()
    );
    let after = g.board.player.monsters.iter().flatten().count();
    for m in g.board.player.monsters.iter_mut().flatten() {
        m.def_override = Some(3000);
        m.attack_position = false;
    }
    g.board.enemy.monsters = vec![None; 3];
    enemy_turn(&mut g);
    let summoned = g.board.enemy.monsters.iter().flatten().count();
    assert_eq!(summoned, 1, "{:?}", g.log());
    assert_eq!(g.board.player.monsters.iter().flatten().count(), after);
}

#[test]
fn the_mire_loads_with_its_field_spell_and_no_tag_out() {
    let c = test_content();
    let e = c.enemy("mire").expect("the Mire");
    assert!(!e.tag_out && !e.boss);
    for p in &e.pools {
        assert!(!p.monsters.is_empty());
    }
    assert!(e.pools[0].spells.iter().any(|s| s == "mi_sunken_field"));
}
