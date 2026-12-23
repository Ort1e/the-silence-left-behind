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
