//! The Reminder: its place on the map, its stock, buying, removing, leaving.

use super::*;
use crate::run::{Map, RunState};

/// A run standing in a Reminder (the first seed that has one on the way), and its seed.
fn at_reminder(c: &Content) -> Run {
    for seed in 0..60 {
        let mut run = Run::new(c, "dirgewrought", seed).unwrap();
        for _ in 0..40 {
            let choices = run.choices();
            let Some(&first) = choices.first() else { break };
            let kind = |n: NodeRef| run.map.node(n).unwrap().kind;
            if let Some(&node) = choices.iter().find(|&&n| kind(n) == NodeKind::Reminder) {
                run.open_reminder(c, node).unwrap();
                return run;
            }
            match kind(first) {
                NodeKind::Fight | NodeKind::Boss => {
                    let g = run.enter(c, first, false).unwrap();
                    let (outcome, life) = bot_fight(g);
                    run.end_fight(c, outcome, life, None).unwrap();
                    if let RunState::Reward(_) = run.state {
                        run.take(c, &[]).unwrap();
                    }
                }
                _ => {
                    next_fight(c, &mut run);
                    break;
                }
            }
        }
    }
    panic!("no Reminder reached in 60 seeds");
}

/// The fewest and the most Reminders on a path starting at `node`.
fn reminders_from(map: &Map, at: NodeRef) -> (usize, usize) {
    let n = map.node(at).unwrap();
    let own = usize::from(n.kind == NodeKind::Reminder);
    let next: Vec<(usize, usize)> = n
        .next
        .iter()
        .map(|&i| reminders_from(map, (at.0 + 1, i)))
        .collect();
    let fewest = next.iter().map(|x| x.0).min().unwrap_or(0);
    let most = next.iter().map(|x| x.1).max().unwrap_or(0);
    (own + fewest, own + most)
}

#[test]
fn every_path_meets_the_reminders_the_rules_allow_and_never_on_a_stop() {
    let c = test_content();
    let (min, max) = c.rules.map.reminders;
    let mut with = 0;
    for seed in 0..200 {
        let map = Run::new(c, "dirgewrought", seed).unwrap().map;
        for i in 0..map.floors[0].len() {
            let (fewest, most) = reminders_from(&map, (0, i));
            assert!(most <= max, "seed {seed}: {most} Reminders on a path");
            if fewest >= min {
                with += 1;
            }
        }
        for (f, floor) in map.floors.iter().enumerate() {
            for n in floor {
                if n.kind == NodeKind::Reminder {
                    assert!(f > 0, "seed {seed}: a Reminder on the first floor");
                    assert!(n.enemy.is_empty() && n.event.is_empty());
                }
            }
            if f == c.rules.map.chest_floor.unwrap_or(usize::MAX)
                || f == c.rules.map.rest_floor.unwrap_or(usize::MAX)
            {
                assert!(floor.iter().all(|n| n.kind != NodeKind::Reminder));
            }
        }
    }
    assert!(with > 300, "only {with} of 600 starts keep the minimum");
}

#[test]
fn the_stock_follows_the_rules_and_is_the_same_for_the_same_seed() {
    let c = test_content();
    let run = at_reminder(c);
    let RunState::Shop(stock) = &run.state else {
        panic!("not in a shop")
    };
    let rules = &c.rules.shop;
    assert_eq!(
        stock.cards.iter().filter(|s| !s.neutral).count(),
        rules.class_cards
    );
    assert!(stock.cards.iter().filter(|s| s.neutral).count() <= rules.neutral_cards);
    assert!(stock.relic.is_some());
    assert!(stock.cards.iter().all(|s| s.price > 0));
    // Same seed, same walk: the same shelves.
    let again = at_reminder(c);
    assert_eq!(run.state, again.state);
}

#[test]
fn a_save_keeps_the_shards_the_removals_paid_and_the_purchases() {
    let c = test_content();
    let mut run = at_reminder(c);
    run.shards = 500;
    run.buy_card(c, 0).unwrap();
    run.buy_relic().unwrap();
    let card = run.removable(c)[0];
    run.buy_removal(c, card).unwrap();
    run.leave_reminder().unwrap();
    let back = run.save().unwrap().restore(c).unwrap();
    assert_eq!(
        (back.shards, back.removals_paid, &back.cards, &back.relics),
        (run.shards, 1, &run.cards, &run.relics)
    );
    assert_eq!(back.removal_price(c), run.removal_price(c));
}

#[test]
fn buying_costs_shards_and_a_shelf_is_sold_once() {
    let c = test_content();
    let mut run = at_reminder(c);
    let RunState::Shop(stock) = run.state.clone() else {
        panic!("not in a shop")
    };
    let cards = run.cards.len();
    assert!(run.buy_card(c, 0).is_err(), "no shards yet");
    assert_eq!(run.cards.len(), cards);
    run.shards = 1000;
    let price = stock.cards[0].price;
    run.buy_card(c, 0).unwrap();
    assert_eq!(run.shards, 1000 - price);
    assert_eq!(run.cards.last(), Some(&c.cards.get(stock.cards[0].card).id));
    let RunState::Shop(now) = &run.state else {
        panic!("left the shop")
    };
    assert_eq!(now.cards.len(), stock.cards.len() - 1);
    let (relic, price) = stock.relic.clone().unwrap();
    run.shards = price - 1;
    assert!(run.buy_relic().is_err());
    run.shards = price;
    run.buy_relic().unwrap();
    assert_eq!((run.shards, run.relics.last()), (0, Some(&relic)));
    assert!(run.buy_relic().is_err(), "sold");
}

#[test]
fn a_removal_costs_more_each_time_and_a_unique_card_stays() {
    let c = test_content();
    let mut run = at_reminder(c);
    run.shards = 10_000;
    let first = run.removal_price(c);
    let removable = run.removable(c);
    run.buy_removal(c, removable[0]).unwrap();
    assert_eq!(run.shards, 10_000 - first);
    assert_eq!(run.removal_price(c), first + c.rules.shop.removal_price.1);
    let unique = run
        .deck(c)
        .into_iter()
        .find(|&id| c.cards.get(id).rarity == crate::card::Rarity::Unique && !c.cards.get(id).curse)
        .expect("the starter has a Unique card");
    let held = run.shards;
    assert!(run.buy_removal(c, unique).is_err());
    assert_eq!(run.shards, held, "nothing paid for a refused removal");
}

#[test]
fn leaving_goes_back_to_the_map_and_nothing_is_bought_outside() {
    let c = test_content();
    let mut run = at_reminder(c);
    assert!(run.choices().is_empty(), "in the shop, no node to go to");
    run.leave_reminder().unwrap();
    assert_eq!(run.state, RunState::Map);
    assert!(run.leave_reminder().is_err());
    assert!(run.buy_relic().is_err());
}
