//! The boss reward: the upgrades of the Unique cards.

use super::*;
use crate::card::Rarity;

/// A run in its boss fight, with these event cards taken on the way.
fn at_boss(c: &Content, seed: u64, cards: &[&str]) -> Run {
    let mut run = Run::new(c, "dirgewrought", seed).unwrap();
    run.cards = cards.iter().map(|s| (*s).to_owned()).collect();
    run.path.push((run.map.floors.len() - 1, 0));
    run.state = RunState::Fight;
    run
}

/// The ids offered once the boss is beaten, sorted.
fn offer(c: &Content, run: &mut Run) -> Vec<String> {
    run.end_fight(c, Outcome::Won, 5000, None).unwrap();
    let RunState::Upgrade(offer) = &run.state else {
        panic!("no offer: {:?}", run.state);
    };
    let mut ids: Vec<String> = offer.iter().map(|&x| c.cards.get(x).id.clone()).collect();
    ids.sort();
    ids
}

fn has(c: &Content, run: &Run, id: &str) -> bool {
    run.deck(c).contains(&c.cards.id(id))
}

#[test]
fn the_key_card_alone_gets_its_two_upgrades_and_the_taken_one_replaces_it() {
    let c = test_content();
    let mut run = at_boss(c, 5, &[]);
    let size = run.deck(c).len();
    assert_eq!(offer(c, &mut run), ["buried_spire", "soaring_spire"]);
    assert_eq!(run.floors_cleared(), run.map.floors.len());
    assert!(run.upgrade(c, 2).is_err(), "two slots");
    run.upgrade(c, 0).unwrap();
    run.take_gear(c, None).unwrap();
    assert_eq!(
        (&run.state, run.biome),
        (&RunState::Map, 1),
        "on to the next biome"
    );
    assert!(!has(c, &run, "unfinished_spire"));
    assert!(has(c, &run, "soaring_spire") != has(c, &run, "buried_spire"));
    assert_eq!(run.deck(c).len(), size);
    assert!(run.upgrade(c, 0).is_err(), "taken once");
}

#[test]
fn event_cards_join_the_offer() {
    let c = test_content();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..60 {
        let mut run = at_boss(c, seed, &["rust_eaten_blade", "black_water"]);
        let mut again = run.clone();
        let ids = offer(c, &mut run);
        assert_eq!(ids, offer(c, &mut again), "seed {seed}");
        assert_eq!(run.state, again.state, "seed {seed}: same order");
        assert!(ids.len() == 2 && ids[0] != ids[1], "seed {seed}");
        seen.extend(ids);
    }
    assert_eq!(seen.len(), 6, "every upgrade can come: {seen:?}");
}

#[test]
fn an_upgraded_card_gets_no_second_upgrade() {
    let c = test_content();
    let mut run = at_boss(c, 8, &["keen_blade", "black_water"]);
    run.removed.push("unfinished_spire".into());
    assert_eq!(offer(c, &mut run), ["deep_water", "mirror_water"]);
    run.upgrade(c, 1).unwrap();
    assert!(has(c, &run, "keen_blade") && !has(c, &run, "black_water"));
    assert!(
        run.removed == ["unfinished_spire"],
        "a taken card is replaced in place"
    );

    let mut run = at_boss(c, 8, &["keen_blade", "soaring_spire"]);
    run.removed.push("unfinished_spire".into());
    run.end_fight(c, Outcome::Won, 5000, None).unwrap();
    assert!(
        matches!(run.state, RunState::Gear(_)),
        "nothing left to upgrade: the gear comes at once"
    );
}

#[test]
fn a_lost_boss_fight_offers_nothing() {
    let c = test_content();
    let mut run = at_boss(c, 5, &[]);
    run.end_fight(c, Outcome::Lost, 0, None).unwrap();
    assert_eq!(run.state, RunState::Lost);
}

#[test]
fn upgrades_stay_out_of_every_other_list() {
    let c = test_content();
    let listed = [
        crate::run::reward::reward_pool(c, "dirgewrought", 0),
        c.staples(),
        c.event_cards(),
    ]
    .concat();
    let ups: Vec<_> = (0..c.cards.cards.len())
        .filter(|&id| c.cards.get(id).upgrade_of.is_some())
        .collect();
    assert_eq!(
        ups.len(),
        8,
        "2 per Unique: Spire, Threshold, and the events' Unique cards"
    );
    for id in ups {
        assert!(!listed.contains(&id));
        assert_eq!(c.cards.get(id).rarity, Rarity::Unique);
        assert!(c.upgrades_of(id).is_empty());
    }
}
