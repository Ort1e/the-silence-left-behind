//! Effect costs (discard, erosion, banish) and the Reliquary field effects.

use super::*;

/// Lyre Wraith on the field, Lullaby Engine in the Vestiges, `hand` in the hand and a
/// Reliquary monster in the deck (the deck already has Dirgewrought Unfinished Spire).
fn lullaby_engine_setup(hand: &[&str]) -> Game {
    let mut g = quiet(21, true);
    g.board.player.monsters[0] = monster(id(&g, "lyre_wraith"));
    g.board.player.vestiges = vec![id(&g, "lullaby_engine")];
    g.board.player.hand = hand.iter().map(|s| id(&g, s)).collect();
    g.board.player.deck.push(id(&g, "chalice_of_hush"));
    g.board.player.deck.push(id(&g, "unfinished_spire"));
    g.board.player.deck.push(id(&g, "reprise"));
    let cortege = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::CortegeSummon { .. }))
        .expect("Lullaby Engine from Lyre Wraith");
    g.apply(cortege).unwrap();
    g
}

#[test]
fn lullaby_engine_discards_then_searches_spire_or_a_reliquary() {
    let mut g = lullaby_engine_setup(&["sexton", "viol_shade"]);
    g.apply(PlayerAction::ActivateTrigger {
        index: 0,
        target: None,
    })
    .unwrap();
    assert!(matches!(g.queue.prompt, Some(Prompt::DiscardCost { .. })));
    assert_eq!(g.legal_actions().len(), 2, "one answer per hand card");
    let viol_shade = id(&g, "viol_shade");
    g.apply(PlayerAction::DiscardCost { hand: 1 }).unwrap();
    assert!(g.board.player.graveyard.contains(&viol_shade));
    let Some(Prompt::Pick { options, .. }) = &g.queue.prompt else {
        panic!("a deck pick after the cost");
    };
    let (spire, chalice) = (id(&g, "unfinished_spire"), id(&g, "chalice_of_hush"));
    assert!(options.contains(&spire) && options.contains(&chalice));
    assert!(!options.contains(&id(&g, "reprise")));
    g.apply(PlayerAction::Pick { card: chalice }).unwrap();
    assert_eq!(g.board.player.hand, vec![id(&g, "sexton"), chalice]);
}

#[test]
fn lullaby_engine_needs_a_card_to_discard() {
    let g = lullaby_engine_setup(&[]);
    assert!(
        g.queue.prompt.is_none(),
        "no hand card: the trigger isn't offered"
    );
}

#[test]
fn bot_discards_its_weakest_card() {
    let mut g = lullaby_engine_setup(&["knell_golem", "viol_shade"]);
    while g.queue.prompt.is_some() {
        let acts = g.legal_actions();
        g.apply(bot::choose(&g, &acts)).unwrap();
    }
    assert!(g.board.player.graveyard.contains(&id(&g, "viol_shade")));
    assert!(g.board.player.hand.contains(&id(&g, "knell_golem")));
    assert_eq!(g.board.player.hand.len(), 2);
}

#[test]
fn hollow_plate_pierces_defense() {
    let mut g = quiet(22, false);
    let plate = id(&g, "hollow_plate");
    g.board.player.monsters[0] = monster(plate);
    let gb = id(&g, "rb_toothbearer");
    g.board.enemy.monsters[0] = Some(FieldMonster::new(gb, false));
    let lp = g.board.enemy.life_points;
    let pierced = g.reg.get(plate).atk - g.reg.get(gb).def;
    g.apply(PlayerAction::Attack {
        attacker: 0,
        target: Some(0),
    })
    .unwrap();
    assert!(g.board.enemy.monsters[0].is_none());
    assert_eq!(g.board.enemy.life_points, lp - pierced);
}

#[test]
fn aegis_of_hush_negates_the_first_attack_each_turn() {
    let mut g = quiet(23, true);
    let shield = id(&g, "aegis_of_hush");
    // In attack position (800 ATK) so the enemy's 1600 ATK Twinblades attack it:
    // the first attacker is destroyed by WhenAttacked, the second's first swing is blocked by
    // BlockAttack, and its second swing goes through.
    g.board.player.monsters[0] = monster(shield);
    g.board.enemy.monsters[0] = monster(id(&g, "rb_twinblade"));
    g.board.enemy.monsters[1] = monster(id(&g, "rb_twinblade"));
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    assert!(
        g.board.enemy.monsters[0].is_none(),
        "first attacker is destroyed"
    );
    assert!(
        g.board.player.monsters[0].is_none(),
        "the second attack after BlockAttack goes through"
    );
    assert_eq!(g.board.player.life_points, 8000 - (1600 - 800));
}

#[test]
fn scepter_of_silence_graveyard_effect_sends_knight() {
    let mut g = quiet(24, true);
    let (wand, knight) = (id(&g, "scepter_of_silence"), id(&g, "knight"));
    g.board.player.graveyard = vec![wand];
    g.board.player.deck.push(knight);
    g.apply(PlayerAction::GraveyardEffect {
        graveyard: 0,
        choice: None,
    })
    .unwrap();
    answer_prompts(&mut g, Some(knight));
    assert!(g.board.player.banished.contains(&wand));
    assert_eq!(g.board.player.graveyard, vec![knight]);
}

/// Brass Lament just normal summoned, over this deck (top card last).
fn brass_lament_summoned(deck: &[&str]) -> Game {
    let mut g = quiet(25, true);
    g.board.player.deck = deck.iter().map(|s| id(&g, s)).collect();
    g.board.player.hand = vec![id(&g, "brass_lament")];
    g.apply(PlayerAction::NormalSummon {
        hand: 0,
        tributes: vec![],
        defense: false,
    })
    .unwrap();
    g
}

