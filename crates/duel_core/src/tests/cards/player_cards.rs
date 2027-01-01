//! Dirgewrought and Reliquary player cards.

use super::*;

#[test]
fn lyre_wraith_summons_from_deck() {
    let mut g = starter(4, true);
    let lyre_wraith = g.reg.id("lyre_wraith");
    let brass_lament = g.reg.id("brass_lament");
    g.board.player.graveyard.push(lyre_wraith);
    g.board.player.deck.retain(|&c| c != lyre_wraith);
    g.board.player.deck.push(brass_lament);
    let a = PlayerAction::GraveyardEffect {
        graveyard: 0,
        choice: None,
    };
    assert!(g.legal_actions().contains(&a));
    g.apply(a).unwrap();
    answer_prompts(&mut g, Some(brass_lament));
    assert!(g.board.player.banished.contains(&lyre_wraith));
    assert!(
        g.board
            .player
            .monsters
            .iter()
            .flatten()
            .any(|m| m.card == brass_lament)
    );
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, PlayerAction::GraveyardEffect { .. }))
    );
}

#[test]
fn lullaby_engine_cortege_summon_searches_a_spell() {
    let mut g = starter(5, true);
    let lyre_wraith = g.reg.id("lyre_wraith");
    g.board.player.monsters[0] = monster(lyre_wraith);
    let hand_before = g.board.player.hand.len();
    let a = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::CortegeSummon { .. }))
        .expect("Lullaby Engine should be summonable");
    g.apply(a).unwrap();
    assert!(matches!(g.queue.prompt, Some(Prompt::Trigger { .. })));
    answer_prompts(&mut g, None);
    // Discard 1 as the cost, add 1: the hand size stays the same.
    assert_eq!(g.board.player.graveyard.first(), Some(&lyre_wraith));
    assert_eq!(g.board.player.graveyard.len(), 2);
    assert_eq!(g.board.player.hand.len(), hand_before);
    let added = g.reg.get(*g.board.player.hand.last().unwrap());
    assert!(added.kind.is_spell() || added.archetypes.iter().any(|a| a == "reliquary"));
}

#[test]
fn evening_verse_effigy_summon_and_detach_instead_of_destruction() {
    let mut g = quiet(10, true);
    let (sexton, ding) = (id(&g, "sexton"), id(&g, "evening_verse"));
    g.board.player.vestiges = vec![ding];
    g.board.player.monsters[0] = monster(sexton);
    g.board.player.monsters[1] = monster(sexton);
    g.board.enemy.spell_traps[0] = set_card(id(&g, "rb_yield"), true, 0);
    let effigy = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::EffigySummon { .. }))
        .expect("Evening Verse from 2 level-4 Machines");
    g.apply(effigy).unwrap();
    let banish = PlayerAction::ActivateTrigger {
        index: 0,
        target: Some(Target::EnemySpellTrap(0)),
    };
    assert!(g.legal_actions().contains(&banish), "banish the set card");
    g.apply(banish).unwrap();
    assert!(g.board.enemy.spell_traps[0].is_none());
    let z = (0..g.rules.zones)
        .find(|&z| {
            g.board.player.monsters[z]
                .as_ref()
                .is_some_and(|m| m.card == ding)
        })
        .unwrap();
    assert_eq!(
        g.board.player.monsters[z].as_ref().unwrap().materials.len(),
        1
    );
    assert_eq!(
        g.board.player.graveyard,
        vec![sexton],
        "the paid material is detached"
    );

    // A 3000 ATK attacker: Evening Verse detaches instead of being destroyed.
    g.board.enemy.monsters[0] = monster(id(&g, "rb_sovereign_of_the_ring"));
    g.apply(PlayerAction::EndTurn).unwrap();
    run_out_windows(&mut g);
    let m = g.board.player.monsters[z]
        .as_ref()
        .expect("Evening Verse survives");
    assert_eq!(m.materials.len(), 0);
    assert_eq!(g.board.player.graveyard, vec![sexton, sexton]);
}

#[test]
fn cortege_material_counts_as_its_rating() {
    let mut g = quiet(11, true);
    let (sexton, knight, maestro_of_dust) = (
        id(&g, "sexton"),
        id(&g, "drowned_cantor"),
        id(&g, "maestro_of_dust"),
    );
    g.board.player.vestiges = vec![maestro_of_dust];
    g.board.player.monsters[0] = monster(knight);
    g.board.player.monsters[1] = monster(sexton);
    assert!(
        g.legal_actions().iter().any(
            |a| matches!(a, PlayerAction::CortegeSummon { materials, .. } if materials.len() == 2)
        ),
        "Drowned Cantor (Cortege-2) + Sexton = Cortege-3"
    );
    // Without a Cortege among the materials: no Maestro of Dust.
    g.board.player.monsters[0] = monster(sexton);
    g.board.player.monsters[2] = monster(sexton);
    assert!(
        !g.legal_actions()
            .iter()
            .any(|a| matches!(a, PlayerAction::CortegeSummon { .. }))
    );
}

