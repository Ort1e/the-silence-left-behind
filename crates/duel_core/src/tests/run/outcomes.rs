//! What each event choice gives, card questions, losing the run.

use super::*;
use crate::Lang;
use crate::describe::{choice_text, gain_text};
use crate::run::{EventState, Gain};

/// A run with the event `id` open.
pub(super) fn at_event(c: &Content, id: &str, seed: u64) -> Run {
    let mut run = Run::new(c, "dirgewrought", seed).unwrap();
    run.path.push((0, 0));
    run.state = RunState::Event(EventState {
        event: id.to_owned(),
        step: EventStep::Choose,
        gains: vec![],
    });
    run
}

pub(super) fn state(run: &Run) -> &EventState {
    match &run.state {
        RunState::Event(e) => e,
        s => panic!("not in an event: {s:?}"),
    }
}

/// Takes the choice that asks nothing: what it gave.
fn gains(c: &Content, run: &mut Run, choice: usize) -> Vec<Gain> {
    run.choose_event(c, choice).unwrap();
    assert_eq!(state(run).step, EventStep::Done);
    state(run).gains.clone()
}

#[test]
fn every_choice_has_its_text() {
    let c = test_content();
    let texts: Vec<[String; 2]> = c
        .events
        .iter()
        .map(|e| {
            [
                choice_text(c.language(Lang::En), c, &e.choices[0]),
                choice_text(c.language(Lang::En), c, &e.choices[1]),
            ]
        })
        .collect();
    let remove = "Remove 1 card from your deck.";
    let shards = "Gain 15 to 25 memory shards.";
    let want = [
        [remove, shards],
        [
            "Choose 1 of 3 generic staples to add to your deck.",
            "Recover 700 Life Points.",
        ],
        [
            "Lose 600 Life Points. Add Black Water to your deck.",
            "Recover 300 Life Points.",
        ],
        ["Add Rust-Eaten Blade to your deck.", remove],
        [
            "Gain a random power you have unlocked and don't own yet; if there is none, a card reward.",
            remove,
        ],
        ["Recover 1200 Life Points.", "Gain a random generic relic."],
        [
            "Lose 800 Life Points. Gain a random generic relic.",
            "Recover 800 Life Points.",
        ],
        [
            "Swap 1 card of your deck for 1 of 3 cards of the same rarity and kind.",
            shards,
        ],
        [
            "Lose 1000 Life Points. Choose 1 of 3 Rare cards of your class to add to your deck.",
            remove,
        ],
        [
            "A curse joins your deck. Choose 1 of 3 Rare cards of your class to add to your deck.",
            "Nothing happens.",
        ],
        ["Choose 1 of 3 generic staples to add to your deck.", remove],
        [
            "Lose 700 Life Points. Swap 1 card of your deck for 1 of 3 cards of the same rarity and kind.",
            shards,
        ],
    ];
    assert_eq!(texts, want);
}

#[test]
fn life_comes_back_up_to_the_maximum() {
    let c = test_content();
    let cases = [
        ("last_campsite", 1, 700),
        ("hollow_well", 1, 300),
        ("verdant_spring", 0, 1200),
        ("ghost_light", 1, 800),
    ];
    for (id, choice, n) in cases {
        for (life, want) in [(2000, n), (7900, 100), (8000, 0)] {
            let mut run = at_event(c, id, 1);
            run.start_life = life;
            assert_eq!(gains(c, &mut run, choice), [Gain::Life(want)], "{id}");
            assert_eq!(run.start_life, life + want);
        }
    }
}

#[test]
fn three_events_pay_shards_from_the_run_seed() {
    let c = test_content();
    for id in ["forgotten_offering", "dressing_room", "orchestra_stand"] {
        let mut run = at_event(c, id, 1);
        let before = (run.shards, run.start_life);
        let got = gains(c, &mut run, 1);
        let [Gain::Shards(n)] = got[..] else {
            panic!("{id}: {got:?}")
        };
        assert!((15..=25).contains(&n), "{id}: {n}");
        assert_eq!((run.shards, run.start_life), (before.0 + n, before.1));
    }
}

#[test]
fn the_well_gives_black_water_for_life() {
    let c = test_content();
    let mut run = at_event(c, "hollow_well", 1);
    let water = c.cards.id("black_water");
    let got = gains(c, &mut run, 0);
    assert_eq!(got, [Gain::Life(-600), Gain::Card(water)]);
    assert_eq!(
        (run.start_life, run.cards.as_slice()),
        (7400, &["black_water".to_owned()][..])
    );
    assert!(run.deck(c).contains(&water));
    assert!(!run.removable(c).contains(&water), "Unique cards stay");
}

#[test]
fn a_choice_that_takes_the_last_life_loses_the_run() {
    let c = test_content();
    let reach = &c.event("hollow_well").unwrap().choices[0];
    for (life, lost) in [(601, false), (600, true), (1, true)] {
        let mut run = at_event(c, "hollow_well", 1);
        run.start_life = life;
        assert_eq!(run.choice_kills(c, reach), lost);
        run.choose_event(c, 0).unwrap();
        assert_eq!(run.state == RunState::Lost, lost);
        assert_eq!(run.cards.is_empty(), lost, "nothing more when it loses");
        if lost {
            assert_eq!((run.start_life, run.floors_cleared()), (0, 0));
            assert!(run.choices().is_empty() && run.leave_event(c).is_err());
        }
    }
}

