//! The start menu: continue, new run, reset, quit.

use super::kit::texts;
use super::kit::{File, drawn, key, screen};
use super::{app, fight, test_content};
use crate::look::confirm_dialog::ConfirmDialog;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OptionGo, OverGo, RunGo, SetupGo};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use presenter::Screen;
use presenter::save::AnalyticsConsent;
use presenter::text::Menu;

#[test]
fn the_menu_starts_and_continues_a_run() {
    let file = File::new("continue");
    let mut app = file.open();
    assert_eq!(screen(&mut app), Screen::Menu);
    assert!(
        !drawn(&mut app, Go::Run(RunGo::ContinueRun))
            && !fight(&mut app).can(Go::Run(RunGo::ContinueRun))
    );
    key(&mut app, Key::Enter);
    assert_eq!(screen(&mut app), Screen::NewRun);
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Menu);
    go(&mut app, Go::Nav(NavGo::NewRun));
    go(&mut app, Go::Nav(NavGo::Back));
    go(&mut app, Go::Nav(NavGo::NewRun));
    for _ in 0..25 {
        fight(&mut app).key(Key::Erase);
    }
    assert!(
        !fight(&mut app).can(Go::Setup(SetupGo::StartRun)),
        "no seed"
    );
    for n in [4, 0] {
        key(&mut app, Key::Digit(n));
    }
    go(&mut app, Go::Setup(SetupGo::Class(0)));
    go(&mut app, Go::Setup(SetupGo::StartRun));
    assert_eq!(screen(&mut app), Screen::Map);
    go(&mut app, Go::Nav(NavGo::Menu));
    go(&mut app, Go::Run(RunGo::ContinueRun));
    assert_eq!(screen(&mut app), Screen::Map);
    // The game is closed and opened again.
    let mut app = file.open();
    assert!(drawn(&mut app, Go::Run(RunGo::ContinueRun)));
    key(&mut app, Key::Enter);
    assert_eq!(screen(&mut app), Screen::Map);
    let seed = fight(&mut app).session.flow.run().map(|r| r.seed);
    assert_eq!(seed, Some(40));
    go(&mut app, Go::Over(OverGo::Abandon));
    go(&mut app, Go::Over(OverGo::AbandonYes));
    assert_eq!(screen(&mut app), Screen::Menu);
    assert!(!drawn(&mut app, Go::Run(RunGo::ContinueRun)));
    assert!(!drawn(&mut file.open(), Go::Run(RunGo::ContinueRun)));
}

/// Abandon asks first: Cancel is focused, Esc cancels, and nothing else answers meanwhile.
#[test]
fn abandon_asks_first() {
    let mut app = run(40);
    go(&mut app, Go::Over(OverGo::Abandon));
    let f = fight(&mut app);
    assert_eq!(f.confirm_dialog(), Some(ConfirmDialog::new(true)));
    assert!(
        drawn(&mut app, Go::Over(OverGo::AbandonNo))
            && drawn(&mut app, Go::Over(OverGo::AbandonYes))
    );
    let f = fight(&mut app);
    assert!(
        f.can(Go::Over(OverGo::AbandonYes))
            && !f.can(Go::Run(RunGo::Inventory))
            && !f.can(Go::Over(OverGo::RunMenu))
    );
    // Esc, a click beside it and Enter (on the focused Cancel) all keep the run.
    for k in [Key::Cancel, Key::Enter] {
        key(&mut app, k);
        assert!(
            fight(&mut app).confirm_dialog().is_none()
                && fight(&mut app).session.flow.run().is_some()
        );
        assert_eq!(screen(&mut app), Screen::Map);
        go(&mut app, Go::Over(OverGo::Abandon));
    }
    go(&mut app, Go::Over(OverGo::AbandonNo));
    assert!(fight(&mut app).session.flow.run().is_some());
    go(&mut app, Go::Over(OverGo::Abandon));
    go(&mut app, Go::Over(OverGo::AbandonYes));
    assert_eq!(screen(&mut app), Screen::Menu);
    assert!(
        fight(&mut app).session.flow.run().is_none() && fight(&mut app).confirm_dialog().is_none()
    );
}

/// Asked from the run menu, Cancel returns to the menu.
#[test]
fn cancelling_abandon_returns_to_the_run_menu() {
    let mut app = run(40);
    go(&mut app, Go::Over(OverGo::RunMenu));
    go(&mut app, Go::Over(OverGo::Abandon));
    assert!(!fight(&mut app).run_menu_over());
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).run_menu_over() && fight(&mut app).session.flow.run().is_some());
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).run_menu_over());
}