#[test]
fn wound_lullaby_sets_a_trap_after_recycling() {
    let mut g = quiet(13, true);
    let (wound_lullaby, sexton, downbeat) = (
        id(&g, "wound_lullaby"),
        id(&g, "sexton"),
        id(&g, "downbeat"),
    );
    g.board.player.monsters[0] = monster(wound_lullaby);
    let eff = |g: &Game| {
        g.legal_actions()
            .into_iter()
            .find(|a| matches!(a, PlayerAction::MonsterEffect { .. }))
    };
    g.board.player.deck.push(downbeat);
    assert!(eff(&g).is_none(), "no banished Machine to shuffle");
    g.board.player.banished.push(sexton);
    assert!(eff(&g).is_none(), "one banished Machine is not enough");
    g.board.player.banished.push(sexton);
    g.apply(eff(&g).expect("effect usable")).unwrap();
    assert!(g.board.player.banished.is_empty());
    assert!(
        g.board
            .player
            .spell_traps
            .iter()
            .flatten()
            .any(|st| st.card == downbeat && st.face_down)
    );
    assert!(eff(&g).is_none(), "once per turn");
}

#[test]
fn reprise_draws_only_when_it_shuffles_two_or_more() {
    for (banished, drawn) in [(1, 0), (2, 1)] {
        let mut g = quiet(21, false);
        let sexton = id(&g, "sexton");
        g.board.player.hand = vec![id(&g, "reprise")];
        g.board.player.banished = vec![sexton; banished];
        let deck = g.board.player.deck.len();
        let spell = PlayerAction::ActivateSpell {
            hand: 0,
            target: None,
        };
        g.apply(spell).unwrap();
        answer_prompts(&mut g, None);
        assert!(g.board.player.banished.is_empty(), "{banished} shuffled");
        assert_eq!(g.board.player.hand.len(), drawn, "{banished} shuffled");
        assert_eq!(g.board.player.deck.len(), deck + banished - drawn);
    }
}

#[test]
fn knell_golem_destroys_a_set_trap_and_reprise_brings_it_back() {
    use crate::game::Target;
    let mut g = quiet(21, true);
    let (golem, trap) = (id(&g, "knell_golem"), id(&g, "gl_murder_of_crows"));
    g.board.enemy.spell_traps[1] = set_card(trap, true, 0);
    g.board.player.graveyard = vec![golem];
    g.board.player.hand = vec![id(&g, "reprise")];
    let pop = PlayerAction::GraveyardEffect {
        graveyard: 0,
        choice: Some(Target::EnemySpellTrap(1)),
    };
    assert!(g.legal_actions().contains(&pop), "a set trap is a target");
    g.apply(pop).unwrap();
    run_out_windows(&mut g);
    assert!(g.board.enemy.spell_traps[1].is_none(), "{:?}", g.log());
    assert!(g.board.enemy.graveyard.contains(&trap));
    assert_eq!(g.board.player.banished, [golem]);
    let reprise = PlayerAction::ActivateSpell {
        hand: 0,
        target: None,
    };
    g.apply(reprise).unwrap();
    answer_prompts(&mut g, None);
    run_out_windows(&mut g);
    assert!(g.board.player.banished.is_empty());
    assert!(
        g.board.player.deck.contains(&golem),
        "back in the deck, to mill again"
    );
}

/// Clangbone's special summon from the graveyard asks the player for the battle position.
fn clangbone_summons(g: &mut Game, sexton: CardId) {
    let clangbone = id(g, "clangbone");
    g.board.player.graveyard = vec![clangbone, sexton];
    let a = g
        .legal_actions()
        .into_iter()
        .find(|a| {
            matches!(a, PlayerAction::GraveyardEffect { choice: Some(Target::Card(c)), .. } if *c == sexton)
        })
        .expect("Clangbone's graveyard effect aimed at the other card");
    g.apply(a).unwrap();
    assert!(
        matches!(g.queue.prompt, Some(Prompt::SummonPosition { .. })),
        "{:?}",
        g.queue.prompt
    );
    assert!(g.board.player.banished.contains(&clangbone));
}

#[test]
fn a_special_summon_from_the_graveyard_can_be_in_defense() {
    let mut g = quiet(31, true);
    let sexton = id(&g, "sexton");
    clangbone_summons(&mut g, sexton);
    g.apply(PlayerAction::SummonPosition { defense: true })
        .unwrap();
    let m = g
        .board
        .player
        .monsters
        .iter()
        .flatten()
        .find(|m| m.card == sexton)
        .expect("Sexton is summoned");
    assert!(!m.attack_position, "{:?}", g.log());
}

#[test]
fn a_special_summon_from_the_graveyard_can_stay_in_attack() {
    let mut g = quiet(31, true);
    let sexton = id(&g, "sexton");
    clangbone_summons(&mut g, sexton);
    g.apply(PlayerAction::SummonPosition { defense: false })
        .unwrap();
    let m = g
        .board
        .player
        .monsters
        .iter()
        .flatten()
        .find(|m| m.card == sexton)
        .expect("Sexton is summoned");
    assert!(m.attack_position, "{:?}", g.log());
}

/// A card that can only defend (Aegis of Hush) is special summoned in defense without being asked.
#[test]
fn a_defense_only_monster_special_summoned_stays_in_defense() {
    let mut g = quiet(31, true);
    let (heirs, wall) = (id(&g, "heirs_of_ash"), id(&g, "aegis_of_hush"));
    g.board.player.hand = vec![heirs];
    g.board.player.graveyard = vec![wall];
    g.apply(PlayerAction::ActivateSpell {
        hand: 0,
        target: Some(Target::Card(wall)),
    })
    .unwrap();
    assert!(
        !matches!(g.queue.prompt, Some(Prompt::SummonPosition { .. })),
        "{:?}",
        g.queue.prompt
    );
    let m = g
        .board
        .player
        .monsters
        .iter()
        .flatten()
        .find(|m| m.card == wall)
        .expect("the wall is summoned");
    assert!(!m.attack_position, "{:?}", g.log());
}
