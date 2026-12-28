//! Removing cards from the run's deck.

use super::*;

fn count(c: &Content, run: &Run, id: &str) -> usize {
    let id = c.cards.id(id);
    run.deck(c).iter().filter(|&&x| x == id).count()
}

#[test]
fn a_removed_card_is_gone_from_the_next_fight() {
    let c = test_content();
    // An event on the way could give a card.
    let (mut run, node) = (0..50)
        .find_map(|seed| {
            let run = Run::new(c, "dirgewrought", seed).unwrap();
            let fight = |n: &NodeRef| run.map.node(*n).unwrap().kind == NodeKind::Fight;
            let node = run.choices().into_iter().find(fight)?;
            Some((run, node))
        })
        .expect("a map starting with a fight");
    let sexton = c.cards.id("sexton");
    run.remove_card(c, sexton).unwrap();
    assert_eq!(count(c, &run, "sexton"), 2);
    let g = run.enter(c, node, false).unwrap();
    let p = &g.board.player;
    let piles = [&p.deck, &p.hand, &p.graveyard, &p.banished];
    assert_eq!(piles.iter().flat_map(|x| x.iter()).count(), 11);
}

#[test]
fn taken_cards_go_first_then_starter_ones_down_to_none() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 3).unwrap();
    run.cards.push("sexton".into());
    let sexton = c.cards.id("sexton");
    run.remove_card(c, sexton).unwrap();
    assert!(run.cards.is_empty() && run.removed.is_empty());
    for _ in 0..3 {
        run.remove_card(c, sexton).unwrap();
    }
    assert_eq!(count(c, &run, "sexton"), 0);
    assert!(run.remove_card(c, sexton).is_err());
}

#[test]
fn the_unique_card_stays_and_a_vestige_frees_its_slot() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    let before = run.deck(c).len();
    assert!(run.remove_card(c, c.cards.id("unfinished_spire")).is_err());
    assert_eq!(run.deck(c).len(), before);
    run.cards = vec!["lullaby_engine".into(); c.rules.deck.vestiges_max - 1];
    run.remove_card(c, c.cards.id("lullaby_engine")).unwrap();
    run.remove_card(c, c.cards.id("lullaby_engine")).unwrap();
    run.cards.push("wound_lullaby".into());
    let node = next_fight(c, &mut run);
    let g = run.enter(c, node, false).unwrap();
    assert_eq!(g.board.player.vestiges.len(), c.rules.deck.vestiges_max - 1);
}

#[test]
fn a_removed_vestige_leaves_room_for_the_copy_of_a_new_one() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    run.relics.push("twin_mirror".into());
    let lullaby = c.cards.id("lullaby_engine");
    let vestiges = |run: &Run| {
        let deck = run.deck(c);
        let held = deck.iter().filter(|&&id| c.cards.get(id).kind.is_vestige());
        held.count()
    };
    let max = c.rules.deck.vestiges_max;
    // Two places left once a starter one is removed: the new one and its copy.
    run.remove_card(c, lullaby).unwrap();
    while vestiges(&run) < max - 2 {
        run.cards.push("wound_lullaby".into());
    }
    assert_eq!(run.gain_card(c, lullaby), 2);
    assert_eq!(vestiges(&run), max);
}

#[test]
fn the_copy_never_takes_the_place_of_another_card_picked() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    run.relics.push("twin_mirror".into());
    let (lullaby, wound) = (c.cards.id("lullaby_engine"), c.cards.id("wound_lullaby"));
    let vestiges = |run: &Run| {
        let deck = run.deck(c);
        let held = deck.iter().filter(|&&id| c.cards.get(id).kind.is_vestige());
        held.count()
    };
    let max = c.rules.deck.vestiges_max;
    while vestiges(&run) < max - 2 {
        run.cards.push("wound_lullaby".into());
    }
    // Two places left, two Vestiges picked: both join, neither is copied.
    let before = run.deck(c).len();
    run.state = RunState::Reward(vec![lullaby, wound]);
    run.take(c, &[0, 1]).unwrap();
    assert_eq!(run.deck(c).len(), before + 2);
    assert_eq!(vestiges(&run), max);
}
