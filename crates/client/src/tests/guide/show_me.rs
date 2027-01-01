//! "Show me": the scenario it places, the moves it takes and refuses.

use super::click_move;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use crate::tests::kit::{go, screen, targets};
use crate::tests::{app, fight, test_content};
use bevy::prelude::App;
use presenter::nav::Sheet;
use presenter::{BookLocation, Screen};

/// From the menu, the first "Show me" of the help's battle section.
fn show_battle(app: &mut App) {
    go(app, Go::Nav(NavGo::Guide));
    let section = fight(app)
        .session
        .content
        .help
        .sections
        .iter()
        .position(|s| s.id == "battle")
        .expect("a battle section");
    crate::tests::kit::section(app, section);
    let line = (0..30)
        .find(|&i| fight(app).session.can_show_line(i))
        .expect("a line to show");
    go(app, Go::Nav(NavGo::ShowMe(line)));
}

/// "Show me" places the line's scenario on the fight screen; the player makes its moves, no other, and goes back.
#[test]
fn show_me_plays_the_scenario_and_comes_back() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    show_battle(&mut app);
    assert_eq!(screen(&mut app), Screen::Fight);
    assert!(fight(&mut app).session.demoing());
    // The fight's buttons stay, with the one that leaves it among them.
    app.update();
    app.update();
    assert!(crate::tests::kit::drawn(
        &mut app,
        Go::Watch(crate::target::Watch::Stop)
    ));
    assert!(
        targets(&mut app).contains(&Target::EndTurn),
        "End turn is there"
    );
    // Only the move shown is taken: another is refused, with the hint still there.
    let turn = fight(&mut app).game().map(|g| g.turn());
    fight(&mut app).click(Target::EndTurn);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    assert!(fight(&mut app).session.demo_hint().is_some());
    while let Some(i) = fight(&mut app).session.demo_move() {
        fight(&mut app).session.apply(i);
    }
    // Then two moves of their own, no more.
    let s = &mut fight(&mut app).session;
    assert!(s.demo_done() && !s.demo_locked());
    let mut taken = 0;
    for _ in 0..6 {
        let asked = s
            .bout
            .game()
            .is_some_and(|g| g.window().is_some() || g.prompt().is_some());
        if asked || s.bout.busy() {
            break;
        }
        s.apply(0);
        if s.demo_locked() {
            break;
        }
        taken += 1;
    }
    assert!(taken <= 2, "{taken} free moves");
    go(&mut app, Go::Watch(crate::target::Watch::Stop));
    assert!(fight(&mut app).session.nav.has(Sheet::Guide));
    let s = &fight(&mut app).session;
    let battle = s
        .content
        .help
        .sections
        .iter()
        .position(|s| s.id == "battle");
    let back = battle.map(BookLocation::Page);
    assert_eq!(Some(s.pages.guide_location()), back, "on its section");
    assert!(!fight(&mut app).session.demoing());
    app.update();
    assert!(!crate::tests::kit::drawn(
        &mut app,
        Go::Watch(crate::target::Watch::Stop)
    ));
}

/// In a demo of a rule that forbids a move, clicking a card that can do nothing says it is not allowed, with the rule.
#[test]
fn a_forbidden_try_is_refused_aloud() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help.sections.len();
    let mut refused = 0;
    for section in 0..sections {
        crate::tests::kit::section(&mut app, section);
        let lines = fight(&mut app)
            .session
            .guide_shown()
            .map_or(0, |s| s.lines.len());
        for line in 0..lines {
            if !fight(&mut app).session.can_show_line(line) {
                continue;
            }
            go(&mut app, Go::Nav(NavGo::ShowMe(line)));
            while let Some(i) = fight(&mut app).session.demo_move() {
                fight(&mut app).session.apply(i);
                while fight(&mut app).session.bout.busy() {
                    fight(&mut app).play(crate::state::Step::Enemy);
                }
            }
            let f = &mut fight(&mut app);
            let tries = f.session.demo_hint().is_some_and(|h| h.contains("forbids"));
            let open = f
                .game()
                .is_some_and(|g| g.window().is_none() && g.prompt().is_none());
            if tries && open {
                for h in 0..8 {
                    f.click(Target::Hand(h));
                    if f.session
                        .error
                        .as_deref()
                        .is_some_and(|e| e.starts_with("Not allowed:"))
                    {
                        refused += 1;
                        break;
                    }
                }
            }
            go(&mut app, Go::Watch(crate::target::Watch::Stop));
        }
    }
    assert!(refused > 0, "no forbidden try was refused aloud");
}

/// A "Show me" button only where there is a move to make, and not a long one.
#[test]
fn every_show_me_has_a_short_move_list() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let mut long: Vec<String> = Vec::new();
    let sections = fight(&mut app).session.content.help.sections.len();
    for section in 0..sections {
        crate::tests::kit::section(&mut app, section);
        let shown = fight(&mut app).session.guide_shown().unwrap();
        for line in shown
            .lines
            .iter()
            .filter(|l| fight(&mut app).session.can_show(&l.rule))
        {
            let moves = duel_core::scenario::find(&line.rule).map_or(0, |s| {
                s.steps
                    .iter()
                    .filter(|s| matches!(s, duel_core::scenario::ScenarioStep::Do(_)))
                    .count()
            });
            if !(1..=4).contains(&moves) {
                long.push(format!("{}: {moves} moves", line.rule));
            }
        }
    }
    assert!(long.is_empty(), "{}", long.join("\n"));
}

/// The move the player makes in a "Show me" is animated like any other: what it did waits to be shown.
#[test]
fn a_show_me_move_is_animated() {
    let mut app = app(Fight::open(test_content().clone(), true));
    show_battle(&mut app);
    let f = &mut fight(&mut app);
    let mut now = 0.0;
    for _ in 0..200 {
        now += 0.05;
        f.tick(now);
    }
    assert!(!f.playback.playing(), "the board is placed, nothing shown");
    let i = f.session.demo_move().expect("a first move");
    assert_eq!(click_move(f, i), None);
    assert!(f.playback.playing(), "the move is shown with its animation");
}
