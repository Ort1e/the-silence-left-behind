//! The Old Stag: one monster, what it wears, and the ground that makes it grow.

use super::*;

/// Your turn against the Stag, its pools replaced by one list for all three.
fn stag(spells: &[&str]) -> Game {
    let mut g = quiet(5, false);
    g.enemy_ai.def_mut().tag_out = false;
    g.enemy_ai.def_mut().lone = true;
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(&["os_yearling"]);
        p.spells = spells.iter().map(|s| s.to_string()).collect();
    }
    g
}

fn enemy_turn(g: &mut Game) {
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(g);
}

#[test]
fn it_wears_what_it_plays() {
    let mut g = stag(&["os_velvet", "os_crown"]);
    enemy_turn(&mut g);
    enemy_turn(&mut g);
    assert_eq!(g.atk(Who::Enemy, 0), 1400 + 200 + 300, "{:?}", g.log());
    assert_eq!(g.board.enemy.monsters.iter().flatten().count(), 1);
}

#[test]
fn the_rutting_ground_makes_it_grow_up_to_four_counters() {
    let mut g = stag(&["os_rutting_ground"]);
    enemy_turn(&mut g);
    assert_eq!(g.atk(Who::Enemy, 0), 1400, "{:?}", g.log());
    // A long fight: your life is refilled, and your hand stays under its limit.
    for n in 1..=6 {
        g.board.player.life_points = 8000;
        g.board.player.hand.clear();
        enemy_turn(&mut g);
        assert_eq!(g.atk(Who::Enemy, 0), 1400 + 100 * n.min(4), "{:?}", g.log());
    }
}

#[test]
fn the_old_stag_loads_alone_and_its_every_form_can_lose_an_equip() {
    let c = test_content();
    let e = c.enemy("old_stag").expect("the Old Stag");
    assert!(e.lone && !e.tag_out && !e.boss);
    assert_eq!(e.life_points, 8000);
    for p in &e.pools {
        assert_eq!(p.monsters.len(), 3);
        for id in &p.monsters {
            let d = c.cards.get(c.cards.id(id));
            let saves = |e: &crate::card::Effect| matches!(e.action, Action::UnequipInstead);
            assert!(d.effects.iter().any(saves), "{id}");
        }
    }
    assert!(e.pools[0].spells.iter().any(|s| s == "os_rutting_ground"));
}