#[test]
fn a_reset_asks_first() {
    let file = File::new("reset");
    let mut app = file.open();
    // `app` marks the tutorial seen: a fresh save has not.
    fight(&mut app).session.keeper.save.progress.tutorial_done = false;
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(
        !fight(&mut app).can(Go::Nav(NavGo::AskReset)),
        "nothing to erase"
    );
    go(&mut app, Go::Nav(NavGo::Back));
    fight(&mut app).session.setup.seed = "5".into();
    fight(&mut app).session.start_run();
    let progress = &mut fight(&mut app).session.keeper.save.progress;
    progress.revealed.insert("rb_squire".into());
    progress
        .unlocked
        .push(duel_core::run::Unlock::Power("requiem".into()));
    fight(&mut app).session.keeper.write();
    fight(&mut app).session.open_menu();
    fight(&mut app).touched();
    app.update();
    let saved = std::fs::read_to_string(file.path_buf()).expect("saved");
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::AskReset));
    assert_eq!(screen(&mut app), Screen::ResetProgress);
    key(&mut app, Key::Enter);
    assert_eq!(screen(&mut app), Screen::ResetProgress, "a click only");
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Options, "back where it was asked");
    go(&mut app, Go::Nav(NavGo::AskReset));
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::Options);
    assert_eq!(
        std::fs::read_to_string(file.path_buf()).expect("saved"),
        saved
    );
    assert!(
        !fight(&mut app).can(Go::Nav(NavGo::Reset)),
        "only once asked"
    );
    go(&mut app, Go::Nav(NavGo::AskReset));
    go(&mut app, Go::Nav(NavGo::Reset));
    assert_eq!(screen(&mut app), Screen::Menu);
    for mut app in [app, file.open()] {
        fight(&mut app).session.keeper.save.progress.tutorial_done = false;
        assert!(!drawn(&mut app, Go::Run(RunGo::ContinueRun)));
        // A reset asks for analytics again, in place of the menu.
        if drawn(&mut app, Go::Nav(NavGo::AnalyticsDecline)) {
            go(&mut app, Go::Nav(NavGo::AnalyticsDecline));
        }
        go(&mut app, Go::Nav(NavGo::Options));
        assert!(!fight(&mut app).can(Go::Nav(NavGo::AskReset)));
        let save = &fight(&mut app).session.keeper.save;
        assert!(save.run.is_none() && save.progress == Default::default());
    }
}

#[test]
fn reset_asks_for_analytics_again() {
    let file = File::new("reset-analytics");
    let mut app = file.open();
    {
        let mut f = fight(&mut app);
        f.session.set_analytics(AnalyticsConsent::Accepted);
        f.session.keeper.save.progress.revealed.insert("a".into());
        f.session.keeper.write();
        f.session.open_menu();
    }
    fight(&mut app).touched();
    app.update();
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::AskReset));
    go(&mut app, Go::Nav(NavGo::Reset));
    assert!(fight(&mut app).session.analytics_unasked());
    assert!(drawn(&mut app, Go::Nav(NavGo::AnalyticsAccept)));
    assert!(drawn(&mut app, Go::Nav(NavGo::AnalyticsDecline)));
}

/// A save this game must not overwrite can't be erased either.
#[test]
fn a_newer_save_is_not_erased() {
    let file = File::new("newer");
    std::fs::write(file.path_buf(), "(version: 999)").expect("written");
    let mut app = file.open();
    assert!(fight(&mut app).session.keeper.notice.is_some());
    fight(&mut app).session.setup.seed = "5".into();
    fight(&mut app).session.start_run();
    fight(&mut app).session.open_menu();
    assert!(fight(&mut app).can(Go::Run(RunGo::ContinueRun)));
    fight(&mut app).session.open_options();
    assert!(!fight(&mut app).can(Go::Nav(NavGo::AskReset)));
    let text = std::fs::read_to_string(file.path_buf()).expect("there");
    assert_eq!(text, "(version: 999)");
}

#[test]
fn quit_closes_the_game() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    assert!(app.should_exit().is_none());
    go(&mut app, Go::Nav(NavGo::Quit));
    app.update();
    assert_eq!(app.should_exit(), Some(AppExit::Success));
}

#[test]
fn the_games_line_is_on_the_menu_only() {
    let mut app = File::new("intro").open();
    app.update();
    let intro = fight(&mut app).session.say(Menu::Intro);
    assert!(texts(&mut app).contains(&intro));
    go(&mut app, Go::Nav(NavGo::NewRun));
    assert!(!texts(&mut app).contains(&intro));
}

#[test]
fn the_language_is_changed_in_the_options_and_is_kept() {
    let mut app = File::new("language").open();
    app.update();
    assert!(texts(&mut app).iter().any(|t| t == "New run"));
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Set(OptionGo::Language));
    go(&mut app, Go::Nav(NavGo::Back));
    app.update();
    assert!(texts(&mut app).iter().any(|t| t == "Nouvelle partie"));
    assert_eq!(fight(&mut app).session.lang(), duel_core::Lang::Fr);
}

/// Over a run the options are the pause: the progression is not erased from there.
#[test]
fn the_reset_is_not_in_the_pause() {
    let mut app = run(40);
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).session.can_reset());
    assert!(!fight(&mut app).can(Go::Nav(NavGo::AskReset)));
    assert!(!drawn(&mut app, Go::Nav(NavGo::AskReset)));
}
