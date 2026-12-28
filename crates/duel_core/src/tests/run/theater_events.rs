//! The Old Theater's card events: a swap (the Dressing Room), a Rare card for life (the Ticket Booth).

use super::outcomes::{at_event, state};
use super::*;
use crate::card::Rarity;
use crate::run::Gain;
use crate::run::reward::reward_pool;

fn swap_offer(run: &Run) -> Vec<CardId> {
    match &state(run).step {
        EventStep::SwapOffer { cards, .. } => cards.clone(),
        s => panic!("no swap offer: {s:?}"),
    }
}

#[test]
fn the_dressing_room_swaps_a_card_for_one_of_its_rarity_and_kind() {
    let c = test_content();
    let sexton = c.cards.id("sexton");
    for seed in 0..20 {
        let mut run = at_event(c, "dressing_room", seed);
        let before = run.deck(c);
        run.choose_event(c, 0).unwrap();
        assert_eq!(state(&run).step, EventStep::Swap);
        assert!(run.leave_event(c).is_err());
        run.event_back().unwrap();
        assert_eq!(state(&run).step, EventStep::Choose);
        run.choose_event(c, 0).unwrap();
        assert!(run.event_card(c, c.cards.id("unfinished_spire")).is_err());
        run.event_card(c, sexton).unwrap();
        let offer = swap_offer(&run);
        assert_eq!(offer.len(), c.rules.reward.swap_offered);
        let like = c.cards.get(sexton);
        for (i, &o) in offer.iter().enumerate() {
            let d = c.cards.get(o);
            assert!(o != sexton && !offer[..i].contains(&o), "{}", d.id);
            assert_eq!(d.rarity, like.rarity);
            assert_eq!(d.kind.is_vestige(), like.kind.is_vestige());
        }
        run.event_back().unwrap();
        assert_eq!(state(&run).step, EventStep::Swap, "back to the deck");
        run.event_card(c, sexton).unwrap();
        let again = swap_offer(&run);
        assert_eq!(
            again, offer,
            "backing out and picking the same card again gives the same offer"
        );
        let other = run.deck(c).into_iter().find(|x| !offer.contains(x));
        assert!(run.event_card(c, other.unwrap()).is_err());
        let to = offer[seed as usize % offer.len()];
        run.event_card(c, to).unwrap();
        assert_eq!(state(&run).gains, [Gain::Swapped { from: sexton, to }]);
        let count = |d: &[usize], id| d.iter().filter(|&&x| x == id).count();
        let deck = run.deck(c);
        assert_eq!(deck.len(), before.len());
        assert_eq!(count(&deck, sexton), count(&before, sexton) - 1);
        assert_eq!(count(&deck, to), count(&before, to) + 1);
        assert!(run.event_back().is_err());
        run.leave_event(c).unwrap();
        assert_eq!(run.state, RunState::Map);
    }
}

#[test]
fn the_dressing_room_gives_nothing_when_no_card_can_be_swapped() {
    let c = test_content();
    let mut run = at_event(c, "dressing_room", 1);
    while let Some(&card) = run.swappable(c).first() {
        run.remove_card(c, card).unwrap();
    }
    run.choose_event(c, 0).unwrap();
    assert_eq!(state(&run).step, EventStep::Done);
    assert_eq!(state(&run).gains, [Gain::Nothing]);
    run.leave_event(c).unwrap();
}

#[test]
fn the_ticket_booth_gives_one_of_three_rare_class_cards_for_life() {
    let c = test_content();
    let pool = reward_pool(c, "dirgewrought", 0);
    for seed in 0..20 {
        let mut run = at_event(c, "ticket_booth", seed);
        run.choose_event(c, 0).unwrap();
        assert_eq!(run.start_life, c.rules.player_life_points - 1000);
        let EventStep::Rare(offer) = state(&run).step.clone() else {
            panic!("a Rare card to pick");
        };
        let distinct: std::collections::HashSet<_> = offer.iter().collect();
        assert_eq!((offer.len(), distinct.len()), (3, 3));
        for &o in &offer {
            assert_eq!(c.cards.get(o).rarity, Rarity::Rare);
            assert!(pool.contains(&o), "{}", c.cards.get(o).id);
        }
        assert!(run.event_back().is_err(), "paid: no way back");
        let other = pool.iter().find(|x| !offer.contains(x));
        assert!(run.event_card(c, *other.unwrap()).is_err());
        run.event_card(c, offer[1]).unwrap();
        assert!(run.deck(c).contains(&offer[1]));
        assert_eq!(state(&run).gains, [Gain::Life(-1000), Gain::Card(offer[1])]);
        run.leave_event(c).unwrap();
    }
}

#[test]
fn the_ticket_booth_can_take_the_last_life() {
    let c = test_content();
    let mut run = at_event(c, "ticket_booth", 1);
    run.start_life = 1000;
    run.choose_event(c, 0).unwrap();
    assert_eq!(run.state, RunState::Lost);
    assert!(run.cards.is_empty());
}

#[test]
fn the_ticket_booth_gives_nothing_without_a_rare_card() {
    let mut c = test_content().clone();
    for id in reward_pool(&c, "dirgewrought", 0) {
        if c.cards.get(id).rarity == Rarity::Rare {
            c.cards.edit(id).rarity = Rarity::Uncommon;
        }
    }
    let mut run = at_event(&c, "ticket_booth", 1);
    run.choose_event(&c, 0).unwrap();
    assert_eq!(state(&run).gains, [Gain::Life(-1000), Gain::Nothing]);
    assert_eq!(state(&run).step, EventStep::Done);
}

#[test]
fn the_ticket_booth_sells_a_relic_for_shards() {
    let c = test_content();
    let mut run = at_event(c, "ticket_booth", 1);
    run.shards = 39;
    assert!(run.choose_event(c, 1).is_err());
    run.shards = 40;
    run.choose_event(c, 1).unwrap();
    let relic = Gain::Relic(run.relics.last().cloned());
    assert_eq!(state(&run).gains, [Gain::ShardsPaid(40), relic]);
    assert_eq!(run.shards, 0);
}