const USE: PlayerAction = PlayerAction::ActivateTrigger {
    index: 0,
    target: None,
};

#[test]
fn a_mill_is_paid_when_the_effect_is_used_not_by_the_summon() {
    let deck = ["reprise", "swell", "sexton", "clangbone"];
    let mut g = brass_lament_summoned(&deck);
    assert_eq!(g.board.player.deck.len(), 4, "the summon costs nothing");
    let text = g
        .prompt_text(test_content(), crate::Lang::En)
        .expect("the search is asked for");
    assert!(text.contains("(erode 2)"), "{text}");
    let text = g
        .prompt_text(test_content(), crate::Lang::Fr)
        .expect("the same question in French");
    assert!(text.contains("(éroder 2)"), "{text}");
    g.apply(USE).unwrap();
    assert_eq!(
        g.board.player.graveyard,
        vec![id(&g, "clangbone"), id(&g, "sexton")]
    );
    assert!(matches!(g.queue.prompt, Some(Prompt::Pick { .. })));
    let swell = id(&g, "swell");
    g.apply(PlayerAction::Pick { card: swell }).unwrap();
    assert_eq!(g.board.player.hand, vec![swell]);
}

#[test]
fn a_declined_effect_costs_nothing() {
    let mut g = brass_lament_summoned(&["reprise", "sexton", "clangbone"]);
    g.apply(PlayerAction::DeclineTrigger).unwrap();
    assert_eq!(g.board.player.deck.len(), 3);
    assert!(g.board.player.graveyard.is_empty());
}

#[test]
fn a_special_summon_pays_the_same_cost() {
    let mut g = quiet(26, true);
    let (wraith, brass) = (id(&g, "lyre_wraith"), id(&g, "brass_lament"));
    g.board.player.graveyard = vec![wraith];
    // The shuffle after the summon doesn't matter: every other card is the same.
    g.board.player.deck = vec![id(&g, "reprise"); 5];
    g.board.player.deck.push(brass);
    g.apply(PlayerAction::GraveyardEffect {
        graveyard: 0,
        choice: None,
    })
    .unwrap();
    // The special summon asks its battle position first: the card is still in the deck.
    assert_eq!(g.board.player.deck.len(), 6, "{:?}", g.log());
    g.apply(PlayerAction::SummonPosition { defense: false })
        .unwrap();
    assert_eq!(g.board.player.deck.len(), 5, "{:?}", g.log());
    g.apply(USE).unwrap();
    answer_prompts(&mut g, None);
    assert_eq!(g.board.player.deck.len(), 5 - 2 - 1);
}

#[test]
fn a_negated_effect_keeps_its_cost_paid() {
    let mut g = quiet(27, false);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "rb_ironwheel"), true, 0);
    g.board.player.deck = vec![id(&g, "reprise"); 4];
    g.board.player.hand = vec![id(&g, "brass_lament")];
    g.apply(PlayerAction::NormalSummon {
        hand: 0,
        tributes: vec![],
        defense: false,
    })
    .unwrap();
    g.apply(USE).unwrap();
    assert!(
        g.log().iter().any(|l| l.contains("is negated")),
        "{:?}",
        g.log()
    );
    assert_eq!(g.board.player.deck.len(), 2);
    assert!(g.board.player.hand.is_empty());
}

#[test]
fn a_mill_that_cannot_be_paid_hides_the_effect_not_the_summon() {
    let g = brass_lament_summoned(&["reprise"]);
    assert!(g.board.player.monsters.iter().any(Option::is_some));
    assert!(g.queue.prompt.is_none());
}

#[test]
fn a_mill_can_take_the_only_card_to_find() {
    let mut g = brass_lament_summoned(&["cold_embers", "reprise", "clangbone"]);
    g.apply(USE).unwrap();
    assert!(g.queue.prompt.is_none());
    assert!(g.board.player.hand.is_empty());
    assert_eq!(g.board.player.deck, vec![id(&g, "cold_embers")]);
}

#[test]
fn regalia_clash_mills_on_activation() {
    let mut g = quiet(28, true);
    let clash = id(&g, "regalia_clash");
    g.board.enemy.monsters[0] = monster(id(&g, "rb_twinblade"));
    g.board.player.hand = vec![clash];
    g.board.player.deck = vec![];
    let spell = |g: &Game| {
        let acts = g.legal_actions().into_iter();
        acts.into_iter()
            .find(|a| matches!(a, PlayerAction::ActivateSpell { .. }))
    };
    assert!(spell(&g).is_none(), "nothing to erode");
    g.board.player.deck = vec![id(&g, "sexton")];
    let a = spell(&g).expect("1 card to erode");
    assert!(g.describe(&a).contains("(erode 1)"));
    g.apply(a).unwrap();
    assert!(g.board.enemy.monsters[0].is_none());
    assert_eq!(g.board.player.graveyard, vec![id(&g, "sexton"), clash]);
}

#[test]
fn downbeat_is_offered_only_with_a_monster_to_banish() {
    for (graveyard, offered) in [("sexton", true), ("reprise", false)] {
        let mut g = quiet(29, true);
        let downbeat = costly_downbeat(&mut g);
        g.board.player.spell_traps[0] = set_card(downbeat, true, 0);
        g.board.player.graveyard = vec![id(&g, graveyard)];
        g.board.enemy.monsters[0] = monster(id(&g, "rb_twinblade"));
        g.apply(PlayerAction::EndTurn).unwrap();
        assert_eq!(g.queue.window.is_some(), offered, "{graveyard}");
        if offered {
            let trap = g.legal_actions().remove(0);
            g.apply(trap).unwrap();
            assert_eq!(g.board.player.banished, vec![id(&g, "sexton")]);
        }
    }
}
