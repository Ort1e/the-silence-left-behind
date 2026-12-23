//! Thornledger: turn-start burns (Scorched Ledger, Ember Maid), Reckoning, Scorch (you choose).

use super::*;

#[test]
fn burning_land_burns_at_the_start_of_each_enemy_turn() {
    let mut g = quiet(3, true);
    g.board.enemy.field_spell = set_card(id(&g, "tl_scorched_ledger"), false, 0);
    g.board.enemy.monsters[0] = monster(id(&g, "tl_ember_maid"));
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    // Ember Maid has 1300 ATK and attacks directly too.
    assert_eq!(
        g.board.player.life_points,
        8000 - 400 - 300 - 1300,
        "{:?}",
        g.log()
    );
    assert!(
        g.log()
            .iter()
            .any(|l| l == "Thornledger Scorched Ledger burns.")
    );
}

#[test]
fn turn_start_burns_work_for_the_player_too() {
    let mut g = quiet(4, true);
    g.board.player.field_spell = set_card(id(&g, "tl_scorched_ledger"), false, 0);
    let lp = g.board.enemy.life_points;
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.enemy.life_points, lp - 400, "{:?}", g.log());
}

#[test]
fn face_down_cards_dont_burn() {
    let mut g = quiet(3, true);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "tl_scorched_ledger"), true, 0);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.player.life_points, 8000);
}

#[test]
fn magic_cylinder_reflects_the_attack() {
    let mut g = quiet(5, false);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "tl_reckoning"), true, 0);
    let sexton = id(&g, "sexton");
    g.board.player.monsters[0] = monster(sexton);
    let lp = g.board.enemy.life_points;
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: None,
    })
    .unwrap();
    assert_eq!(g.board.enemy.life_points, lp, "the attack is negated");
    assert_eq!(g.board.player.life_points, 8000 - g.card(sexton).atk);
    assert!(g.board.enemy.graveyard.contains(&id(&g, "tl_reckoning")));
}

fn only_scorch() -> content::Pool {
    content::Pool {
        spells: vec!["tl_scorch".to_string()],
        ..Default::default()
    }
}

/// The enemy plays Scorch with Bramblewall in its graveyard: you are asked.
fn scorch_asks(seed: u64) -> (Game, CardId) {
    let mut g = quiet(seed, true);
    g.enemy_ai.def_mut().pools = [only_scorch(), only_scorch(), only_scorch()];
    let wall = id(&g, "tl_bramblewall");
    g.board.enemy.graveyard.push(wall);
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    (g, wall)
}

#[test]
fn scorch_asks_and_names_the_wall_that_comes_back() {
    let (g, wall) = scorch_asks(3);
    let Some(Prompt::Choice { options, .. }) = &g.queue.prompt else {
        panic!("no choice: {:?}", g.log());
    };
    assert!(matches!(options[0], (Action::Burn(800), None)));
    assert_eq!(options[1].1, Some(wall));
    assert_eq!(
        g.legal_actions(),
        [
            PlayerAction::Choose { option: 0 },
            PlayerAction::Choose { option: 1 }
        ]
    );
    let c = crate::Content::load_default().unwrap();
    let labels = g.choice_labels(&c, crate::Lang::En);
    let name = c.card_name(crate::Lang::En, wall);
    assert_eq!(
        labels,
        ["Take 800 damage".to_owned(), format!("{name} comes back")]
    );
    assert!(
        g.prompt_text(&c, crate::Lang::En)
            .unwrap()
            .contains("choose what it does")
    );
}

#[test]
fn scorch_brings_the_wall_back_if_you_choose_it() {
    let (mut g, wall) = scorch_asks(3);
    g.apply(PlayerAction::Choose { option: 1 }).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.enemy.on_field(wall), "{:?}", g.log());
    assert!(!g.board.enemy.graveyard.contains(&wall));
    assert_eq!(g.board.player.life_points, 8000);
    assert!(
        g.queue.prompt.is_none() && !g.enemy_turn(),
        "the enemy turn went on"
    );
}

#[test]
fn scorch_burns_if_you_choose_the_damage() {
    let (mut g, wall) = scorch_asks(3);
    g.apply(PlayerAction::Choose { option: 0 }).unwrap();
    run_out_windows(&mut g);
    assert_eq!(g.board.player.life_points, 8000 - 800, "{:?}", g.log());
    assert!(g.board.enemy.graveyard.contains(&wall));
    assert!(g.log().iter().any(|l| l == "You choose: take 800 damage."));
}

#[test]
fn a_piloted_side_takes_the_burn_while_it_has_life_to_spare() {
    let (mut g, wall) = scorch_asks(3);
    let revive = Action::SpecialSummonFromGraveyard(Default::default());
    let options = [(Action::Burn(800), None), (revive, Some(wall))];
    assert_eq!(g.piloted_choice(Who::Player, &options), 0);
    g.board.player.life_points = 1600;
    assert_eq!(g.piloted_choice(Who::Player, &options), 1);
}

#[test]
fn scorch_is_not_played_with_no_wall_to_bring_back() {
    let mut g = quiet(3, true);
    g.enemy_ai.def_mut().pools = [only_scorch(), only_scorch(), only_scorch()];
    let scorch = id(&g, "tl_scorch");
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(!g.board.enemy.graveyard.contains(&scorch), "{:?}", g.log());
    assert!(
        !g.log().iter().any(|l| l.contains("Scorch")),
        "{:?}",
        g.log()
    );
}
