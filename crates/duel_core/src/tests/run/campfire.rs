//! The choice of the rest site: life back, or a card swapped.

use super::*;
use crate::run::{Gain, RestStep};

/// A run with the campfire open, hurt.
fn at_campfire(c: &Content) -> Run {
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    let floor = c.rules.map.rest_floor.unwrap();
    run.path.push((floor - 1, 0));
    run.start_life = 1000;
    let node = run.choices()[0];
    run.open_rest(node).unwrap();
    run
}

#[test]
fn rest_gives_life_and_removes_nothing() {
    let c = test_content();
    let mut run = at_campfire(c);
    let deck = run.deck(c);
    let heal = run.rest_heal(c);
    assert!(heal > 0);
    run.rest(c).unwrap();
    assert_eq!(run.state, RunState::Rest(RestStep::Done(Gain::Life(heal))));
    assert_eq!((run.start_life, run.deck(c)), (1000 + heal, deck));
    assert!(run.rest(c).is_err() && run.prepare(c).is_err(), "one only");
    run.leave_rest().unwrap();
    assert_eq!(run.state, RunState::Map);
}

/// The cards on offer after picking `card` at the campfire.
fn offer_for(c: &Content, run: &mut Run, card: usize) -> Vec<usize> {
    run.prepare(c).unwrap();
    run.rest_card(c, card).unwrap();
    match &run.state {
        RunState::Rest(RestStep::Offer { cards, .. }) => cards.clone(),
        other => panic!("no offer: {other:?}"),
    }
}

#[test]
fn the_offer_is_distinct_and_of_the_same_rarity_and_kind() {
    let c = test_content();
    for seed in 0..20 {
        let mut run = at_campfire(c);
        run.seed = seed;
        run.rng = crate::rng::Rng::new(crate::rng::mix(seed));
        for card in run.swappable(c) {
            let mut run = run.clone();
            let offer = offer_for(c, &mut run, card);
            let like = c.cards.get(card);
            assert!(
                (1..=c.rules.reward.swap_offered).contains(&offer.len()),
                "{} {offer:?}",
                like.id
            );
            for (i, &o) in offer.iter().enumerate() {
                let d = c.cards.get(o);
                assert!(o != card && !offer[..i].contains(&o), "{}", d.id);
                assert_eq!(d.rarity, like.rarity, "{} for {}", d.id, like.id);
                assert_eq!(d.kind.is_vestige(), like.kind.is_vestige());
                assert!(!d.draft && d.rarity != crate::card::Rarity::Unique);
            }
        }
    }
}

#[test]
fn the_offer_is_the_same_for_the_same_run() {
    let c = test_content();
    let sexton = c.cards.id("sexton");
    let mut a = at_campfire(c);
    let mut b = at_campfire(c);
    assert_eq!(offer_for(c, &mut a, sexton), offer_for(c, &mut b, sexton));
}

#[test]
fn swapping_changes_the_deck_and_gives_no_life() {
    let c = test_content();
    let mut run = at_campfire(c);
    let sexton = c.cards.id("sexton");
    let before = run.deck(c);
    let offer = offer_for(c, &mut run, sexton);
    assert!(run.rest_swap(c, offer.len()).is_err(), "no such slot");
    run.rest_swap(c, 0).unwrap();
    let to = offer[0];
    assert_eq!(
        run.state,
        RunState::Rest(RestStep::Done(Gain::Swapped { from: sexton, to }))
    );
    let count = |d: &[usize], id| d.iter().filter(|&&x| x == id).count();
    let deck = run.deck(c);
    assert_eq!(deck.len(), before.len());
    assert_eq!(count(&deck, sexton), count(&before, sexton) - 1);
    assert_eq!(count(&deck, to), count(&before, to) + 1);
    assert_eq!(run.start_life, 1000);
    assert!(run.rest(c).is_err() && run.prepare(c).is_err(), "one only");
    assert!(run.rest_card(c, sexton).is_err() && run.rest_back().is_err());
    assert!(run.rest_swap(c, 0).is_err());
    run.leave_rest().unwrap();
    // The boss comes next.
    let node = next_fight(c, &mut run);
    assert_eq!(run.map.node(node).unwrap().kind, NodeKind::Boss);
    let g = run.enter(c, node, false).unwrap();
    assert_eq!(cards_owned(&g), before.len());
}

#[test]
fn a_unique_card_cannot_be_swapped_and_steps_keep_their_order() {
    let c = test_content();
    let mut run = at_campfire(c);
    let sexton = c.cards.id("sexton");
    let unique = c.cards.id("unfinished_spire");
    assert!(run.rest_card(c, sexton).is_err() && run.rest_back().is_err());
    assert!(run.rest_swap(c, 0).is_err());
    assert!(run.leave_rest().is_err(), "a choice to make first");
    assert!(!run.swappable(c).contains(&unique));
    run.prepare(c).unwrap();
    assert!(run.rest(c).is_err() && run.leave_rest().is_err());
    assert!(run.rest_swap(c, 0).is_err(), "no offer yet");
    assert!(run.rest_card(c, unique).is_err());
}

#[test]
fn back_goes_from_the_offer_to_the_list_to_the_choice() {
    let c = test_content();
    let mut run = at_campfire(c);
    let sexton = c.cards.id("sexton");
    let first = offer_for(c, &mut run, sexton);
    run.rest_back().unwrap();
    assert_eq!(run.state, RunState::Rest(RestStep::Swap));
    run.rest_card(c, sexton).unwrap();
    assert_eq!(
        run.state,
        RunState::Rest(RestStep::Offer {
            out: sexton,
            cards: first
        }),
        "backing out and picking the same card again gives the same offer"
    );
    run.rest_back().unwrap();
    run.rest_back().unwrap();
    assert_eq!(run.state, RunState::Rest(RestStep::Choose));
    assert!(run.rest_back().is_err());
    run.rest(c).unwrap();
}

#[test]
fn prepare_needs_a_card_to_swap() {
    let c = test_content();
    let mut run = at_campfire(c);
    while let Some(&card) = run.removable(c).first() {
        run.remove_card(c, card).unwrap();
    }
    assert!(run.swappable(c).is_empty() && run.prepare(c).is_err());
    run.rest(c).unwrap();
}
