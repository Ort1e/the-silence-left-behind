//! The Burrowers: ambushes, the death that wakes one up, Hollow Roots.

use super::*;

/// A player turn against these Burrowers, set face-down, with Sexton (1900 ATK) and Clangbone on the field.
fn burrowers(hidden: &[&str]) -> Game {
    let c = test_content();
    let mut g = fight(c, "dirgewrought", "burrowers", 5, Some(false)).unwrap();
    g.enemy_ai.def_mut().pools = Default::default();
    let z = g.rules.zones;
    for s in [&mut g.board.player, &mut g.board.enemy] {
        s.monsters = vec![None; z];
        s.spell_traps = vec![None; z];
        s.field_spell = None;
        s.graveyard.clear();
    }
    for (z, s) in hidden.iter().enumerate() {
        let mut m = monster(id(&g, s)).unwrap();
        (m.face_down, m.attack_position) = (true, false);
        g.board.enemy.monsters[z] = Some(m);
    }
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    g.board.player.monsters[1] = monster(with_atk(&mut g, "clangbone", 1900));
    g
}

#[test]
fn gulletworm_swallows_the_attacker() {
    let mut g = burrowers(&["bu_gulletworm"]);
    attack(&mut g, 0);
    assert!(g.board.player.monsters[0].is_none(), "{:?}", g.log());
    assert!(
        g.board.enemy.monsters[0]
            .as_ref()
            .is_some_and(|m| !m.face_down)
    );
}

#[test]
fn kinkeeper_wakes_up_when_another_one_dies() {
    let mut g = burrowers(&["bu_rootgrub", "bu_kinkeeper"]);
    attack(&mut g, 0);
    // Rootgrub's own trigger didn't happen: no burn.
    assert_eq!(g.board.player.life_points, 8000);
    assert!(!g.face_down(Who::Enemy, 1));
    // Both have 1900 ATK: one of them is halved.
    assert_eq!(g.atk(Who::Player, 0) + g.atk(Who::Player, 1), 1900 + 950);
}

#[test]
fn hollow_roots_counts_emergences_not_revealed_monsters() {
    let mut g = burrowers(&["bu_loamjaw", "bu_spadeclaw"]);
    g.board.enemy.field_spell = set_card(id(&g, "bu_hollow_roots"), false, 0);
    attack(&mut g, 1);
    let counters = |g: &Game| g.board.enemy.field_spell.as_ref().unwrap().counters;
    assert_eq!(counters(&g), 0);
    let a = PlayerAction::Attack {
        attacker: 1,
        target: Some(0),
    };
    g.apply(a).unwrap();
    // Loamjaw emerges (1800 + 100).
    assert_eq!(counters(&g), 1);
}

#[test]
fn deepmaw_destroys_two_cards_when_it_emerges() {
    let mut g = burrowers(&["bu_deepmaw"]);
    let downbeat = id(&g, "downbeat");
    g.board.player.spell_traps[0] = set_card(downbeat, true, 0);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    // The strongest monster, then the set card.
    assert!(
        g.board.player.graveyard.contains(&downbeat),
        "{:?}",
        g.log()
    );
    assert!(g.board.player.graveyard.contains(&id(&g, "sexton")));
}
