//! An event of several pages: turning them, rolls, taking back, endings.

use super::outcomes::{at_event, state};
use super::*;
use crate::content::{Branch, EventChoice, EventDef, EventOutcome, EventPage, Odds};
use crate::run::{Gain, Risk};

fn choice(outcomes: Vec<EventOutcome>, then: Option<&str>) -> EventChoice {
    EventChoice {
        outcomes,
        then: then.map(str::to_owned),
        odds: None,
    }
}

fn page(id: &str, choices: Vec<EventChoice>) -> EventPage {
    EventPage {
        id: id.to_owned(),
        choices,
    }
}

/// First page: go down, or remove a card and go down. `deep`: roll (100 life or -100, each with its ending), or remove.
fn with_well() -> Content {
    let mut c = test_content().clone();
    let side = |life, end: &str| Branch {
        outcomes: vec![EventOutcome::Life(life)],
        then: Some(end.to_owned()),
    };
    let roll = EventChoice {
        odds: Some(Odds {
            percent: 50,
            good: side(100, "up"),
            bad: side(-100, "down"),
        }),
        ..EventChoice::default()
    };
    c.events.push(EventDef {
        id: "test_well".to_owned(),
        choices: vec![
            choice(vec![EventOutcome::Life(-300)], Some("deep")),
            choice(vec![EventOutcome::RemoveCard], Some("deep")),
        ],
        pages: vec![
            page(
                "deep",
                vec![roll, choice(vec![EventOutcome::RemoveCard], None)],
            ),
            page("up", vec![]),
            page("down", vec![]),
        ],
    });
    c
}

#[test]
fn a_choice_opens_a_page_and_a_roll_ends_on_its_own_text() {
    let c = with_well();
    let mut seen = std::collections::BTreeSet::new();
    for seed in 0..20 {
        let play = || {
            let mut run = at_event(&c, "test_well", seed);
            run.start_life = 5000;
            run.choose_event(&c, 0).unwrap();
            assert_eq!(state(&run).step, EventStep::Choose);
            assert_eq!(state(&run).page.as_deref(), Some("deep"));
            run.choose_event(&c, 0).unwrap();
            assert_eq!(state(&run).step, EventStep::Done);
            run
        };
        let run = play();
        let e = state(&run);
        let up = e.page.as_deref() == Some("up");
        let rolled = if up { 100 } else { -100 };
        assert_eq!(e.gains, [Gain::Life(-300), Gain::Life(rolled)]);
        assert_eq!(run.start_life, 4700 + rolled);
        // The same run rolls the same.
        assert_eq!(state(&play()), e);
        seen.insert(up);
    }
    assert_eq!(seen.len(), 2, "both sides of the roll happen");
}

#[test]
fn a_question_is_answered_before_the_page_turns_and_can_be_taken_back_on_its_page() {
    let c = with_well();
    let mut run = at_event(&c, "test_well", 1);
    run.choose_event(&c, 1).unwrap();
    assert_eq!(state(&run).step, EventStep::Remove);
    run.event_back().unwrap();
    assert_eq!(state(&run).page, None);
    run.choose_event(&c, 1).unwrap();
    let card = run.removable(&c)[0];
    run.event_card(&c, card).unwrap();
    assert_eq!(state(&run).step, EventStep::Choose);
    // What the first page took doesn't stop taking back a choice of the second.
    run.choose_event(&c, 1).unwrap();
    run.event_back().unwrap();
    assert_eq!(state(&run).page.as_deref(), Some("deep"));
    run.choose_event(&c, 1).unwrap();
    let card = run.removable(&c)[0];
    run.event_card(&c, card).unwrap();
    assert_eq!(state(&run).step, EventStep::Done);
    run.leave_event(&c).unwrap();
}

#[test]
fn a_roll_is_never_taken_back() {
    let mut c = with_well();
    let ask = Branch {
        outcomes: vec![EventOutcome::RemoveCard],
        then: None,
    };
    c.events.last_mut().unwrap().choices[0] = EventChoice {
        odds: Some(Odds {
            percent: 50,
            good: ask.clone(),
            bad: ask,
        }),
        ..EventChoice::default()
    };
    let mut run = at_event(&c, "test_well", 1);
    run.choose_event(&c, 0).unwrap();
    assert_eq!(state(&run).step, EventStep::Remove);
    assert!(!run.event_can_go_back());
    assert!(run.event_back().is_err());
}

#[test]
fn a_roll_that_can_take_the_last_life_is_a_risk_the_bots_refuse() {
    let c = with_well();
    let mut run = at_event(&c, "test_well", 1);
    run.start_life = 400;
    let risk = |run: &Run, i: usize| run.choice_risk(&c, &run.event_choices(&c)[i]);
    assert_eq!(risk(&run, 0), Risk::None);
    run.choose_event(&c, 0).unwrap();
    assert_eq!(run.start_life, 100);
    assert_eq!(risk(&run, 0), Risk::May);
    assert_eq!(run.safe_event_choices(&c), [1]);
}
