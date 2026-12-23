//! The Gleaners' Accord summons: one herald and other monsters, levels adding up exactly.
//! Foehn (3) and Harmattan (2) are heralds; Zonda 1, Khamsin 4, Bise 4, Chinook 5 aren't.

use super::*;

const SOVEREIGN: &str = "gl_carrion_sovereign"; // level 8
const IRONQUILL: &str = "gl_ironquill"; // level 7

/// The Gleaners with this board, no card to draw and these vestiges.
fn board(monsters: &[&str], vestiges: &[&str]) -> Game {
    seeded(1, monsters, vestiges)
}

fn seeded(seed: u64, monsters: &[&str], vestiges: &[&str]) -> Game {
    let mut g = quiet(seed, true);
    g.enemy_ai.def_mut().tag_out = false;
    for p in &mut g.enemy_ai.def_mut().pools {
        p.vestiges = vestiges.iter().map(|s| s.to_string()).collect();
    }
    for (z, m) in monsters.iter().enumerate() {
        g.board.enemy.monsters[z] = monster(id(&g, m));
    }
    g
}

fn enemy_turn(g: &mut Game) {
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(g);
}

/// Who is on the field after the enemy turn, sorted.
fn after(monsters: &[&str], vestiges: &[&str]) -> Vec<String> {
    let mut g = board(monsters, vestiges);
    enemy_turn(&mut g);
    on_field(&g)
}

fn on_field(g: &Game) -> Vec<String> {
    let mut ids: Vec<String> = g
        .board
        .enemy
        .monsters
        .iter()
        .flatten()
        .map(|m| g.card(m.card).id.clone())
        .collect();
    ids.sort();
    ids
}

#[test]
fn exact_levels_summon_and_the_materials_go_to_the_graveyard() {
    let mut g = board(&["gl_foehn", "gl_chinook"], &[SOVEREIGN]);
    enemy_turn(&mut g);
    assert_eq!(on_field(&g), [SOVEREIGN]);
    for m in ["gl_foehn", "gl_chinook"] {
        assert!(g.board.enemy.graveyard.contains(&id(&g, m)), "{m}");
    }
    assert!(
        g.log()
            .iter()
            .any(|l| l.contains("accord summons Gleaner Carrion Sovereign"))
    );
}

#[test]
fn levels_must_match_exactly() {
    for (a, b) in [("gl_harmattan", "gl_bise"), ("gl_foehn", "gl_bise")] {
        // 6 and 7, for a level 8.
        assert_eq!(after(&[a, b], &[SOVEREIGN]).len(), 2, "{a} + {b}");
    }
    // 8, for a level 7.
    assert_eq!(after(&["gl_foehn", "gl_chinook"], &[IRONQUILL]).len(), 2);
}

#[test]
fn needs_exactly_one_herald() {
    // 4 + 4 = 8, no herald.
    assert_eq!(after(&["gl_khamsin", "gl_bise"], &[SOVEREIGN]).len(), 2);
    // 3 + 2 + 3 = 8, three heralds.
    let b = ["gl_foehn", "gl_harmattan", "gl_foehn"];
    assert_eq!(after(&b, &[SOVEREIGN]).len(), 3);
}

#[test]
fn three_materials() {
    let b = ["gl_zonda", "gl_harmattan", "gl_chinook"];
    assert_eq!(after(&b, &[SOVEREIGN]), [SOVEREIGN]);
}

#[test]
fn highest_attack_first_and_once_per_turn() {
    // Foehn + Chinook = 8, Foehn + Bise = 7: one summon only.
    let b = ["gl_foehn", "gl_chinook", "gl_bise"];
    assert_eq!(after(&b, &[IRONQUILL, SOVEREIGN]), ["gl_bise", SOVEREIGN]);
}

#[test]
fn face_down_monsters_and_bosses_are_not_materials() {
    let mut g = board(&["gl_foehn", "gl_chinook"], &[SOVEREIGN]);
    g.board.enemy.monsters[1].as_mut().unwrap().face_down = true;
    enemy_turn(&mut g);
    assert!(!g.board.enemy.on_field(id(&g, SOVEREIGN)));
    // A boss already there isn't summoned again, nor used: Ironquill (7) + Zonda (1) is no 8.
    let mut g = board(&["gl_foehn", IRONQUILL], &[SOVEREIGN]);
    let z = id(&g, IRONQUILL);
    g.board.enemy.monsters[2] = monster(id(&g, "gl_zonda"));
    enemy_turn(&mut g);
    assert!(g.board.enemy.on_field(z) && !g.board.enemy.on_field(id(&g, SOVEREIGN)));
}

#[test]
fn a_swarm_summon_can_be_material_the_same_turn() {
    let mut g = board(&["gl_chinook"], &[SOVEREIGN]);
    // Khamsin is drawn; its effect calls Foehn, the only other card of the pool.
    let mut summoned = false;
    for seed in 0..20 {
        let mut g2 = seeded(seed, &["gl_chinook"], &[SOVEREIGN]);
        g2.enemy_ai.def_mut().pools[0].monsters = vec!["gl_khamsin".into(), "gl_foehn".into()];
        enemy_turn(&mut g2);
        if g2.log().iter().any(|l| l.contains("Khamsin is summoned")) {
            assert!(
                g2.board.enemy.on_field(id(&g2, SOVEREIGN)),
                "{:?}",
                g2.log()
            );
            summoned = true;
        }
    }
    assert!(summoned);
    enemy_turn(&mut g);
    assert_eq!(on_field(&g), ["gl_chinook"]);
}
