//! `AttackToll` and the bot: it never attacks into a lethal toll. The rule itself: scenarios `enemies/attack_toll*`.

use super::*;

/// The enemy has Scorched Ledger in play, changed into a toll of 300.
fn tolled(seed: u64, player_first: bool) -> Game {
    let mut g = quiet(seed, player_first);
    toll(&mut g, Who::Enemy);
    // Past the first turn, which has no battle phase.
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    g
}

fn toll(g: &mut Game, w: Who) {
    let c = id(g, "tl_scorched_ledger");
    g.reg.edit(c).effects[0].action = Action::AttackToll(300);
    let s = match w {
        Who::Player => &mut g.board.player,
        Who::Enemy => &mut g.board.enemy,
    };
    s.field_spell = set_card(c, false, 0);
}

#[test]
fn the_bot_never_attacks_into_a_lethal_toll() {
    let mut g = tolled(6, true);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    let attacks = |g: &Game| {
        let acts: Vec<PlayerAction> = g
            .legal_actions()
            .into_iter()
            .filter(|a| matches!(a, PlayerAction::Attack { .. } | PlayerAction::EndTurn))
            .collect();
        matches!(crate::bot::choose(g, &acts), PlayerAction::Attack { .. })
    };
    assert!(attacks(&g));
    g.board.player.life_points = 300;
    assert!(!attacks(&g));
}
