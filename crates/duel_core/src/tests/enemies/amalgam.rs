//! Ringborn's Amalgam summons: Shared Oath, 1 material from the field, the other from the field or the pool.

use super::*;

const OATH: &str = "rb_shared_oath";
const CHAMPION: &str = "rb_champion_of_sand";

/// Ringborn with this board, `drawn` as the pool's monsters, Shared Oath as its only spell.
fn board(monsters: &[&str], drawn: &[&str]) -> Game {
    seeded(1, monsters, drawn)
}

fn seeded(seed: u64, monsters: &[&str], drawn: &[&str]) -> Game {
    let mut g = quiet(seed, true);
    for p in &mut g.enemy_ai.def_mut().pools {
        *p = pool(drawn);
        p.spells = vec![OATH.into()];
        p.vestiges = vec![CHAMPION.into()];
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

#[test]
fn two_lowest_from_the_field() {
    let mut g = board(&["rb_tollhound", "rb_sandwarden", "rb_toothbearer"], &[]);
    enemy_turn(&mut g);
    assert!(
        g.log().iter().any(|l| l.contains("amalgamates")),
        "{:?}",
        g.log()
    );
    for m in ["rb_sandwarden", "rb_toothbearer"] {
        assert!(g.board.enemy.graveyard.contains(&id(&g, m)), "{m}");
    }
    assert!(!g.board.enemy.graveyard.contains(&id(&g, "rb_tollhound")));
}

#[test]
fn a_lone_monster_fuses_with_one_of_the_pool() {
    // The other two aren't Ringborn: no free zone, so no summon before the spell.
    let mut g = board(
        &["rb_toothbearer", "gl_bise", "gl_foehn"],
        &["rb_toothbearer", "rb_twinblade"],
    );
    g.enemy_ai.def_mut().tag_out = false;
    enemy_turn(&mut g);
    let (champion, toothbearer, twinblade) = (
        id(&g, CHAMPION),
        id(&g, "rb_toothbearer"),
        id(&g, "rb_twinblade"),
    );
    assert!(g.board.enemy.on_field(champion));
    // The pool's material is a card that wasn't on the field.
    let mut grave = g.board.enemy.graveyard.clone();
    grave.sort_unstable();
    let mut expected = vec![toothbearer, twinblade];
    expected.sort_unstable();
    assert_eq!(grave, expected);
}

#[test]
fn nothing_to_fuse_and_the_spell_is_not_played() {
    let played = |g: &Game| g.log().iter().any(|l| l.contains("Shared Oath"));
    // No Ringborn on the field, even with a full pool.
    let mut g = board(
        &["gl_bise", "gl_foehn", "gl_levanter"],
        &["rb_toothbearer", "rb_twinblade"],
    );
    enemy_turn(&mut g);
    assert!(!played(&g), "{:?}", g.log());
    // Only the monster summoned this turn: clearing the field is the answer.
    let mut g = board(&[], &["rb_toothbearer", "rb_twinblade"]);
    g.enemy_ai.def_mut().tag_out = false;
    enemy_turn(&mut g);
    assert!(g.log().iter().any(|l| l.contains("is summoned")));
    assert!(!played(&g), "{:?}", g.log());
    // Left there, it is a material the turn after.
    enemy_turn(&mut g);
    assert!(played(&g), "{:?}", g.log());
    // One monster, which is also the only card of the pool.
    let mut g = board(&["rb_toothbearer"], &["rb_toothbearer"]);
    enemy_turn(&mut g);
    assert!(!played(&g), "{:?}", g.log());
    // An Amalgam monster is no material, for another one either.
    let mut g = board(&[CHAMPION, "rb_toothbearer"], &[]);
    g.enemy_ai.def_mut().pools[0].vestiges = vec!["rb_sovereign_of_the_ring".into()];
    enemy_turn(&mut g);
    assert!(!played(&g), "{:?}", g.log());
}

#[test]
fn an_amalgam_tags_out_and_never_in() {
    let mut g = board(&["rb_toothbearer", "rb_sandwarden"], &[]);
    enemy_turn(&mut g);
    assert!(
        g.log()
            .iter()
            .any(|l| l.contains("Champion of Sand tags out"))
    );
    assert!(
        g.board.enemy.monsters.iter().all(Option::is_none),
        "the pool is empty and the vestiges don't tag in"
    );
}

#[test]
fn both_bosses_can_come() {
    let mut seen = std::collections::HashSet::new();
    for seed in 0..20 {
        let mut g = seeded(seed, &["rb_toothbearer", "rb_sandwarden"], &[]);
        g.enemy_ai.def_mut().pools[0].vestiges =
            vec![CHAMPION.into(), "rb_sovereign_of_the_ring".into()];
        g.enemy_ai.def_mut().tag_out = false;
        enemy_turn(&mut g);
        seen.extend(g.board.enemy.monsters.iter().flatten().map(|m| m.card));
    }
    assert_eq!(seen.len(), 2);
}
