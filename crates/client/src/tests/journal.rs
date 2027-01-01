//! The run's journal, open over the screens of a run and over a fight, by pages.

use super::kit::key;
use super::kit::texts;
use super::{app, fight, start, test_content};
use crate::features::journal::LOG_ROWS;
use crate::state::Fight;
use crate::target::{Go, Key, OverGo, Target};
use crate::tests::kit::{go, run};
use presenter::Screen;
use presenter::nav::Sheet;

/// L opens the journal over the map, Esc closes it before the pause; the button does the same.
#[test]
fn the_journal_opens_on_the_map() {
    let mut app = run(2);
    key(&mut app, Key::Log);
    let f = fight(&mut app);
    assert!(f.log_over() && f.frozen());
    let shown = texts(&mut app);
    assert!(
        shown.iter().any(|t| t.starts_with("New run: ")),
        "{shown:?}"
    );
    // The keys of the map do nothing under it; D doesn't open the deck over it.
    key(&mut app, Key::Deck);
    key(&mut app, Key::Enter);
    assert!(fight(&mut app).log_over() && !fight(&mut app).session.nav.has(Sheet::Deck));
    key(&mut app, Key::Cancel);
    let f = fight(&mut app);
    assert!(
        !f.session.nav.has(Sheet::Log) && f.session.screen == Screen::Map && !f.session.paused()
    );
    go(&mut app, Go::Over(OverGo::Log));
    assert!(fight(&mut app).log_over());
    go(&mut app, Go::Over(OverGo::Deck));
    assert!(
        fight(&mut app).deck_over() && !fight(&mut app).session.nav.has(Sheet::Log),
        "one at a time"
    );
}

/// Over a fight: the fight waits, the page shows what the board has shown, the arrows turn the pages.
#[test]
fn the_journal_of_a_fight_has_pages() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), true).instant());
    // Turns go by until the log fills more than a page.
    for _ in 0..200 {
        let mut f = fight(&mut app);
        if f.log_rows().len() > 2 * LOG_ROWS || f.over() {
            break;
        }
        if f.session.bout.busy() {
            f.click(Target::Next);
        } else if let Some(g) = f.game() {
            // The bot plays, straight to the session.
            let i = duel_core::bot::pick(g);
            f.session.apply(i);
            f.cancel();
            f.resync();
        }
        app.update();
    }
    let turn = fight(&mut app).game().map(|g| g.turn());
    key(&mut app, Key::Log);
    let f = fight(&mut app);
    let rows = f.log_rows();
    assert!(rows.len() > LOG_ROWS, "{} rows", rows.len());
    assert_eq!(
        rows.len(),
        f.playback.stage().log + 1,
        "a title, then what was shown"
    );
    let (page, pages) = f.log_page();
    assert_eq!(page + 1, pages, "the newest page first");
    let last = rows.last().expect("a row").text.clone();
    assert!(texts(&mut app).contains(&last));
    key(&mut app, Key::EndTurn);
    assert_eq!(
        fight(&mut app).game().map(|g| g.turn()),
        turn,
        "the fight waits"
    );
    key(&mut app, Key::Older);
    assert_eq!(fight(&mut app).log_page().0, page - 1);
    let shown = texts(&mut app);
    let older = &rows[(page - 1) * LOG_ROWS..page * LOG_ROWS];
    assert!(older.iter().all(|r| shown.contains(&r.text)));
    key(&mut app, Key::Newer);
    key(&mut app, Key::Newer);
    assert_eq!(fight(&mut app).log_page().0, page);
    key(&mut app, Key::Log);
    assert!(!fight(&mut app).session.nav.has(Sheet::Log));
}