#[test]
fn a_removal_can_be_taken_back_until_a_card_is_picked() {
    let c = test_content();
    for (id, choice) in [
        ("forgotten_offering", 0),
        ("forgotten_blade", 1),
        ("old_passage", 1),
    ] {
        let mut run = at_event(c, id, 1);
        let deck = run.deck(c).len();
        run.choose_event(c, choice).unwrap();
        assert!(run.leave_event(c).is_err());
        run.event_back().unwrap();
        run.choose_event(c, choice).unwrap();
        let spire = c.cards.id("unfinished_spire");
        assert!(run.event_card(c, spire).is_err());
        let sexton = c.cards.id("sexton");
        run.event_card(c, sexton).unwrap();
        assert_eq!(state(&run).gains, [Gain::Removed(sexton)]);
        assert_eq!(run.deck(c).len(), deck - 1);
        assert!(run.event_back().is_err() && run.event_card(c, sexton).is_err());
        run.leave_event(c).unwrap();
    }
}

#[test]
fn the_campsite_shows_three_different_staples() {
    let c = test_content();
    let mut seen = std::collections::HashSet::new();
    for seed in 0..40 {
        let mut run = at_event(c, "last_campsite", seed);
        run.choose_event(c, 0).unwrap();
        let EventStep::Staple(offer) = state(&run).step.clone() else {
            panic!("a staple to pick");
        };
        let distinct: std::collections::HashSet<_> = offer.iter().collect();
        assert_eq!((offer.len(), distinct.len()), (3, 3));
        assert!(run.event_back().is_err(), "seen: no way back");
        let other = c.staples().into_iter().find(|x| !offer.contains(x));
        assert!(run.event_card(c, other.unwrap()).is_err());
        run.event_card(c, offer[1]).unwrap();
        assert!(run.deck(c).contains(&offer[1]));
        run.leave_event(c).unwrap();
        seen.extend(offer);
    }
    assert_eq!(seen.len(), 7);
}

#[test]
fn the_blade_a_power_a_relic() {
    let c = test_content();
    let mut run = at_event(c, "forgotten_blade", 1);
    let blade = c.cards.id("rust_eaten_blade");
    assert_eq!(gains(c, &mut run, 0), [Gain::Card(blade)]);
    let mut run = at_event(c, "old_passage", 1);
    run.unlockable = vec!["requiem".to_owned()];
    let got = gains(c, &mut run, 0);
    let [Gain::Power(id)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(run.powers, ["overture", id.as_str()]);
    assert!(
        gain_text(c.language(Lang::En), c, &run.archetype, &got[0])
            .starts_with("You unlock the power ")
    );
    let mut run = at_event(c, "verdant_spring", 1);
    let got = gains(c, &mut run, 1);
    assert_eq!(got, [Gain::Relic(run.relics.last().cloned())]);
    assert!(c.relics.iter().any(|r| Some(&r.id) == run.relics.last()));
}

#[test]
fn what_an_event_gave_is_in_the_next_fight() {
    let c = test_content();
    let mut run = at_event(c, "old_passage", 1);
    run.unlockable = vec!["requiem".to_owned()];
    run.choose_event(c, 0).unwrap();
    assert_eq!(state(&run).gains, [Gain::Power("requiem".to_owned())]);
    run.leave_event(c).unwrap();
    let powers = run.powers.clone();
    run.equip(c, &powers).unwrap();
    run.path.clear();
    run.cards.push("rust_eaten_blade".into());
    run.relics.push("travelers_flask".into());
    let fight = next_fight(c, &mut run);
    let g = run.enter(c, fight, false).unwrap();
    assert_eq!(g.powers.len(), 2);
    assert!(g.relics.iter().any(|r| r.id == "travelers_flask"));
}

#[test]
fn with_no_power_left_the_passage_gives_a_card_reward() {
    let c = test_content();
    let mut run = at_event(c, "old_passage", 1);
    run.unlockable = vec!["requiem".to_owned()];
    run.unlock_power(c).unwrap();
    let owned = run.powers.clone();
    run.choose_event(c, 0).unwrap();
    assert_eq!(state(&run).gains, [Gain::CardReward]);
    assert_eq!(state(&run).step, EventStep::Done);
    let mut again = run.clone();
    run.leave_event(c).unwrap();
    let RunState::Reward(offer) = run.state.clone() else {
        panic!("no reward: {:?}", run.state);
    };
    assert_eq!(offer.len(), c.rules.reward.offered);
    again.leave_event(c).unwrap();
    assert_eq!(again.state, run.state, "same seed, same offer");
    let cards = run.cards.len();
    run.take(c, &[0, 1]).unwrap();
    assert_eq!(run.cards.len(), cards + 2);
    assert_eq!(
        (run.state.clone(), run.powers.clone()),
        (RunState::Map, owned)
    );
}
