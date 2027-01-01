//! The run's deck, open over the screens of a run and over a run fight.

use super::kit::key;
use super::{app, fight, start, test_content};
use crate::input::Clickable;
use crate::screens::Layer;
use crate::state::Fight;
use crate::target::{Go, Key, OverGo, Target};
use crate::tests::kit::{go, run};
use bevy::prelude::*;
use presenter::Screen;
use presenter::nav::Sheet;

/// The cards shown to be read.
fn looks(app: &mut App) -> usize {
    let w = app.world_mut();
    let mut q = w.query::<&Clickable>();
    q.iter(w)
        .filter(|c| matches!(c.0, Target::Screen(Go::Over(OverGo::Look(_)))))
        .count()
}

/// D opens the run's deck over the screen, one card per name, nothing under it answers; Esc closes
/// it and leaves the screen as it was. The reward screen shows it in its own place (`deck_panel`).
pub fn look(app: &mut App) {
    let screen = fight(app).session.screen;
    if screen == Screen::Reward {
        return;
    }
    if !fight(app).can(Go::Over(OverGo::Deck)) {
        key(app, Key::Deck);
        assert!(!fight(app).deck_over(), "{screen:?}: no deck here");
        return;
    }
    let turn = fight(app).game().map(|g| g.turn());
    key(app, Key::Deck);
    let f = fight(app);
    assert!(f.deck_over() && f.frozen(), "{screen:?}");
    assert!(!f.answers(Target::EndTurn), "{screen:?}: the fight waits");
    let names = f.session.run_deck().len();
    let w = app.world_mut();
    assert_eq!(w.query::<&Layer>().iter(w).count(), 1, "{screen:?}");
    assert_eq!(looks(app), names, "{screen:?}");
    // The keys of the screen under it do nothing.
    key(app, Key::Enter);
    key(app, Key::EndTurn);
    fight(app).click(Target::EndTurn);
    let f = fight(app);
    assert!(f.session.screen == screen && f.deck_over(), "{screen:?}");
    assert_eq!(f.game().map(|g| g.turn()), turn);
    // Esc closes the deck, not the screen, nor opens the pause; the button opens it again.
    key(app, Key::Cancel);
    let f = fight(app);
    assert!(!f.session.nav.has(Sheet::Deck) && f.session.screen == screen && !f.session.paused());
    // The RunBar has a Deck button; elsewhere it is in the run menu.
    let w = app.world_mut();
    let bar = w
        .query::<&Clickable>()
        .iter(w)
        .any(|c| c.0 == Target::Screen(Go::Over(OverGo::Deck)));
    go(app, Go::Over(OverGo::Deck));
    go(app, Go::Over(OverGo::Deck));
    if bar {
        assert!(!fight(app).session.nav.has(Sheet::Deck) && !fight(app).run_menu_over());
        return;
    }
    // Opened from the run menu, closing it returns to the menu; Esc closes that too.
    assert!(!fight(app).session.nav.has(Sheet::Deck) && fight(app).run_menu_over());
    key(app, Key::Cancel);
    assert!(!fight(app).run_menu_over());
}

#[test]
fn the_deck_opens_on_the_map_and_esc_closes_it_before_the_pause() {
    let mut app = run(7);
    look(&mut app);
    key(&mut app, Key::Deck);
    key(&mut app, Key::Cancel);
    key(&mut app, Key::Cancel);
    assert!(
        fight(&mut app).run_menu_over(),
        "nothing left to close: the run menu"
    );
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).run_menu_over());
}

#[test]
fn a_single_fight_has_no_run_deck() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), true).instant());
    look(&mut app);
    assert!(fight(&mut app).session.flow.run().is_none());
}
