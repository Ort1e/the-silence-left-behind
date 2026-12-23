//! Lychgate: what is banished pays and comes back.

use super::*;

#[test]
fn lychgate_loads_as_a_doctrine_and_its_keeper_is_never_drawn() {
    let c = test_content();
    let e = c.enemy("lychgate").expect("Lychgate");
    assert!(e.doctrine && !e.tag_out && !e.boss);
    assert_eq!(e.life_points, 8000);
    assert!(e.pools[1].spells.iter().any(|s| s == "threshold"));
    assert_eq!(e.pools[2].beyond, ["keeper"]);
    for p in &e.pools {
        assert!(!p.monsters.iter().any(|m| m == "keeper"));
    }
}

#[test]
fn the_lintel_sends_one_of_the_pool_through_the_gate() {
    let mut g = quiet(5, false);
    g.enemy_ai.def_mut().tag_out = false;
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(&["lintel"]);
        p.beyond = vec!["bearer".into()];
    }
    // Lintel is level 5: since 2026-11-28 the enemy tributes for it too.
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    let lp = g.board.enemy.life_points;
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.enemy.on_field(id(&g, "lintel")), "{:?}", g.log());
    assert!(g.board.enemy.on_field(id(&g, "bearer")), "{:?}", g.log());
    assert_eq!(g.board.enemy.life_points, lp - 500);
}
