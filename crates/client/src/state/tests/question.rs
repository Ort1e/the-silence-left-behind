//! What the bar and the marks say while the game waits for the player.

use super::{each_decision, state};
use crate::state::*;
use crate::target::Pile;
use crate::target::{Go, Key, NavGo};
use presenter::Item;
use presenter::Selection;
use presenter::Verb;
use presenter::intent::Button;

fn labels(f: &Fight) -> Vec<String> {
    f.prompt().buttons.into_iter().map(|(s, _)| s).collect()
}

/// In a window each card that can answer has a mark, and the first ones a button; passing is last.
#[test]
fn a_window_shows_its_answers() {
    let (mut windows, mut graves) = (0, 0);
    each_decision(|f| {
        let g = f.game().expect("a fight");
        // An effect of the answer may ask first: its question is the one in the bar.
        if g.window().is_none() || g.prompt().is_some() {
            assert!(!f.responding() && f.answers_now().is_empty());
            if let Some(t) = g.prompt_text(&f.session.content, f.session.lang()) {
                assert_eq!(f.prompt().text, t);
            }
            return;
        }
        windows += 1;
        let answers = f.answers_now();
        assert!(f.responding() && !f.choosing() && !answers.is_empty());
        let p = f.prompt();
        assert!(p.tone == Tone::Answer && p.detail.contains("let it happen"));
        // The `?` closes the bar.
        let help = Target::Screen(Go::Nav(NavGo::GuideAt("answering")));
        assert_eq!(p.buttons.last().map(|b| b.1), Some(help), "{p:?}");
        let pass = &p.buttons[p.buttons.len() - 2];
        assert!(
            pass.0.starts_with("Let it") && pass.1 == Target::Answer(Button::Pass),
            "{p:?}"
        );
        // More answers than buttons: the rest are played from their card.
        let shown = &p.buttons[..p.buttons.len() - 2];
        let used: Vec<Target> = shown.iter().map(|b| b.1).collect();
        for (i, b) in answers.iter().zip(&used) {
            assert_eq!(*b, Target::Respond(*i));
            assert!(f.card_at(*b).is_some(), "{i:?}: nothing to read");
        }
        if answers.iter().any(|i| matches!(i, Item::Graveyard(_))) {
            assert!(f.pile_glows(Pile::Graveyard));
            graves += 1;
        }
        assert!(!f.pile_glows(Pile::Deck));
    });
    assert!(windows > 5 && graves > 0, "{windows} {graves}");
}

/// An answer button plays its card, or waits for a target and says so; Cancel is back in the window.
#[test]
fn an_answer_button_plays_or_waits() {
    let (mut played, mut waited) = (0, 0);
    each_decision(|f| {
        let Some(&item) = f.answers_now().first() else {
            return;
        };
        let (before, asked) = (state(f), labels(f));
        f.click(Target::Respond(item));
        if f.picking.held().is_none() {
            assert!(state(f) != before, "{item:?} did nothing");
            played += 1;
            return;
        }
        let p = f.prompt();
        assert!(f.choosing() && p.tone == Tone::Choose, "{p:?}");
        assert!(p.text.contains("choose"), "{p:?}");
        f.click(Target::Cancel);
        assert!(f.responding() && labels(f) == asked && state(f) == before);
        waited += 1;
    });
    assert!(played > 2 && waited > 2, "{played} {waited}");
}

/// Enter and Space never let the enemy's move happen.
#[test]
fn keys_do_not_pass() {
    let mut windows = 0;
    each_decision(|f| {
        if !f.responding() {
            return;
        }
        let before = state(f);
        for k in [Key::Enter, Key::Skip] {
            f.key(k);
        }
        assert!(f.responding() && state(f) == before);
        windows += 1;
    });
    assert!(windows > 5, "{windows}");
}

/// A held card that needs a target is named in the bar, with its targets marked.
#[test]
fn a_held_card_asks_for_its_target() {
    let (mut attacks, mut others) = (0, 0);
    each_decision(|f| {
        let sources = f.picking.selection().map_or(vec![], Selection::sources);
        for item in sources {
            for t in super::targets(f, item) {
                if !f.glows(t) {
                    continue;
                }
                // A drag takes the card without asking.
                f.drag_start(t);
                f.drag_move(DRAG_START + 1.0);
                let asked = f.game().is_some_and(|g| g.prompt().is_some());
                if f.choosing() && f.picking.held().is_some() && !asked {
                    let p = f.prompt();
                    assert!(p.tone == Tone::Choose, "{p:?}");
                    let verbs = f.picking.selection().map_or(vec![], Selection::verbs);
                    // Several verbs left: the place it is dropped on says which.
                    let asks = match verbs.len() {
                        1 => p.text.contains("choose"),
                        _ => p.text == "Choose what to do.",
                    };
                    assert!(asks, "{verbs:?} {p:?}");
                    match verbs.as_slice() {
                        [Verb::Attack] => attacks += 1,
                        _ => others += 1,
                    }
                }
                f.cancel();
                f.drag_end();
            }
        }
    });
    assert!(attacks > 20 && others > 20, "{attacks} {others}");
}

/// An enemy effect you choose (Scorch): one button per option, named; the first one answers it.
#[test]
fn a_choice_has_a_button_per_option() {
    let mut asked = 0;
    each_decision(|f| {
        let g = f.game().expect("a fight");
        let Some(duel_core::Prompt::Choice { options, .. }) = &g.prompt() else {
            return;
        };
        asked += 1;
        let n = options.len();
        let p = f.prompt();
        assert!(p.tone == Tone::Choose, "{p:?}");
        let choices: Vec<_> = (p.buttons.iter())
            .filter(|b| matches!(b.1, Target::Answer(Button::Choice(_))))
            .collect();
        assert_eq!(choices.len(), n, "{p:?}");
        assert!(choices.iter().any(|b| b.0.contains("damage")), "{p:?}");
        f.click(choices[0].1);
        let g = f.game().expect("a fight");
        assert!(!matches!(
            g.prompt(),
            Some(duel_core::Prompt::Choice { .. })
        ));
    });
    assert!(asked > 0, "no Scorch asked in the fights");
}
