//! What the question bar says: from the events, in both languages, without the hidden cards.

use super::*;
use crate::text::Told;
use crate::view::EventView;
use duel_core::Lang;

/// Calls `check` after every update of bot fights against every enemy.
fn fights(mut check: impl FnMut(&Session, &[EventView])) {
    let c = test_content();
    for enemy in c.enemies.iter().map(|e| &e.id) {
        for seed in 0..4 {
            let archetype = Some("dirgewrought".into());
            let setup = Setup::default();
            let mut s = Session::start(
                test_content().clone(),
                seed,
                archetype,
                Some(enemy.clone()),
                setup,
            );
            while let Some(g) = &s.bout.game()
                && g.outcome().is_none()
            {
                if g.busy() {
                    s.next();
                } else {
                    s.apply(duel_core::bot::pick(g));
                }
                let events = s.bout.take_events();
                check(&s, &events);
            }
        }
    }
}

#[test]
fn a_set_enemy_card_is_not_named() {
    let mut set = 0;
    fights(|s, events| {
        let g = s.bout.game().expect("a fight");
        for e in events {
            if let EventView::Moved { card: None, to, .. } = e {
                match told(g, e) {
                    None => {}
                    Some(Told::SetsCard { who } | Told::SetsMonster { who }) => {
                        assert_eq!(who, to.who);
                        set += 1;
                    }
                    Some(t) => panic!("{t:?} is told of a hidden card"),
                }
            }
        }
    });
    assert!(set > 0);
}

/// The questions of the fight too.
#[test]
fn every_question_is_asked_in_both_languages() {
    let mut asked = 0;
    fights(|s, _| {
        let g = s.bout.game().expect("a fight");
        let questions = [
            (
                g.window_text(&s.content, Lang::En),
                g.window_text(&s.content, Lang::Fr),
            ),
            (
                g.prompt_text(&s.content, Lang::En),
                g.prompt_text(&s.content, Lang::Fr),
            ),
        ];
        for (en, fr) in questions {
            assert_eq!(en.is_some(), fr.is_some());
            if let (Some(en), Some(fr)) = (en, fr) {
                assert!(!fr.is_empty() && en != fr, "{en}");
                asked += 1;
            }
        }
    });
    assert!(asked > 0);
}

/// The log stays English whatever the language; the bar follows it.
#[test]
fn the_bar_follows_the_language_and_the_log_does_not() {
    let mut lines = 0;
    let mut turns = 0;
    let c = test_content();
    let start = || {
        let enemy = Some("ringborn".into());
        Session::start(
            c.clone(),
            3,
            Some("dirgewrought".into()),
            enemy,
            Setup::default(),
        )
    };
    let (mut en, mut fr) = (start(), start());
    fr.switch_language();
    assert_eq!((en.lang(), fr.lang()), (Lang::En, Lang::Fr));
    while let Some(g) = &en.bout.game()
        && g.outcome().is_none()
    {
        if g.busy() {
            en.next();
            fr.next();
        } else {
            let i = duel_core::bot::pick(g);
            en.apply(i);
            fr.apply(i);
        }
        let log = |s: &Session| s.bout.game().map(|g| g.log().to_vec());
        assert_eq!(log(&en), log(&fr));
        turns += usize::from(!en.turn_start_lines().is_empty());
        let said =
            |s: &Session| [s.step_lines(), s.response_lines(), s.turn_start_lines()].concat();
        let (a, b) = (said(&en), said(&fr));
        assert_eq!(a.len(), b.len());
        for (a, b) in a.iter().zip(&b) {
            assert!(!a.is_empty() && !b.is_empty() && a != b, "{a}");
            lines += 1;
        }
    }
    assert!(lines > 0 && turns > 0, "{lines} lines, {turns} turn starts");
}
