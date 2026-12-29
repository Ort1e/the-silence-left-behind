//! The console: its commands, and a cheated run that leaves no trace.

use super::collection::to_fight;
use super::*;
use crate::session::ConsoleEffect;
use crate::text::Console;
use duel_core::run::RunState;
use duel_core::test_support::test_content;

fn run_session() -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "7".into();
    s.start_run();
    s
}

/// Types a line and runs it (the fight on screen is not over).
fn type_line(s: &mut Session, line: &str) -> ConsoleEffect {
    line.chars().for_each(|c| s.console_type(c));
    s.console_submit(false)
}

fn last(s: &Session) -> String {
    s.console.said.last().cloned().unwrap_or_default()
}

/// A card the player hasn't seen and no starter deck holds.
fn unseen_card(s: &Session) -> String {
    let cards = s.content.cards.cards.iter();
    let mut id = cards.filter(|d| !d.draft).map(|d| d.id.clone());
    id.find(|id| !s.seen(id)).expect("an unseen card")
}

#[test]
fn help_lists_the_commands_and_an_unknown_one_is_told() {
    let mut s = run_session();
    type_line(&mut s, "help");
    assert_eq!(last(&s), s.say(Console::Commands));
    type_line(&mut s, "dance");
    assert_eq!(
        last(&s),
        s.say(Console::Unknown {
            name: "dance".into()
        })
    );
    assert!(s.console.input.is_empty(), "the line is taken");
    assert!(!s.flow.run().expect("run").cheated, "words change nothing");
}

#[test]
fn win_wins_the_fight_and_marks_the_run() {
    let mut s = run_session();
    assert_eq!(
        type_line(&mut s, "win"),
        ConsoleEffect::Nothing,
        "no fight yet"
    );
    assert_eq!(last(&s), s.say(Console::NoFight));
    assert!(!s.flow.run().expect("run").cheated);
    to_fight(&mut s);
    assert_eq!(type_line(&mut s, "win 300"), ConsoleEffect::Won);
    assert_eq!(s.screen, Screen::Reward);
    assert!(s.flow.run().expect("run").cheated);
    assert!(s.console.said.contains(&s.say(Console::Cheated)));
}

#[test]
fn win_does_nothing_once_the_fight_is_over() {
    let mut s = run_session();
    to_fight(&mut s);
    "win".chars().for_each(|c| s.console_type(c));
    assert_eq!(s.console_submit(true), ConsoleEffect::Nothing);
    assert_eq!(s.screen, Screen::Fight);
    assert!(!s.flow.run().expect("run").cheated);
}

#[test]
fn give_adds_a_known_card_and_only_that() {
    let mut s = run_session();
    let id = unseen_card(&s);
    type_line(&mut s, "give");
    assert_eq!(last(&s), s.say(Console::GiveWhich));
    type_line(&mut s, "give nothing_like_it");
    assert_eq!(
        last(&s),
        s.say(Console::NoCard {
            id: "nothing_like_it".into()
        })
    );
    assert!(
        !s.flow.run().expect("run").cheated,
        "a refusal marks nothing"
    );
    type_line(&mut s, &format!("give {id}"));
    let run = s.flow.run().expect("run");
    assert!(run.cheated && run.cards.contains(&id));
    assert!(!s.seen(&id), "a given card isn't a card seen");
}

#[test]
fn run_commands_need_a_run() {
    let mut s = Session::new(test_content().clone(), None);
    type_line(&mut s, "give anything");
    assert_eq!(last(&s), s.say(Console::NoRun));
    type_line(&mut s, "win");
    assert_eq!(last(&s), s.say(Console::NoRun));
}

#[test]
fn unlock_and_fight_work_from_a_run() {
    let mut s = run_session();
    let id = unseen_card(&s);
    type_line(&mut s, "unlock");
    assert!(s.seen(&id));
    assert!(!s.flow.run().expect("run").cheated, "the save, not the run");
    assert_eq!(type_line(&mut s, "fight"), ConsoleEffect::Left);
    assert_eq!(s.screen, Screen::Setup);
    assert!(s.flow.run().is_none());
}

/// A won run reveals and unlocks: not a cheated one.
#[test]
fn a_cheated_run_unlocks_and_reveals_nothing() {
    let end = |cheated: bool| {
        let mut s = run_session();
        let run = s.flow.run_mut().expect("run");
        run.state = RunState::Won;
        run.cheated = cheated;
        s.end_run();
        (!s.flow.unlocked().is_empty(), !s.flow.revealed().is_empty())
    };
    assert!(
        end(false).0 || end(false).1,
        "an honest win gives something"
    );
    assert_eq!(end(true), (false, false));
}
