//! Flavor texts: shown, hidden, revealed.

use super::*;
use crate::save::tests::Folder;
use duel_core::Lang;

const HIDDEN: &str = "<hidden>";

fn flavor(s: &Session, id: &str) -> Option<String> {
    s.flavor(s.content.cards.id(id))
}

/// The starter deck's lines are read from the start, its Vestiges included; the others of the Doctrine aren't.
#[test]
fn only_the_starter_is_read_from_the_start() {
    let s = Session::new(test_content().clone(), None);
    let mut shown: Vec<&str> = Vec::new();
    let mut hidden = 0;
    for (i, d) in s.content.cards.cards.iter().enumerate() {
        let written = s.content.card_flavor(Lang::En, i);
        match s.flavor(i) {
            Some(text) if text == HIDDEN => hidden += 1,
            Some(text) => {
                assert_eq!(Some(text), written.map(|f| format!("\"{f}\"")));
                shown.push(&d.id);
            }
            None => assert!(written.is_none()),
        }
    }
    shown.sort_unstable();
    let cards =
        (s.content.archetypes.iter()).flat_map(|a| a.starter.main.iter().chain(&a.starter.extra));
    let mut wanted: Vec<&str> = cards.map(|(id, _)| id.as_str()).collect();
    wanted.sort_unstable();
    wanted.dedup();
    assert_eq!(shown, wanted);
    assert!(hidden > 10);
}

#[test]
fn a_revealed_text_is_read() {
    let mut s = Session::new(test_content().clone(), None);
    assert_eq!(flavor(&s, "lyre_wraith").as_deref(), Some(HIDDEN));
    let revealed = &mut s.keeper.save.progress.revealed;
    revealed.insert("lyre_wraith".to_owned());
    let text = flavor(&s, "lyre_wraith").expect("a text");
    assert!(text.starts_with('"') && text.len() > 10);
}

/// Wins whole runs against cards that all have a text.
#[test]
fn a_won_run_reveals_once() {
    let dir = Folder::new("reveal");
    let mut c = test_content().clone();
    c.set_flavors(|d| format!("About {}.", d.id));
    let told = c.rules.flavor.class_reveals;
    let per_run = c.rules.flavor.boss_reveals + told;
    for runs in 1..=2 {
        let mut s = Session::new(c.clone(), None);
        s.keep_in(dir.store());
        let seed = 19 + runs;
        s.setup.seed = seed.to_string();
        s.start_run();
        while s.screen != Screen::RunOver {
            match s.screen {
                Screen::Map => {
                    let node = s.flow.run().expect("a run").choices()[0];
                    s.pick_node(node);
                }
                Screen::Fight => {
                    // Some of the enemy's cards are seen first.
                    for _ in 0..30 {
                        s.next();
                        let g = s.bout.game().expect("a fight");
                        let end = g.legal_actions();
                        let i = end.iter().position(|a| *a == PlayerAction::EndTurn);
                        if let Some(i) = i.filter(|_| !g.busy() && g.outcome().is_none()) {
                            s.apply(i);
                        }
                        if s.bout.game().is_some_and(|g| g.turn() > 2) {
                            break;
                        }
                    }
                    s.win_fight(i32::MAX);
                }
                Screen::Reward => s.take_rewards(),
                Screen::Chest => s.leave_chest(),
                Screen::Shop => s.leave_shop(),
                Screen::Rest => play_rest(&mut s),
                Screen::Event => play_event(&mut s),
                Screen::Gear => s.take_gear(),
                Screen::Upgrade => {
                    s.flow.pick_upgrade(0);
                    s.take_upgrade();
                }
                other => panic!("{other:?}"),
            }
            assert!(s.error.is_none(), "{:?}", s.error);
        }
        assert_eq!(s.flow.revealed().len(), per_run);
        for (i, &card) in s.flow.revealed().iter().enumerate() {
            assert!(s.flavor(card).is_some_and(|t| t.starts_with("\"About")));
            assert!(s.seen(&s.content.cards.get(card).id), "in the collection");
            let source = &s.content.card_source[&card];
            // The class's story first, then what was met.
            assert_eq!(source.starts_with("archetypes/"), i < told, "{source}");
        }
        let mut again = Session::new(c.clone(), None);
        again.keep_in(dir.store());
        let save = &again.keeper.save;
        assert_eq!(save.progress.revealed.len(), per_run * runs);
        assert!(save.run.is_none());
        s.open_menu();
        assert!(s.flow.revealed().is_empty());
    }
}

#[test]
fn a_lost_run_reveals_nothing() {
    let mut c = test_content().clone();
    c.set_flavors(|_| "A text.".into());
    let met = c.cards_from("enemies/thornledger");
    let mut s = Session::new(c, None);
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    let ids = met.iter().map(|&m| s.content.cards.get(m).id.clone());
    run.met.extend(ids);
    let known = std::collections::BTreeSet::new();
    assert!(
        !run.reveal(&s.content, &known).is_empty(),
        "a won one would"
    );
    run.state = duel_core::RunState::Lost;
    s.show_run();
    assert_eq!(s.screen, Screen::RunOver);
    assert!(s.flow.revealed().is_empty() && s.keeper.save.progress.revealed.is_empty());
}
