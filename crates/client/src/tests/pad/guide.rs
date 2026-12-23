//! The help screen with a controller: its sections, the cards its lines name.

use super::walk::{self, go};
use super::*;
use crate::input::Hover;
use crate::layout::Layout;
use crate::screens::about;
use crate::target::{Go, NavGo, OverGo};
use crate::tests::kit::all_reached;
use crate::tests::kit::texts;
use duel_core::Lang;
use presenter::Screen;

/// Every section is walked, a focused card is told, B leaves.
#[test]
fn a_controller_reads_the_whole_help() {
    for (size, layout) in [((1920, 1080), Layout::Wide), ((844, 390), Layout::Compact)] {
        let (mut app, pad) = laid_out_in(Fight::open(test_content().clone(), true).instant(), size);
        press(&mut app, pad, GamepadButton::DPadDown);
        assert_eq!(fight(&mut app).layout, layout);
        go(&mut app, pad, Go::Nav(NavGo::Guide));
        assert_eq!(fight(&mut app).session.screen, Screen::Guide);
        assert!(focused(&app).is_some(), "{layout:?}: no focus");
        let count = fight(&mut app).session.content.help.sections.len();
        let mut looked = 0;
        for section in 0..count {
            go(&mut app, pad, Go::Nav(NavGo::GuideSection(section)));
            let here = Some(Target::Screen(Go::Nav(NavGo::GuideSection(section))));
            assert_eq!(focused(&app), here, "{layout:?}: the focus stays");
            assert!(focused(&app).is_some(), "{layout:?}: focus lost");
            let label = format!("{layout:?} section {section}");
            all_reached(&mut app, &label);
            looked += look_at_cards(&mut app, pad, &label);
        }
        assert!(looked > 0, "{layout:?}: no card looked at");
        press(&mut app, pad, GamepadButton::East);
        assert_eq!(fight(&mut app).session.screen, Screen::Menu);
    }
}

/// Focuses each card named on the page: its box shows. How many there were.
fn look_at_cards(app: &mut App, pad: Entity, label: &str) -> usize {
    let cards: Vec<Go> = walk::spots(app)
        .iter()
        .filter_map(|s| match s.target {
            Target::Screen(go @ Go::Over(OverGo::Look(_))) => Some(go),
            _ => None,
        })
        .collect();
    for &card in &cards {
        walk::move_to(app, pad, Target::Screen(card));
        frames(app, 2);
        let hovered = app.world().resource::<Hover>().0;
        assert_eq!(hovered, Some(Target::Screen(card)), "{label}");
        let [_, _, body] = about(&fight(app), card).expect("tells it");
        assert!(
            texts(app).contains(&body),
            "{label}: the box shows the card"
        );
    }
    cards.len()
}

/// On the last section, the focus is still on something.
#[test]
fn the_focus_survives_the_last_section() {
    let (mut app, pad) = laid_out_in(
        Fight::open(test_content().clone(), true).instant(),
        (844, 390),
    );
    press(&mut app, pad, GamepadButton::DPadDown);
    go(&mut app, pad, Go::Nav(NavGo::Guide));
    let last = fight(&mut app).session.content.help.sections.len() - 1;
    go(&mut app, pad, Go::Nav(NavGo::GuideSection(last)));
    let on = focused(&app).expect("a focus");
    all_reached(&mut app, "last page");
    press(&mut app, pad, GamepadButton::South);
    assert_eq!(fight(&mut app).session.screen, Screen::Guide, "on {on:?}");
}

/// B goes back to where the help was opened from: the fight under its run bar.
#[test]
fn b_goes_back_to_where_the_help_was_opened() {
    let (mut app, pad) = laid_out(Fight::open(test_content().clone(), true).instant());
    press(&mut app, pad, GamepadButton::DPadDown);
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let start = crate::tests::start(test_content(), &enemy, 5, false);
    let (mut app, pad) = laid_out(Fight::new(c.clone(), start, true).instant());
    press(&mut app, pad, GamepadButton::DPadDown);
    let turn = fight(&mut app).game().map(|g| g.turn());
    go(&mut app, pad, Go::Nav(NavGo::Guide));
    all_reached(&mut app, "help over a fight");
    // The fight's own buttons do nothing under it.
    press(&mut app, pad, GamepadButton::North);
    press(&mut app, pad, GamepadButton::East);
    assert_eq!(fight(&mut app).session.screen, Screen::Fight);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    assert!(focused(&app).is_some());
}

/// The doors of both helps are among the options on screen: nothing to scroll, on either screen.
#[test]
fn a_controller_reaches_both_helps_from_the_options() {
    for size in [(1920, 1080), (844, 390)] {
        for lang in Lang::ALL {
            let (mut app, pad) =
                laid_out_in(Fight::open(test_content().clone(), true).instant(), size);
            while fight(&mut app).session.lang() != lang {
                fight(&mut app).session.switch_language();
            }
            press(&mut app, pad, GamepadButton::DPadDown);
            go(&mut app, pad, Go::Nav(NavGo::Options));
            {
                let door = Go::Nav(NavGo::Controls);
                let on = walk::spots(&mut app);
                let there = on.iter().any(|s| s.target == Target::Screen(door));
                assert!(there, "{size:?} {lang:?}: {door:?} is out of sight");
            }
            all_reached(&mut app, "options");
        }
    }
}
