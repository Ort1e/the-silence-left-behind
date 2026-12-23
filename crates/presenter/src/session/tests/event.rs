//! The event screen's card questions: a swap (the deck, then the offer) and a Rare card pick.

use super::*;
use duel_core::CardId;
use duel_core::run::{EventState, EventStep, Gain, RunState};

fn at_event(id: &str) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    run.state = RunState::Event(EventState {
        event: id.into(),
        step: EventStep::Choose,
        gains: vec![],
    });
    s.screen = Screen::Event;
    s
}

fn first_offered(s: &Session) -> CardId {
    let all = 0..s.content.cards.cards.len();
    all.into_iter().find(|&c| s.card_offers(c)).expect("a card")
}

#[test]
fn the_event_swap_picks_a_card_then_one_of_the_offer_and_can_go_back() {
    let mut s = at_event("dressing_room");
    let deck = s.run_deck().iter().map(|x| x.1).sum::<usize>();
    s.choose_event(0);
    assert_eq!(s.flow.event_step(), Some(&EventStep::Swap));
    assert!(s.flow.card_can_go_back());
    let out = first_offered(&s);
    s.pick_card(out);
    s.take_card();
    let Some(EventStep::SwapOffer { cards, .. }) = s.flow.event_step().cloned() else {
        panic!("an offer: {:?}", s.flow.event_step());
    };
    assert!(!s.card_offers(out) && cards.iter().all(|&c| s.card_offers(c)));
    s.card_back();
    assert_eq!(
        s.flow.event_step(),
        Some(&EventStep::Swap),
        "back to the deck"
    );
    s.pick_card(out);
    s.take_card();
    let to = first_offered(&s);
    s.pick_card(to);
    s.take_card();
    assert!(s.error.is_none(), "{:?}", s.error);
    assert_eq!(s.flow.event_step(), Some(&EventStep::Done));
    assert!(!s.flow.card_can_go_back());
    assert_eq!(s.run_deck().iter().map(|x| x.1).sum::<usize>(), deck);
    s.leave_event();
    assert_eq!(s.screen, Screen::Map);
}

#[test]
fn the_ticket_booth_offers_rare_cards_only() {
    let mut s = at_event("ticket_booth");
    s.choose_event(0);
    let Some(EventStep::Rare(offer)) = s.flow.event_step().cloned() else {
        panic!("a Rare pick: {:?}", s.flow.event_step());
    };
    assert!(!s.flow.card_can_go_back());
    let card = first_offered(&s);
    assert!(offer.contains(&card));
    s.pick_card(card);
    s.take_card();
    let RunState::Event(e) = &s.flow.run().expect("a run").state else {
        panic!("in the event");
    };
    assert_eq!(e.gains, [Gain::Life(-1000), Gain::Card(card)]);
}
