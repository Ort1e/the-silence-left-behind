//! The start menu: continue, new run, reset, quit.

use super::kit::texts;
use super::kit::{File, drawn, key, screen};
use super::{app, fight, test_content};
use crate::input::{Clickable, Hover};
use crate::look::confirm_dialog::ConfirmDialog;
use crate::screens::shelf::{Badge, Drawn};
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OptionGo, OverGo, RunGo, SetupGo, Target};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use presenter::Screen;
use presenter::save::AnalyticsConsent;
use presenter::text::{Binder, Collection, Menu};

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
    assert_eq!(screen(&mut app), Screen::Menu, "back to the menu");
    // Asking closed the options: they are opened again to ask again.
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::AskReset));
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::Menu);
    assert_eq!(
        std::fs::read_to_string(file.path_buf()).expect("saved"),
        saved
    );
    assert!(
        !fight(&mut app).can(Go::Nav(NavGo::Reset)),
        "only once asked"
    );
    go(&mut app, Go::Nav(NavGo::Options));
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

/// The books whose spine carries the badge, by the go their click does.
fn badged(app: &mut App) -> Vec<Go> {
    let w = app.world_mut();
    let mut q = w.query::<(Entity, &Clickable)>();
    let mut children = w.query::<&Children>();
    let mut out = Vec::new();
    for (e, c) in q.iter(w) {
        let Target::Screen(go) = c.0 else {
            continue;
        };
        if children
            .query(w)
            .iter_descendants(e)
            .any(|e| w.get::<Badge>(e).is_some())
        {
            out.push(go);
        }
    }
    out
}

/// The shelf: the four books stand spine out, a single-line title turned along each spine.
#[test]
fn the_books_stand_spine_out_on_the_shelf() {
    let file = File::new("shelf");
    let (mut app, _) = super::pad::laid_out_in(file.fight(), super::every_screen::cells::WINDOW);
    let mut want = {
        let f = fight(&mut app);
        vec![
            f.session.say(Binder::Open),
            f.session.say(Menu::Collection),
            f.session.say(Collection::PowersAndRelics),
            f.session.say(Menu::Help),
        ]
    };
    want.sort();
    // One turned title per spine.
    {
        let w = app.world_mut();
        let mut q = w.query::<(&Text, &UiTransform)>();
        let mut turned: Vec<String> = q
            .iter(w)
            .filter(|(_, t)| t.rotation != Rot2::default())
            .map(|(t, _)| t.0.clone())
            .collect();
        turned.sort();
        assert_eq!(turned, want, "one turned title per spine");
    }
    // The spines are narrow and tall, not the wide buttons they replace. `spots` reads what is on
    // top: the run's bar and the board wait under the menu, and the bar's help shares the guide's
    // target with the help spine.
    let spots = super::pad::walk::spots(&mut app);
    let spines: Vec<_> = spots
        .iter()
        .filter(|s| {
            matches!(
                s.target,
                Target::Screen(Go::Nav(NavGo::Binder))
                    | Target::Screen(Go::Nav(NavGo::Collection))
                    | Target::Screen(Go::Nav(NavGo::Powers))
                    | Target::Screen(Go::Nav(NavGo::Guide))
            )
        })
        .collect();
    assert_eq!(spines.len(), 4);
    for s in spines {
        assert!(
            s.rect.width() < s.rect.height(),
            "a spine is narrow and tall: {:?}",
            s.rect
        );
    }
}

/// The pointed spine rises, alone, and its clickable box stays where it is: a pointer on its foot keeps it.
#[test]
fn the_pointed_spine_rises_out_of_the_row() {
    use crate::look::books::Volume;
    let file = File::new("shelf-rise");
    let (mut app, _) = super::pad::laid_out_in(file.fight(), super::every_screen::cells::WINDOW);
    let gear = Target::Screen(Go::Nav(Volume::Gear.take()));
    let at = |app: &mut App| {
        let spots = super::pad::walk::spots(app);
        spots.iter().find(|s| s.target == gear).map(|s| s.rect)
    };
    let before = at(&mut app);
    app.world_mut().resource_mut::<Hover>().0 = Some(gear);
    for _ in 0..30 {
        app.update();
    }
    assert_eq!(app.world().resource::<Hover>().0, Some(gear));
    let w = app.world_mut();
    let mut q = w.query_filtered::<&UiTransform, With<Drawn>>();
    let up = Val::Px(-crate::layout::menu::SPINE_RISE);
    let risen = q.iter(w).filter(|t| t.translation.y == up).count();
    assert_eq!(risen, 1, "one spine is up");
    assert_eq!(at(&mut app), before, "its box is still");
}

/// A click on a spine opens its book, like the buttons did.
#[test]
fn a_click_on_a_spine_opens_its_book() {
    let mut app = File::new("shelf-click").open();
    go(&mut app, Go::Nav(NavGo::Collection));
    assert_eq!(screen(&mut app), Screen::Collection);
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(screen(&mut app), Screen::Menu);
    go(&mut app, Go::Nav(NavGo::Binder));
    assert_eq!(screen(&mut app), Screen::Binder);
}

/// The badge marks a book with something not looked at yet; a new save has none.
#[test]
fn the_badge_marks_what_is_not_looked_at() {
    let mut app = File::new("shelf-badge").open();
    assert!(badged(&mut app).is_empty(), "a new save has nothing new");
    {
        let mut f = fight(&mut app);
        let progress = &mut f.session.keeper.save.progress;
        // A generic card found, and a piece of the first traveler's gear: the flags read the sets.
        progress.fresh.found.insert("cold_embers".into());
        progress.fresh.gear.insert(
            "dirgewrought".into(),
            ["iron_bark".into()].into_iter().collect(),
        );
        f.session.keeper.write();
        f.session.open_menu();
        f.touched();
    }
    app.update();
    let badged = badged(&mut app);
    assert_eq!(badged.len(), 2, "{badged:?}");
    assert!(badged.contains(&Go::Nav(NavGo::Binder)), "{badged:?}");
    assert!(badged.contains(&Go::Nav(NavGo::Collection)), "{badged:?}");
}
