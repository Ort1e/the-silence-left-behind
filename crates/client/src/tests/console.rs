//! The console under the journal: typing, running a line, and what the keyboard does meanwhile.

use super::kit::{File, go, key, play_event, run};
use super::{app, fight, start, test_content};
use crate::state::Fight;
use crate::target::{Go, Key, OverGo, RunGo};
use presenter::Screen;
use presenter::text::Console;

/// A run of the class, its first fight on screen.
fn run_fight(seed: u64) -> bevy::prelude::App {
    let mut app = run(seed);
    while fight(&mut app).session.screen != Screen::Fight {
        let node = {
            let f = fight(&mut app);
            f.session.flow.run().expect("a run").choices()[0]
        };
        go(&mut app, Go::Run(RunGo::Node(node)));
        match fight(&mut app).session.screen {
            Screen::Event => play_event(&mut app, seed),
            Screen::Chest => go(&mut app, Go::Run(RunGo::Leave)),
            _ => {}
        }
    }
    app
}

fn type_line(app: &mut bevy::prelude::App, line: &str) {
    fight(app).type_text(line);
    key(app, Key::Enter);
}

#[test]
fn the_keyboard_is_the_consoles_only_while_the_journal_is_open() {
    let mut app = run(2);
    assert!(!fight(&mut app).typing());
    fight(&mut app).type_text("help");
    assert!(
        fight(&mut app).session.console.input.is_empty(),
        "nothing is listening"
    );
    go(&mut app, Go::Over(OverGo::Log));
    assert!(fight(&mut app).typing());
    fight(&mut app).type_text("hex");
    key(&mut app, Key::Erase);
    assert_eq!(fight(&mut app).session.console.input, "he");
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).typing());
}

#[test]
fn a_line_is_run_on_enter_and_answered_under_the_journal() {
    let mut app = run(2);
    go(&mut app, Go::Over(OverGo::Log));
    type_line(&mut app, "help");
    let f = fight(&mut app);
    let said = f.session.say(Console::Commands);
    assert_eq!(f.session.console.said.last(), Some(&said));
    assert!(f.log_over(), "the journal stays open");
    app.update();
    let shown = super::kit::texts(&mut app);
    assert!(shown.iter().any(|t| t == &said), "{shown:?}");
}

#[test]
fn win_from_the_journal_of_a_fight_moves_the_run_on() {
    let mut app = run_fight(7);
    go(&mut app, Go::Over(OverGo::Log));
    type_line(&mut app, "win 400");
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Reward);
    assert!(f.session.flow.run().expect("run").cheated);
    assert!(f.log_over(), "the answer is still in view");
    // Nothing of the old fight goes on under it.
    app.update();
    assert_eq!(fight(&mut app).session.screen, Screen::Reward);
}

#[test]
fn fight_leaves_the_run_for_the_single_fight_setup() {
    let mut app = run(2);
    go(&mut app, Go::Over(OverGo::Log));
    type_line(&mut app, "fight");
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Setup);
    assert!(!f.log_over() && f.session.flow.run().is_none());
}

/// A single fight's journal has no run, so no console to cheat with.
#[test]
fn a_single_fight_has_no_run_to_win() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), true).instant());
    go(&mut app, Go::Over(OverGo::Log));
    type_line(&mut app, "win");
    let f = fight(&mut app);
    assert_eq!(
        f.session.console.said.last(),
        Some(&f.session.say(Console::NoRun))
    );
    assert!(f.game().is_some_and(|g| g.outcome().is_none()));
}

/// The console runs from any screen: at the menu, with no run, L opens the journal and the line is run.
#[test]
fn the_console_runs_from_the_menu() {
    let file = File::new("console-menu");
    let mut app = file.open();
    assert_eq!(fight(&mut app).session.screen, Screen::Menu);
    key(&mut app, Key::Log);
    assert!(fight(&mut app).log_over() && fight(&mut app).typing());
    type_line(&mut app, "help");
    let f = fight(&mut app);
    assert_eq!(
        f.session.console.said.last(),
        Some(&f.session.say(Console::Commands))
    );
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).log_over());
}
