//! The event screen: its card questions (a swap, a Rare card pick) and the rows of its choices.

use super::*;
use crate::view::{ChoiceOption, EffectRole, EffectRow, EventStopView};
use duel_core::CardId;
use duel_core::content::{Branch, EventChoice, EventOutcome, EventPage, Odds};
use duel_core::run::{EventState, EventStep, Gain, RunState};

fn at_event(id: &str) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    run.state = RunState::Event(EventState::open(id));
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

fn choices_of(s: &Session) -> Vec<ChoiceOption> {
    match EventStopView::of(s) {
        Some(EventStopView::Choose { choices, .. }) => choices,
        _ => panic!("a choice to make"),
    }
}

fn roles(rows: &[EffectRow]) -> Vec<EffectRole> {
    rows.iter().map(|r| r.role).collect()
}

/// An event made for the rows: a cost and a curse, a roll that goes on, a price.
fn at_rows_event() -> Session {
    let mut c = test_content().clone();
    let curse = EventOutcome::GainCurse("rotting_burden".into());
    let side = |outcomes, then: Option<&str>| Branch {
        outcomes,
        then: then.map(str::to_owned),
    };
    let choice = |outcomes| EventChoice {
        outcomes,
        ..EventChoice::default()
    };
    let rolled = EventChoice {
        odds: Some(Odds {
            percent: 60,
            good: side(Vec::new(), Some("end")),
            bad: side(vec![curse.clone()], None),
        }),
        ..EventChoice::default()
    };
    let paid = vec![EventOutcome::GenericRelic, EventOutcome::PayShards(30)];
    let cost = vec![
        curse,
        EventOutcome::Shards(10, 15),
        EventOutcome::Life(-100),
    ];
    let def = c.events.iter_mut().find(|e| e.id == "hollow_well");
    let def = def.expect("the well");
    def.choices = vec![choice(cost), rolled, choice(paid)];
    def.pages = vec![EventPage {
        id: "end".into(),
        choices: Vec::new(),
    }];
    let mut s = Session::new(c, None);
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    run.state = RunState::Event(EventState::open("hollow_well"));
    run.shards = 12;
    s.screen = Screen::Event;
    s
}

#[test]
fn rows_put_costs_first_and_name_their_cards() {
    use EffectRole::{Cost, Curse, Gain};
    let choices = choices_of(&at_rows_event());
    assert_eq!(roles(&choices[0].rows), [Cost, Curse, Gain]);
    let card = choices[0].rows[1].card.as_ref().expect("the curse");
    assert_eq!(card.about.name, "Rotting Burden");
}

#[test]
fn a_roll_has_two_sides_and_no_sure_row() {
    let choices = choices_of(&at_rows_event());
    let odds = choices[1].odds.as_ref().expect("a roll");
    assert!(choices[1].rows.is_empty());
    assert_eq!(odds.percent, 60);
    assert_eq!(roles(&odds.good), [EffectRole::GoesOn]);
    assert_eq!(roles(&odds.bad), [EffectRole::Curse]);
}

#[test]
fn a_choice_too_dear_says_what_is_needed_and_held() {
    let choices = choices_of(&at_rows_event());
    let why = choices[2].refused.as_deref();
    assert_eq!(why, Some("30 memory shards needed, you have 12."));
}

#[test]
fn an_ending_gives_rows_one_page_deeper() {
    // The first seed whose roll is good: the page "end", which has no choice.
    let done = (0..50).find_map(|seed| {
        let mut s = at_rows_event();
        s.flow.run_mut().expect("a run").seed = seed;
        s.choose_event(1);
        match EventStopView::of(&s) {
            Some(EventStopView::Done { scene, gains, .. }) if scene.depth == 1 => {
                Some((scene, gains))
            }
            _ => None,
        }
    });
    let (scene, gains) = done.expect("a good roll");
    assert_eq!(scene.id, "hollow_well");
    assert!(gains.is_empty());
}
