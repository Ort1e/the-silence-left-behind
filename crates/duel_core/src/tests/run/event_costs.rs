//! Event outcomes that cost shards, copy a card or change the next enemy.

use super::outcomes::{at_event, state};
use super::*;
use crate::content::{EventChoice, EventDef, EventOutcome};
use crate::run::Gain;

/// An event of one choice for each list of outcomes.
fn with_choices(choices: Vec<Vec<EventOutcome>>) -> Content {
    let mut c = test_content().clone();
    let choices = choices.into_iter().map(|outcomes| EventChoice {
        outcomes,
        ..EventChoice::default()
    });
    c.events.push(EventDef {
        id: "test_deal".to_owned(),
        choices: choices.collect(),
        pages: vec![],
    });
    c
}

#[test]
fn a_choice_too_dear_is_refused_and_a_paid_one_takes_its_shards() {
    use EventOutcome::{Life, Nothing, PayShards};
    let c = with_choices(vec![vec![PayShards(30), Life(100)], vec![Nothing]]);
    let mut run = at_event(&c, "test_deal", 1);
    run.start_life = 5000;
    run.shards = 29;
    let before = run.clone();
    assert_eq!(run.shards_missing(&run.event_choices(&c)[0]), Some(1));
    assert_eq!(run.safe_event_choices(&c), [1]);
    assert!(run.choose_event(&c, 0).is_err());
    assert_eq!(state(&run), state(&before));
    run.shards = 30;
    run.choose_event(&c, 0).unwrap();
    assert_eq!(run.shards, 0);
    assert_eq!(state(&run).gains, [Gain::ShardsPaid(30), Gain::Life(100)]);
}

#[test]
fn a_copy_adds_a_second_card_but_never_a_unique_one() {
    let c = with_choices(vec![
        vec![EventOutcome::CopyCard],
        vec![EventOutcome::Nothing],
    ]);
    let mut run = at_event(&c, "test_deal", 1);
    run.cards.push("rotting_burden".to_owned());
    let copyable = run.copyable(&c);
    let unique = |id: &CardId| c.cards.get(*id).rarity == crate::card::Rarity::Unique;
    assert!(!copyable.is_empty() && !copyable.iter().any(unique));
    let card = copyable[0];
    let count = |run: &Run| run.deck(&c).iter().filter(|&&x| x == card).count();
    let had = count(&run);
    run.choose_event(&c, 0).unwrap();
    // Nothing given yet: it can be taken back.
    run.event_back().unwrap();
    run.choose_event(&c, 0).unwrap();
    assert!(run.event_card(&c, c.cards.id("rotting_burden")).is_err());
    run.event_card(&c, card).unwrap();
    assert_eq!(count(&run), had + 1);
    assert_eq!(state(&run).step, EventStep::Done);
}

#[test]
fn a_vestige_is_copied_only_while_there_is_room() {
    let c = test_content();
    let mut run = Run::new(c, "dirgewrought", 1).unwrap();
    let vestige = |id: &CardId| c.cards.get(*id).kind.is_vestige();
    let one = (0..c.cards.cards.len())
        .find(|id| vestige(id) && c.cards.get(*id).rarity != crate::card::Rarity::Unique)
        .expect("a Vestige");
    let id = c.cards.get(one).id.clone();
    run.cards.push(id.clone());
    assert!(run.copyable(c).contains(&one));
    run.cards.extend(vec![id; c.rules.deck.vestiges_max]);
    assert!(!run.copyable(c).iter().any(vestige));
}

#[test]
fn the_next_enemy_alone_starts_with_the_life_events_gave_it() {
    use EventOutcome::NextFight;
    let c = with_choices(vec![vec![NextFight(-20), NextFight(-5)], vec![]]);
    let mut run = Run::new(&c, "dirgewrought", 3).unwrap();
    let node = next_fight(&c, &mut run);
    let plain = run.enemy_life_percent(&c, node).unwrap_or(100);
    let base = |r: &Run| {
        let mut r = r.clone();
        r.enter(&c, node, false).unwrap().board.enemy.life_points
    };
    let full = base(&run);
    run.state = at_event(&c, "test_deal", 1).state;
    run.choose_event(&c, 0).unwrap();
    run.leave_event(&c).unwrap();
    assert_eq!(run.next_enemy_life, -25);
    assert_eq!(run.enemy_life_percent(&c, node), Some(plain * 75 / 100));
    assert!(base(&run) < full);
    // A save keeps it, the fight uses it up.
    let mut run = run.save().unwrap().restore(&c).unwrap();
    assert_eq!(run.next_enemy_life, -25);
    run.enter(&c, node, false).unwrap();
    run.end_fight(&c, Outcome::Won, 5000, None).unwrap();
    assert_eq!(run.next_enemy_life, 0);
}
