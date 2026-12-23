//! The upgrades of the Unique cards (the boss reward).

use super::*;

/// Your turn, `card` in your graveyard and a monster of the enemy's: the graveyard effects you can use.
fn in_graveyard(card: &str) -> (Game, Vec<PlayerAction>) {
    let mut g = quiet(21, false);
    g.board.player.hand.clear();
    g.board.player.graveyard = vec![id(&g, card)];
    g.board.enemy.monsters[1] = monster(id(&g, "rb_toothbearer"));
    let mut acts = g.legal_actions();
    acts.retain(|a| matches!(a, PlayerAction::GraveyardEffect { .. }));
    (g, acts)
}

/// Sexton's ATK with this field spell.
fn sexton_atk(field: &str) -> i32 {
    let mut g = quiet(22, true);
    g.board.player.monsters[0] = monster(id(&g, "sexton"));
    g.board.player.field_spell = set_card(id(&g, field), false, 0);
    g.atk(Who::Player, 0)
}

/// The enemy's Toothbearer attacks you with this trap set: your and its life points lost.
fn attacked_with(trap: &str) -> (Game, i32, i32) {
    let mut g = quiet(6, true);
    g.board.player.spell_traps[0] = set_card(id(&g, trap), true, 0);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_toothbearer"));
    g.apply(PlayerAction::EndTurn).unwrap();
    let (you, it) = (g.board.player.life_points, g.board.enemy.life_points);
    g.apply(PlayerAction::ActivateTrap {
        zone: 0,
        choice: None,
    })
    .unwrap();
    let lost = (
        you - g.board.player.life_points,
        it - g.board.enemy.life_points,
    );
    (g, lost.0, lost.1)
}

#[test]
fn soaring_spire_boosts_more_and_still_searches_monsters_only() {
    assert_eq!(
        sexton_atk("soaring_spire"),
        sexton_atk("unfinished_spire") + 400
    );
    // Buried Spire keeps its +500 (the nerf touched the starter field spell only).
    assert_eq!(
        sexton_atk("buried_spire"),
        sexton_atk("unfinished_spire") + 200
    );
}

#[test]
fn buried_spire_revives_a_dirgewrought_monster() {
    let mut g = quiet(31, true);
    let (spire, sexton) = (id(&g, "buried_spire"), id(&g, "sexton"));
    g.board.player.graveyard = vec![spire];
    g.board.player.monsters.iter_mut().for_each(|m| *m = None);
    let effect = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .find(|a| matches!(a, PlayerAction::GraveyardEffect { .. }))
    };
    assert!(effect(&g).is_none(), "no monster to revive");
    g.board.player.graveyard.push(sexton);
    g.apply(effect(&g).expect("Buried Spire's graveyard effect"))
        .unwrap();
    answer_prompts(&mut g, Some(sexton));
    assert!(
        g.board
            .player
            .monsters
            .iter()
            .flatten()
            .any(|m| m.card == sexton),
        "{:?}",
        g.log()
    );
    assert_eq!(g.board.player.banished, [spire]);
}

#[test]
fn keen_blade_gives_1300_atk_and_pierces() {
    let mut g = quiet(21, false);
    g.board.player.hand = vec![id(&g, "keen_blade")];
    g.board.player.monsters[0] = monster(id(&g, "clangbone"));
    g.board.enemy.monsters[0] = Some(FieldMonster::new(id(&g, "rb_toothbearer"), false));
    let before = g.atk(Who::Player, 0);
    let act = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::ActivateSpell { .. }));
    g.apply(act.unwrap()).unwrap();
    assert_eq!(g.atk(Who::Player, 0), before + 1300);
    let (lp, def) = (g.board.enemy.life_points, g.def(Who::Enemy, 0));
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert_eq!(g.board.enemy.life_points, lp - (before + 1300 - def));
}

#[test]
fn living_blade_destroys_a_monster_from_the_graveyard() {
    let (mut g, acts) = in_graveyard("living_blade");
    assert_eq!(acts.len(), 1, "one target");
    g.apply(acts[0].clone()).unwrap();
    assert!(g.board.enemy.monsters[1].is_none(), "{:?}", g.log());
    assert_eq!(g.board.player.banished, [id(&g, "living_blade")]);
    assert!(g.board.player.graveyard.is_empty());
}

#[test]
fn deep_water_negates_then_draws_one_from_the_graveyard() {
    let (g, you, it) = attacked_with("deep_water");
    assert_eq!((you, it), (0, 0));
    assert_eq!(g.board.player.graveyard, [id(&g, "deep_water")]);

    let (mut g, acts) = in_graveyard("deep_water");
    let deck = g.board.player.deck.len();
    g.apply(acts[0].clone()).unwrap();
    assert_eq!(g.board.player.hand.len(), 1);
    assert_eq!(g.board.player.deck.len(), deck - 1);
    assert_eq!(g.board.player.banished, [id(&g, "deep_water")]);
}

#[test]
fn mirror_water_deals_the_attackers_atk() {
    let (g, you, it) = attacked_with("mirror_water");
    assert_eq!(you, 0);
    assert_eq!(it, g.card(id(&g, "rb_toothbearer")).atk);
}
