//! Every "Show me" played to its end, by clicks.

use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use crate::tests::kit::{go, screen};
use crate::tests::{app, fight, test_content};
use presenter::Screen;

/// Every "Show me" can be played to its end by the moves it asks for, the enemy's turns in between, with the buttons
/// those moves need on screen.
#[test]
fn every_show_me_can_be_finished() {
    show_mes(true);
}

/// The same with the animations: the clicks wait for what is shown, the enemy's turn runs with the clock.
#[test]
fn every_show_me_can_be_finished_with_the_animations() {
    show_mes(false);
}

fn show_mes(instant: bool) {
    let fight0 = Fight::open(test_content().clone(), true);
    let mut app = app(if instant { fight0.instant() } else { fight0 });
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help.sections.len();
    let mut stuck: Vec<String> = Vec::new();
    let mut played = 0;
    for section in 0..sections {
        go(&mut app, Go::Nav(NavGo::GuideSection(section)));
        let lines = fight(&mut app)
            .session
            .guide_shown()
            .map_or(0, |s| s.lines.len());
        let shown: Vec<usize> = (0..lines)
            .filter(|&l| fight(&mut app).session.can_show_line(l))
            .collect();
        for line in shown {
            go(&mut app, Go::Nav(NavGo::ShowMe(line)));
            played += 1;
            let why = play_demo(&mut fight(&mut app), instant);
            if let Some(why) = why {
                stuck.push(format!("section {section} line {line}: {why}"));
            }
            go(&mut app, Go::Watch(crate::target::Watch::Stop));
            assert_eq!(screen(&mut app), Screen::Guide);
        }
    }
    assert!(played > 10, "only {played} demos");
    assert!(stuck.is_empty(), "stuck demos:\n{}", stuck.join("\n"));
}

/// Plays the demonstration on screen through; why it stopped short, if it did. Not `instant`: the clock runs, and
/// a click made while something is shown is refused (the move is tried again later).
fn play_demo(f: &mut Fight, instant: bool) -> Option<String> {
    use crate::state::Step;
    use duel_core::PlayerAction;
    let mut now = 0.0;
    let mut idle = 0;
    for _ in 0..2000 {
        now += 0.05;
        if !instant {
            f.tick(now);
        }
        let waiting = !instant && f.playback.playing();
        if let Some(i) = f.session.demo_move().filter(|_| !waiting) {
            let wanted = f.game().and_then(|g| g.legal_actions().into_iter().nth(i));
            if wanted == Some(PlayerAction::EndTurn) && !f.answers(Target::EndTurn) {
                idle += 1;
            } else if click_move(f, i).is_none() {
                idle = 0;
            } else {
                idle += 1;
            }
        } else if f.session.bout.busy() && instant {
            f.play(Step::Enemy);
        } else if f.session.demo_move().is_none() && !f.session.bout.busy() && !waiting {
            if f.session.demo_done() {
                return answer_open_window(f);
            }
            return Some(format!(
                "waits for a move that is not legal: {:?}",
                f.session.demo_hint()
            ));
        } else {
            idle += 1;
        }
        if idle > 200 {
            let hint = f.session.demo_hint();
            return Some(format!(
                "no progress: {hint:?}, busy {}",
                f.session.bout.busy()
            ));
        }
    }
    Some("no end after 2000 ticks".into())
}

/// Makes the move at `index` of `legal_actions()` with clicks, as the player does: its card, the verb if asked, the
/// choices, then Confirm. Why it could not, if it could not.
pub(in crate::tests) fn click_move(f: &mut Fight, index: usize) -> Option<String> {
    let (intent, wanted) = {
        let g = f.game()?;
        let a = g.legal_actions().into_iter().nth(index)?;
        (presenter::Intent::of(g, &a), a)
    };
    let before = f.game().map(|g| g.log().len());
    let moved = |f: &Fight| {
        let g = f.game();
        f.session.demo_move() != Some(index) || g.map(|g| g.log().len()) != before
    };
    let first = crate::tests::targets(f, intent.source);
    let Some(first) = first.first() else {
        return Some(format!(
            "{wanted:?}: its source {:?} is not on screen",
            intent.source
        ));
    };
    f.click(*first);
    if !moved(f) && !f.verb_buttons().is_empty() {
        f.click(Target::Verb(intent.verb));
    }
    for p in &intent.picks {
        if moved(f) {
            break;
        }
        match crate::tests::targets(f, *p).first() {
            Some(t) => f.click(*t),
            None => return Some(format!("{wanted:?}: choice {p:?} is not on screen")),
        }
    }
    if !moved(f) {
        f.click(Target::Confirm);
    }
    (!moved(f)).then(|| format!("{wanted:?} did not go through by clicks"))
}

/// A demonstration may end with a response window open: the player can still answer it, and the demonstration lets it.
fn answer_open_window(f: &mut Fight) -> Option<String> {
    use duel_core::PlayerAction;
    f.game()?.window()?;
    let pass = f
        .game()?
        .legal_actions()
        .iter()
        .position(|a| *a == PlayerAction::Pass)?;
    click_move(f, pass).or_else(|| {
        f.game()?
            .window()
            .map(|_| "the window stays open after Pass".into())
    })
}
