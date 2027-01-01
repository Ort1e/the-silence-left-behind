//! The options: from the menu, and as the pause of a fight and of the map.

use super::kit::key;
use super::{app, fight, start, test_content};
use crate::input::scroll::Scrollable;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OptionGo, OptionPick, OverGo, Pile, Target};
use crate::tests::kit::go;
use bevy::ui::{Node, OverflowAxis};
use presenter::nav::Sheet;
use presenter::{Screen, Speed, TextSize};

#[test]
fn the_options_change_the_settings_from_the_menu() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).session.nav.has(Sheet::Options));
    go(&mut app, Go::Set(OptionGo::Volume(30)));
    assert_eq!(fight(&mut app).session.settings().volume, 30);
    assert!(
        fight(&mut app).chosen(Go::Set(OptionGo::Volume(30)))
            && !fight(&mut app).chosen(Go::Set(OptionGo::Volume(40)))
    );
    go(&mut app, Go::Set(OptionGo::Mute));
    assert!(fight(&mut app).muted() && fight(&mut app).loudness() == 0.0);
    go(&mut app, Go::Set(OptionGo::Volume(40)));
    assert!(!fight(&mut app).muted(), "a volume picked is heard");
    go(&mut app, Go::Set(OptionGo::MusicVolume(20)));
    assert_eq!(fight(&mut app).session.settings().music, 20);
    assert_eq!(
        fight(&mut app).session.settings().volume,
        40,
        "apart from the sounds"
    );
    assert!((fight(&mut app).music_loudness() - 0.2).abs() < 1e-6);
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Speed)));
    go(&mut app, Go::Set(OptionGo::Speed(Speed::Fast)));
    assert_eq!(fight(&mut app).session.speed, Speed::Fast);
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Window)));
    go(&mut app, Go::Set(OptionGo::Fullscreen(true)));
    assert!(fight(&mut app).session.settings().fullscreen);
    go(&mut app, Go::Set(OptionGo::Language));
    key(&mut app, Key::Cancel);
    assert_eq!(fight(&mut app).session.screen, Screen::Menu);
}

#[test]
fn the_text_size_is_chosen_in_the_options_and_kept() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::TextSize(TextSize::Normal))));
    go(
        &mut app,
        Go::Over(OverGo::OptionsPick(OptionPick::TextSize)),
    );
    go(&mut app, Go::Set(OptionGo::TextSize(TextSize::Larger)));
    assert_eq!(
        fight(&mut app).session.settings().text_size,
        TextSize::Larger
    );
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::TextSize(TextSize::Larger))));
    assert!(!fight(&mut app).chosen(Go::Set(OptionGo::TextSize(TextSize::Normal))));
}

#[test]
fn reduced_motion_is_chosen_in_the_options_and_kept() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::ReducedMotion(false))));
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Motion)));
    go(&mut app, Go::Set(OptionGo::ReducedMotion(true)));
    assert!(fight(&mut app).session.settings().reduced_motion);
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::ReducedMotion(true))));
    assert!(!fight(&mut app).chosen(Go::Set(OptionGo::ReducedMotion(false))));
}

#[test]
fn colorblind_palette_is_chosen_in_the_options_and_kept() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::Colorblind(false))));
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Palette)));
    go(&mut app, Go::Set(OptionGo::Colorblind(true)));
    assert!(fight(&mut app).session.settings().colorblind);
    assert!(fight(&mut app).chosen(Go::Set(OptionGo::Colorblind(true))));
    assert!(!fight(&mut app).chosen(Go::Set(OptionGo::Colorblind(false))));
}

#[test]
fn the_options_scroll_instead_of_paging() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    let w = app.world_mut();
    let mut q = w.query::<(&Node, &Scrollable)>();
    assert!(
        q.iter(w)
            .any(|(node, _)| node.overflow.y == OverflowAxis::Scroll)
    );
}

#[test]
fn the_choice_list_opens_picks_and_closes() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Options));
    // The selector opens the setting's list.
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Motion)));
    let f = fight(&mut app);
    assert_eq!(f.options_pick(), Some(OptionPick::Motion));
    assert!(f.session.nav.has(Sheet::OptionsPick));
    // Picking a value applies it and closes the list.
    go(&mut app, Go::Set(OptionGo::ReducedMotion(true)));
    let f = fight(&mut app);
    assert!(f.session.settings().reduced_motion);
    assert_eq!(f.options_pick(), None);
    // The same selector closes it again; another setting switches the list.
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Motion)));
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Motion)));
    assert_eq!(fight(&mut app).options_pick(), None);
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Motion)));
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Palette)));
    assert_eq!(fight(&mut app).options_pick(), Some(OptionPick::Palette));
    // Esc closes the list, not the screen.
    key(&mut app, Key::Cancel);
    let f = fight(&mut app);
    assert_eq!(f.options_pick(), None);
    assert!(f.session.nav.has(Sheet::Options));
}

#[test]
fn the_choice_list_stays_closed_elsewhere() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    assert_eq!(fight(&mut app).session.screen, Screen::Menu);
    assert!(
        !fight(&mut app).can(Go::Over(OverGo::OptionsPick(OptionPick::Motion))),
        "the list opens on the options screen only"
    );
    assert_eq!(fight(&mut app).options_pick(), None);
}

/// Esc closes what is open first; with nothing open it opens the run menu (the fight waits), and again it
/// resumes the same fight.
#[test]
fn esc_opens_the_menu_in_a_fight_when_nothing_is_left_to_cancel() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app = app(Fight::new(c.clone(), start(c, &enemy, 3, false), false).instant());
    fight(&mut app).click(Target::Pile(Pile::Graveyard));
    key(&mut app, Key::Cancel);
    let f = fight(&mut app);
    assert!(!f.session.nav.has(Sheet::Drawer) && f.session.screen == Screen::Fight);
    let hand = f.game().map(|g| g.player().hand.clone());
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).run_menu_over());
    // The fight waits: nothing in it answers.
    assert!(!fight(&mut app).answers(Target::EndTurn));
    go(&mut app, Go::Nav(NavGo::Options));
    assert!(fight(&mut app).session.paused());
    go(&mut app, Go::Over(OverGo::OptionsPick(OptionPick::Speed)));
    go(&mut app, Go::Set(OptionGo::Speed(Speed::Normal)));
    // Back returns to the menu; Esc closes it.
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).run_menu_over());
    key(&mut app, Key::Cancel);
    let f = fight(&mut app);
    assert_eq!(f.session.screen, Screen::Fight);
    assert_eq!(f.game().map(|g| g.player().hand.clone()), hand);
    assert_eq!(f.session.speed, Speed::Normal);
    // The HUD button, then Resume.
    go(&mut app, Go::Nav(NavGo::Options));
    go(&mut app, Go::Nav(NavGo::Back));
    assert_eq!(fight(&mut app).session.screen, Screen::Fight);
}

#[test]
fn esc_opens_the_menu_on_the_map() {
    let mut f = Fight::open(test_content().clone(), true).instant();
    f.session.setup.seed = "5".into();
    f.session.start_run();
    let mut app = app(f);
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
    key(&mut app, Key::Cancel);
    assert!(fight(&mut app).run_menu_over());
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).run_menu_over());
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
    go(&mut app, Go::Nav(NavGo::Options));
    // The options are an overlay: the map under them is untouched.
    assert!(fight(&mut app).session.nav.has(Sheet::Options));
    assert_eq!(fight(&mut app).session.screen, Screen::Map);
}
