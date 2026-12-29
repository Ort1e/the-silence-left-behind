//! Relics: the fight hooks (`game/effects/relics/`) and the fight setup.

use super::*;
use crate::card::Filter;
use crate::content::{RelicDef, RelicEffect};

fn relic(c: &Content, id: &str) -> RelicDef {
    let a = c.archetype("dirgewrought").unwrap();
    a.relics.iter().find(|r| r.id == id).unwrap().clone()
}

fn with_relics(seed: u64, relics: &[&str]) -> Game {
    let setup = Setup {
        relics: relics.iter().map(|s| (*s).to_owned()).collect(),
        player_first: Some(true),
        ..Setup::default()
    };
    fight_with(test_content(), "dirgewrought", "ringborn", seed, &setup).unwrap()
}

/// Cortege summons Lullaby Engine from Lyre Wraith, then declines its trigger.
fn cortege_wound_lullaby(g: &mut Game, zone: usize) {
    g.board.player.monsters[zone] = monster(id(g, "lyre_wraith"));
    g.board.player.vestiges.push(id(g, "lullaby_engine"));
    let cortege = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::CortegeSummon { .. }))
        .expect("Lullaby Engine from Lyre Wraith");
    g.apply(cortege).unwrap();
    if g.queue.prompt.is_some() {
        g.apply(PlayerAction::DeclineTrigger).unwrap();
    }
}

#[test]
fn setup_rejects_unknown_and_twice_picked_relics() {
    let c = test_content();
    for bad in [&["nope"][..], &["tuning_fork", "tuning_fork"]] {
        let setup = Setup {
            relics: bad.iter().map(|s| (*s).to_owned()).collect(),
            ..Setup::default()
        };
        assert!(
            fight_with(c, "dirgewrought", "ringborn", 1, &setup).is_err(),
            "{bad:?}"
        );
    }
}

#[test]
fn music_box_fills_the_graveyard_before_the_opening_hand() {
    let dirgewrought = Filter {
        archetype: Some("dirgewrought".into()),
        monster: true,
        ..Filter::default()
    };
    let Some(RelicEffect::StartInGraveyard { count, .. }) =
        relic(test_content(), "rusted_music_box").effect
    else {
        panic!("Rusted Music Box is StartInGraveyard");
    };
    let count = usize::from(count);
    for seed in 0..20 {
        let base = with_relics(seed, &[]);
        let g = with_relics(seed, &["rusted_music_box"]);
        assert!(base.board.player.graveyard.is_empty());
        assert_eq!(g.board.player.graveyard.len(), count, "seed {seed}");
        assert!(
            g.board
                .player
                .graveyard
                .iter()
                .all(|&x| dirgewrought.matches(g.card(x)))
        );
        assert_eq!(g.board.player.hand.len(), base.board.player.hand.len());
        assert_eq!(
            g.board.player.deck.len() + count,
            base.board.player.deck.len()
        );
        assert!(g.log().iter().any(|l| l.starts_with("Rusted Music Box:")));
    }
}

#[test]
fn metronome_gives_energy_on_the_first_cortege_of_the_turn_only() {
    let mut g = quiet(21, true);
    g.board.player.perks.owned = vec![relic(test_content(), "broken_metronome")];
    assert_eq!(g.board.player.energy, 1);
    cortege_wound_lullaby(&mut g, 0);
    assert_eq!(g.board.player.energy, 2, "first Cortege: +1");
    cortege_wound_lullaby(&mut g, 2);
    assert_eq!(g.board.player.energy, 2, "second Cortege: nothing");
    // Capped at the max.
    let mut g = quiet(21, true);
    g.board.player.perks.owned = vec![relic(test_content(), "broken_metronome")];
    g.board.player.energy = g.rules.energy.max;
    cortege_wound_lullaby(&mut g, 0);
    assert_eq!(g.board.player.energy, g.rules.energy.max);
}

#[test]
fn tuning_fork_raises_mill_costs() {
    let mut g = quiet(5, true);
    let brass_lament = id(&g, "brass_lament");
    assert_eq!(g.mill_amount(Who::Player, 2), 2);
    g.board.player.perks.owned = vec![relic(test_content(), "tuning_fork")];
    assert_eq!(g.mill_amount(Who::Player, 2), 3);
    assert_eq!(g.mill_amount(Who::Enemy, 2), 2);
    g.board.player.hand = vec![brass_lament];
    g.board.player.deck.push(id(&g, "reprise"));
    g.board.player.deck.push(id(&g, "sexton"));
    g.board.player.deck.push(id(&g, "sexton"));
    g.board.player.deck.push(id(&g, "sexton"));
    let summon = g
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, PlayerAction::NormalSummon { .. }))
        .expect("Brass Lament can be summoned");
    g.apply(summon).unwrap();
    let search = PlayerAction::ActivateTrigger {
        index: 0,
        target: None,
    };
    assert!(g.describe(&search).contains("(erode 3)"));
    g.apply(search).unwrap();
    assert_eq!(
        g.board.player.graveyard,
        vec![id(&g, "sexton"), id(&g, "sexton"), id(&g, "sexton")],
        "eroded 3, not 2"
    );
}
