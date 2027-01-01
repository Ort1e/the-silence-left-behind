//! The report: its buttons, its screen over any other, and what it asks the export system.

use super::{app, fight, start, test_content};
use crate::features::report::{Export, Exported};
use crate::state::Fight;
use crate::target::{Go, Target};
use crate::target::{Key, NavGo, OverGo};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use presenter::Screen;
use presenter::nav::Sheet;
use presenter::text::Report;

fn shows(app: &mut App, line: &str) -> bool {
    let w = app.world_mut();
    let mut q = w.query::<&Text>();
    q.iter(w).any(|t| t.0 == line)
}

fn say(app: &mut App, r: Report) -> String {
    fight(app).session.say(r)
}

/// The button of the screen, then the report over it, then Esc back to the same screen.
fn opens_and_closes(app: &mut App) {
    let open = say(app, Report::Open);
    assert!(shows(app, &open), "its button");
    go(app, Go::Over(OverGo::Report));
    let title = say(app, Report::Title);
    assert!(shows(app, &title));
    let screen = fight(app).session.screen;
    assert!(fight(app).frozen());
    fight(app).key(Key::Cancel);
    app.update();
    assert!(!shows(app, &title));
    assert_eq!(fight(app).session.screen, screen, "Esc closes it only");
}

#[test]
fn the_report_is_on_the_menu_in_the_options_and_on_the_error_screen() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    opens_and_closes(&mut app);
    go(&mut app, Go::Nav(NavGo::Options));
    opens_and_closes(&mut app);

    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut broken = Fight::new(c.clone(), start(c, &enemy, 3, false), false).instant();
    broken.session.bout.drop_game();
    broken.session.error = Some("broken".into());
    let mut app = super::app(broken);
    opens_and_closes(&mut app);
}

#[test]
fn the_report_is_among_the_tools_and_the_fight_waits_under_it() {
    let mut map = run(2);
    go(&mut map, Go::Over(OverGo::RunMenu));
    opens_and_closes(&mut map);

    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), false).instant());
    go(&mut app, Go::Over(OverGo::RunMenu));
    go(&mut app, Go::Over(OverGo::Report));
    let mut f = fight(&mut app);
    assert!(!f.run_menu_over() && f.session.nav.has(Sheet::Report));
    assert!(!f.answers(Target::EndTurn));
    // Nothing else answers: not the run menu, not their keys.
    f.click(Target::Screen(Go::Nav(NavGo::Options)));
    f.key(Key::Log);
    f.key(Key::EndTurn);
    app.update();
    let f = fight(&mut app);
    assert!(f.session.screen == Screen::Fight && !f.log_over() && f.session.nav.has(Sheet::Report));
}

/// The state only asks: one request per click, then the screen tells how it went.
#[test]
fn send_copy_and_save_are_asked_once_and_their_result_is_told() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    assert_eq!(fight(&mut app).take_export(), None);
    go(&mut app, Go::Over(OverGo::Report));
    for (button, asked) in [
        (Go::Over(OverGo::CopyReport), Export::Copy),
        (Go::Over(OverGo::SaveReport), Export::Save),
        (Go::Over(OverGo::SendReport), Export::Send),
    ] {
        go(&mut app, button);
        assert_eq!(fight(&mut app).take_export(), Some(asked));
        assert_eq!(fight(&mut app).take_export(), None);
    }
    for (done, line) in [
        (Exported::Sending, Report::Sending),
        (Exported::Sent, Report::Sent),
        (
            Exported::SendFailed("offline".into()),
            Report::SendFailed {
                e: "offline".into(),
            },
        ),
    ] {
        fight(&mut app).exported(done);
        app.update();
        let line = say(&mut app, line);
        assert!(shows(&mut app, &line), "{line}");
    }
    fight(&mut app).exported(Exported::Saved("/somewhere/report.txt".into()));
    app.update();
    let line = say(
        &mut app,
        Report::Saved {
            path: "/somewhere/report.txt".into(),
        },
    );
    assert!(shows(&mut app, &line));
    // A new request drops the old result; closing drops both.
    go(&mut app, Go::Over(OverGo::CopyReport));
    assert!(!shows(&mut app, &line));
    go(&mut app, Go::Over(OverGo::Report));
    assert_eq!(fight(&mut app).take_export(), None);
}
