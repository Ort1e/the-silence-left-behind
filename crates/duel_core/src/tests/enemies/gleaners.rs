//! The Gleaners: no tag-out, turn-start counters, the pool swarm, Foehn, Falling Wing (Accord: `accord.rs`).

use super::*;

/// A quiet fight played by the Gleaners' rules (no tag-out), with this monster pool everywhere.
fn gleaners(seed: u64, player_first: bool, monsters: &[&str]) -> Game {
    let mut g = quiet(seed, player_first);
    g.enemy_ai.def_mut().tag_out = false;
    g.enemy_ai.def_mut().pools = [pool(monsters), pool(monsters), pool(monsters)];
    g
}

fn zones_with(g: &Game, w: Who) -> usize {
    g.side(w).monsters.iter().flatten().count()
}

#[test]
fn wind_tally_counts_turns_and_gleaners_stay() {
    let mut g = gleaners(3, true, &[]);
    let bise = id(&g, "gl_bise");
    g.board.enemy.monsters[0] = monster(bise);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "gl_wind_tally"), false, 0);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    let counters = g.board.enemy.spell_traps[0].as_ref().unwrap().counters;
    assert_eq!(counters, 1, "a counter at the start of the enemy turn");
    assert_eq!(g.atk(Who::Enemy, 0), g.card(bise).atk + 100);
    assert!(
        g.board.enemy.monsters[0]
            .as_ref()
            .is_some_and(|m| m.card == bise),
        "Bise battled and stays on the field"
    );
}

#[test]
fn swarm_needs_another_gleaner() {
    let summons = |g: &Game| g.log().iter().filter(|l| l.contains("is summoned")).count();
    let mut alone = false;
    let mut with_bora = false;
    for seed in 0..40 {
        // Alone, Khamsin's effect does nothing.
        let mut g = gleaners(seed, true, &["gl_khamsin", "gl_chinook"]);
        g.apply(PlayerAction::EndTurn).unwrap();
        run_out_windows(&mut g);
        if g.board.enemy.on_field(id(&g, "gl_khamsin")) {
            assert_eq!(summons(&g), 1, "{:?}", g.log());
            alone = true;
        }
        // With Bise on the field, Khamsin calls Chinook from the pool.
        let mut g = gleaners(seed, true, &["gl_khamsin", "gl_chinook"]);
        g.board.enemy.monsters[0] = monster(id(&g, "gl_bise"));
        g.apply(PlayerAction::EndTurn).unwrap();
        run_out_windows(&mut g);
        if g.board.enemy.on_field(id(&g, "gl_khamsin")) {
            assert!(
                g.board.enemy.on_field(id(&g, "gl_chinook")),
                "{:?}",
                g.log()
            );
            with_bora = true;
        }
    }
    assert!(alone && with_bora, "some seed summons Khamsin");
}

#[test]
fn gale_halves_the_strongest_monster() {
    let mut g = gleaners(5, true, &["gl_foehn"]);
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    g.board.player.monsters[1] = monster(with_atk(&mut g, "lyre_wraith", 1700));
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(
        g.log()
            .iter()
            .any(|l| l == "Dirgewrought Sexton's ATK is halved.")
    );
    let sexton = g
        .board
        .player
        .monsters
        .iter()
        .flatten()
        .find(|m| m.card == id(&g, "sexton"));
    assert!(sexton.is_none_or(|m| m.atk_override == Some(950)));
}

#[test]
fn falling_wing_tributes_a_gleaner_and_destroys_two() {
    let mut g = gleaners(6, false, &[]);
    let (foehn, bise) = (id(&g, "gl_foehn"), id(&g, "gl_bise"));
    g.board.enemy.monsters[0] = monster(foehn);
    g.board.enemy.monsters[1] = monster(bise);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "gl_falling_wing"), true, 0);
    g.board.player.monsters[0] = monster(with_atk(&mut g, "sexton", 1900));
    g.board.player.monsters[1] = monster(with_atk(&mut g, "lyre_wraith", 1700));
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(1),
    })
    .unwrap();
    assert!(
        g.board.enemy.graveyard.contains(&foehn),
        "Foehn (lowest ATK) is tributed"
    );
    assert!(g.board.enemy.on_field(bise));
    assert_eq!(zones_with(&g, Who::Player), 0, "{:?}", g.log());
}

#[test]
fn an_enemy_going_first_plays_its_whole_first_turn() {
    let c = test_content();
    let e = c.enemy("gleaners").unwrap().clone();
    let g = Game::new(
        c.rules.clone(),
        c.cards.clone(),
        e,
        1,
        PlayerSetup {
            deck: c.expand(&c.archetype("dirgewrought").unwrap().starter.main),
            player_first: Some(false),
            ..PlayerSetup::default()
        },
    );
    assert!(zones_with(&g, Who::Enemy) >= 1, "its first turn summons");
    assert!(
        g.board
            .enemy
            .spell_traps
            .iter()
            .flatten()
            .any(|st| st.face_down),
        "and sets a trap"
    );
}
