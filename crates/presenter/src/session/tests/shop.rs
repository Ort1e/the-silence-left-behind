//! The Reminder's screen: buying from a shelf, paying to remove a card, leaving.

use super::*;
use crate::session::Shelved;
use duel_core::run::{NodeKind, RunState, Shelf, ShopStock};

/// A run on the map, then at a Reminder with two cards on sale.
fn at_the_reminder(shards: u32) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "2".into();
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    run.shards = shards;
    let cards = run.deck(&s.content)[..2]
        .iter()
        .map(|&card| Shelf {
            card,
            price: 40,
            neutral: false,
        })
        .collect();
    run.state = RunState::Shop(ShopStock {
        cards,
        relic: None,
        gear: Some(("plain_scarf".to_owned(), 50)),
    });
    s.screen = Screen::Shop;
    s
}

fn deck_size(s: &Session) -> usize {
    s.flow.run().expect("a run").deck(&s.content).len()
}

#[test]
fn a_card_is_picked_then_bought() {
    let mut s = at_the_reminder(50);
    assert!(!s.can_buy(), "nothing picked");
    let before = deck_size(&s);
    s.pick_shelf(1);
    s.buy();
    assert_eq!(deck_size(&s), before + 1);
    assert_eq!(s.flow.run().expect("a run").shards, 10);
    s.pick_shelf(0);
    assert!(!s.can_buy(), "10 shards buy nothing");
    s.leave_shop();
    assert_eq!(s.screen, Screen::Map);
    assert!(s.error.is_none(), "{:?}", s.error);
}

#[test]
fn a_removal_can_be_left_or_paid() {
    let mut s = at_the_reminder(50);
    let before = deck_size(&s);
    s.open_removal();
    assert!(s.flow.removing() && s.flow.card_can_go_back());
    s.card_back();
    assert!(!s.flow.removing());
    s.open_removal();
    let run = s.flow.run().expect("a run");
    let card = run
        .removable(&s.content)
        .into_iter()
        .next()
        .expect("a card");
    s.pick_card(card);
    s.take_card();
    assert_eq!(deck_size(&s), before - 1);
    assert_eq!(s.screen, Screen::Shop);
    assert!(!s.flow.removing() && !s.can_open_removal(), "paid for");
}

#[test]
fn a_map_node_opens_the_reminder() {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "2".into();
    s.start_run();
    let run = s.flow.run().expect("a run");
    let node = run.choices()[0];
    let run = s.flow.run_mut().expect("a run");
    run.map.floors[node.0][node.1].kind = NodeKind::Reminder;
    s.pick_node(node);
    assert_eq!(s.screen, Screen::Shop);
}

#[test]
fn a_piece_is_bought_and_a_spare_is_sold() {
    let mut s = at_the_reminder(60);
    let run = s.flow.run_mut().expect("a run");
    run.gear.bag.push("road_map".to_owned());
    assert_eq!(s.shelved(2), Some(Shelved::Gear));
    assert_eq!(s.shelved(3), Some(Shelved::Spare("road_map".to_owned())));
    s.pick_shelf(2);
    s.buy();
    let run = s.flow.run().expect("a run");
    assert_eq!(run.gear.worn, ["plain_scarf"], "its slot was empty");
    assert_eq!(run.shards, 10);
    s.toggle_bag();
    // The shelf of the piece is gone: the spare moved up.
    s.pick_shelf(2);
    s.buy();
    let run = s.flow.run().expect("a run");
    assert!(run.gear.bag.is_empty());
    assert_eq!(run.shards, 25);
    assert!(s.can_open_bag(), "the way back from an empty bag");
    s.toggle_bag();
    assert!(!s.can_open_bag(), "nothing to sell");
    assert!(s.error.is_none(), "{:?}", s.error);
}
