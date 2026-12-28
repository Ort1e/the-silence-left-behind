//! The event screen: every event laid out, a crowded one, a refused choice, a roll's moment and its skip.

use super::kit::{faults, go, key, unreached};
use super::pad::{frames, laid_out_in, wait_for_cards};
use super::{app, fight, test_content};
use crate::layout::Layout;
use crate::screens::EventChoiceCard as Choice;
use crate::state::Fight;
use crate::target::{Go, Key, RunGo, Target};
use bevy::prelude::*;
use duel_core::Content;
use duel_core::content::{Branch, EventChoice, EventOutcome, EventPage, Odds};
use duel_core::run::{EventState, RunState};
use presenter::Screen;
use presenter::save::TextSize;

/// The Hollow Well with four choices, as many as a page holds: a cost and a curse, a roll, a price too dear,
/// and a page that goes on.
fn crowded() -> Content {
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
            good: side(vec![EventOutcome::GenericRelic], None),
            bad: side(vec![curse.clone()], Some("end")),
        }),
        ..EventChoice::default()
    };
    let cost = vec![
        EventOutcome::Life(-100),
        curse,
        EventOutcome::Shards(10, 15),
    ];
    let dear = vec![EventOutcome::PayShards(30), EventOutcome::GenericRelic];
    let on = EventChoice {
        then: Some("end".into()),
        ..choice(vec![EventOutcome::NextFight(-15)])
    };
    let well = c.events.iter_mut().find(|e| e.id == "hollow_well");
    let well = well.expect("the well");
    well.choices = vec![choice(cost), rolled, choice(dear), on];
    well.pages = vec![EventPage {
        id: "end".into(),
        choices: Vec::new(),
    }];
    c
}

/// A run at the event `id`, with 600 life and 12 shards.
fn at(mut f: Fight, id: &str) -> Fight {
    f.session.start_run();
    let run = f.session.flow.run_mut().expect("a run");
    (run.start_life, run.shards) = (600, 12);
    run.state = RunState::Event(EventState::open(id));
    f.session.screen = Screen::Event;
    f.touched();
    f
}

fn faults_at(content: Content, id: &str, size: (u32, u32)) -> Vec<String> {
    let mut f = Fight::open(content, true).instant();
    f.session.switch_language();
    f.session.set_text_size(TextSize::Larger);
    let (mut app, _) = laid_out_in(at(f, id), size);
    if size.1 < 520 {
        fight(&mut app).set_layout(Layout::Compact);
    }
    frames(&mut app, 3);
    wait_for_cards(&mut app);
    frames(&mut app, 2);
    let mut out = faults(&mut app);
    out.extend(unreached(&mut app));
    let name = |m| format!("{id} {size:?}: {m}");
    out.into_iter().map(name).collect()
}

#[test]
fn every_event_and_a_crowded_one_fit() {
    let mut bad = Vec::new();
    // French at the largest text is the longest there is.
    for size in [(1920, 1080), (844, 390)] {
        for e in &test_content().events {
            bad.extend(faults_at(test_content().clone(), &e.id, size));
        }
        bad.extend(faults_at(crowded(), "hollow_well", size));
    }
    assert!(bad.is_empty(), "{} faults:\n{}", bad.len(), bad.join("\n"));
}

const fn choose(i: usize) -> Go {
    Go::Run(RunGo::EventChoice(i))
}

#[test]
fn a_refused_choice_does_nothing() {
    let mut app = app(at(Fight::open(crowded(), true).instant(), "hollow_well"));
    assert!(!fight(&mut app).can(choose(2)));
    fight(&mut app).click(Target::Screen(choose(2)));
    frames(&mut app, 1);
    let run = fight(&mut app).session.flow.run().cloned().expect("a run");
    assert_eq!(run.shards, 12);
    assert!(matches!(run.state, RunState::Event(e) if e.gains.is_empty()));
}

/// The app at the crowded well, animations on, its roll just made.
pub(super) fn rolling() -> App {
    let mut f = Fight::open(crowded(), true);
    f.session.set_reduced_motion(false);
    let mut app = app(at(f, "hollow_well"));
    go(&mut app, choose(1));
    assert!(fight(&mut app).playback.roll().is_some());
    app
}

#[test]
fn a_roll_is_shown_then_ends_by_itself_or_with_any_key() {
    let mut app = rolling();
    frames(&mut app, 60);
    assert!(fight(&mut app).playback.roll().is_some(), "still running");
    frames(&mut app, 60);
    assert!(fight(&mut app).playback.roll().is_none(), "over");
    let mut app = rolling();
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).playback.roll().is_none(), "skipped");
    let mut app = rolling();
    fight(&mut app).click(Target::Skip);
    assert!(fight(&mut app).playback.roll().is_none(), "clicked away");
}

#[test]
fn with_reduced_motion_the_result_is_there_at_once() {
    let mut f = Fight::open(crowded(), true);
    f.session.set_reduced_motion(true);
    let mut app = app(at(f, "hollow_well"));
    go(&mut app, choose(1));
    assert!(fight(&mut app).playback.roll().is_none());
}

#[test]
fn at_the_usual_text_size_no_word_of_a_choice_is_shrunk() {
    for size in [(1920, 1080), (844, 390)] {
        for e in &test_content().events {
            let f = Fight::open(test_content().clone(), true).instant();
            let (mut app, _) = laid_out_in(at(f, &e.id), size);
            frames(&mut app, 3);
            wait_for_cards(&mut app);
            frames(&mut app, 2);
            let w = app.world_mut();
            let mut cards = w.query_filtered::<Entity, With<Choice>>();
            let mut children = w.query::<&Children>();
            let mut held: Vec<Entity> = cards.iter(w).collect();
            assert!(!held.is_empty(), "{}", e.id);
            while let Some(part) = held.pop() {
                let shrunk = crate::look::shrink::requested(w, part);
                assert!(shrunk.is_none(), "{} {size:?}: {shrunk:?}", e.id);
                held.extend(children.get(w, part).into_iter().flatten().copied());
            }
        }
    }
}
