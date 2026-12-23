//! Dirgewrought Unfinished Spire, the Unique key card: its graveyard search, Reprise bringing it back,
//! its reach to the Reliquary monsters, Lullaby Engine finding it, and the enemy removal aimed at it
//! (Bramblestorm, Houndmaster).

use super::*;

#[test]
fn spire_banished_from_the_graveyard_searches_a_dirgewrought_monster() {
    let mut g = quiet(31, true);
    let (spire, sexton) = (id(&g, "unfinished_spire"), id(&g, "sexton"));
    g.board.player.graveyard = vec![spire];
    g.board.player.deck.push(sexton);
    let a = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::GraveyardEffect { .. }))
        .expect("Unfinished Spire's graveyard effect");
    g.apply(a).unwrap();
    answer_prompts(&mut g, Some(sexton));
    assert!(g.board.player.banished.contains(&spire));
    assert!(g.board.player.hand.contains(&sexton), "{:?}", g.log());
}

/// The starter's second bridge to the Reliquary beaters (Lullaby Engine is the first).
#[test]
fn spire_banished_from_the_graveyard_can_search_a_reliquary_monster() {
    let mut g = quiet(31, true);
    let (spire, plate) = (id(&g, "unfinished_spire"), id(&g, "hollow_plate"));
    g.board.player.graveyard = vec![spire];
    g.board.player.deck = vec![plate, id(&g, "reprise")];
    let a = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::GraveyardEffect { .. }))
        .expect("Unfinished Spire's graveyard effect");
    g.apply(a).unwrap();
    answer_prompts(&mut g, Some(plate));
    assert!(g.board.player.hand.contains(&plate), "{:?}", g.log());
    assert!(
        !g.board.player.hand.contains(&id(&g, "reprise")),
        "a spell isn't a monster"
    );
}

#[test]
fn reprise_shuffles_a_banished_spire_back() {
    let mut g = quiet(32, true);
    let (spire, ret) = (id(&g, "unfinished_spire"), id(&g, "reprise"));
    g.board.player.deck.retain(|&c| c != spire);
    g.board.player.banished = vec![spire];
    g.board.player.hand = vec![ret];
    g.apply(PlayerAction::ActivateSpell {
        hand: 0,
        target: None,
    })
    .unwrap();
    answer_prompts(&mut g, None);
    assert!(g.board.player.banished.is_empty(), "{:?}", g.log());
    assert!(g.board.player.deck.contains(&spire));
}

#[test]
fn reprise_never_recycles_itself() {
    let mut g = quiet(32, true);
    let (spire, ret) = (id(&g, "unfinished_spire"), id(&g, "reprise"));
    g.board.player.deck.retain(|&c| c != spire && c != ret);
    g.board.player.banished = vec![spire, ret];
    g.board.player.hand = vec![ret];
    g.apply(PlayerAction::ActivateSpell {
        hand: 0,
        target: None,
    })
    .unwrap();
    answer_prompts(&mut g, None);
    assert_eq!(g.board.player.banished, vec![ret], "{:?}", g.log());
    assert!(g.board.player.deck.contains(&spire) && !g.board.player.deck.contains(&ret));
}

#[test]
fn bramblestorm_destroys_a_face_up_spire() {
    let mut g = quiet(33, true);
    let spire = id(&g, "unfinished_spire");
    g.board.player.field_spell = set_card(spire, false, 0);
    for p in &mut g.enemy_ai.def_mut().pools {
        p.spells = vec!["tl_bramblestorm".to_string()];
    }
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.player.field_spell.is_none(), "{:?}", g.log());
    assert!(g.board.player.graveyard.contains(&spire));
}

#[test]
fn houndmaster_destroys_spire_when_it_tags_in() {
    let mut g = quiet(34, true);
    let (spire, trap) = (id(&g, "unfinished_spire"), id(&g, "downbeat"));
    g.board.player.field_spell = set_card(spire, false, 0);
    g.board.player.spell_traps[0] = set_card(trap, true, 0);
    for p in &mut g.enemy_ai.def_mut().pools {
        p.monsters = vec!["rb_houndmaster".to_string()];
    }
    // Attackers tag out for Houndmaster; with no free zone it can't be summoned before.
    g.board.enemy.monsters = vec![monster(id(&g, "rb_toothbearer")); g.rules.zones];
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.player.field_spell.is_none(), "{:?}", g.log());
    assert!(g.board.player.graveyard.contains(&spire));
}

#[test]
fn lullaby_engine_finds_spire_in_the_deck() {
    let mut g = quiet(35, true);
    let (spire, sexton) = (id(&g, "unfinished_spire"), id(&g, "sexton"));
    let lullaby = id(&g, "lullaby_engine");
    g.board.player.monsters[0] = monster(sexton);
    g.board.player.hand = vec![sexton];
    g.board.player.deck = vec![sexton, spire, id(&g, "reprise")];
    let extra = g.board.player.vestiges.iter().position(|&c| c == lullaby);
    g.apply(PlayerAction::CortegeSummon {
        extra: extra.expect("Lullaby Engine"),
        materials: vec![0],
    })
    .unwrap();
    answer_prompts(&mut g, Some(spire));
    assert!(g.board.player.hand.contains(&spire), "{:?}", g.log());
}
