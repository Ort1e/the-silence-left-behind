//! How the game works: its doors, its sections and pages, the cards its lines name.

mod play_through;
mod show_me;

use super::kit::{key, screen, targets, texts};
use super::{app, fight, start, test_content};
use crate::input::Hover;
use crate::screens::about;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, Target};
use crate::tests::kit::{go, run};
use bevy::prelude::App;
use duel_core::Lang;
pub(super) use play_through::click_move;
use presenter::nav::Sheet;
use presenter::{BookLocation, Screen};

#[test]
fn it_opens_from_the_menu_the_tools_and_the_options_and_goes_back() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    assert!(fight(&mut app).session.nav.has(Sheet::Guide));
    key(&mut app, Key::Cancel);
    assert!(!fight(&mut app).session.nav.has(Sheet::Guide));
    assert_eq!(screen(&mut app), Screen::Menu);

    let mut app = run(2);
    go(&mut app, Go::Nav(NavGo::Guide));
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Map);

    go(&mut app, Go::Nav(NavGo::Options));
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Map);
}

/// Over a fight, nothing under it answers.
#[test]
fn the_fight_waits_under_it() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    let turn = fight(&mut app).game().map(|g| g.turn());
    go(&mut app, Go::Nav(NavGo::Guide));
    key(&mut app, Key::EndTurn);
    fight(&mut app).click(Target::EndTurn);
    assert_eq!(fight(&mut app).game().map(|g| g.turn()), turn);
    key(&mut app, Key::Cancel);
    assert_eq!(screen(&mut app), Screen::Fight);
}

/// Every line of every section is on screen, once, on both screens and in both languages.
#[test]
fn the_section_shows_every_line() {
    for lang in Lang::ALL {
        let mut app = app(Fight::open(test_content().clone(), true).instant());
        while fight(&mut app).session.lang() != lang {
            fight(&mut app).session.switch_language();
        }
        go(&mut app, Go::Nav(NavGo::Guide));
        let sections = fight(&mut app).session.content.help_sections(lang);
        for (i, section) in sections.iter().enumerate() {
            crate::tests::kit::section(&mut app, i);
            let read = texts(&mut app);
            assert!(read.contains(&section.intro), "{}", section.title);
            for line in &section.lines {
                let times = read.iter().filter(|t| **t == line.text).count();
                assert_eq!(times, 1, "{lang:?} {}", line.text);
            }
            assert!(fight(&mut app).chosen(Go::Nav(NavGo::GuideSection(i))));
        }
        assert!(!fight(&mut app).can(Go::Nav(NavGo::GuideSection(sections.len()))));
    }
}

/// A line that names a card has the card's name to point at, and pointing at it tells the card.
#[test]
fn a_named_card_can_be_looked_at() {
    let mut app = app(Fight::open(test_content().clone(), true).instant());
    go(&mut app, Go::Nav(NavGo::Guide));
    let sections = fight(&mut app).session.content.help_sections(Lang::En);
    let (i, card) = sections
        .iter()
        .enumerate()
        .find_map(|(i, s)| Some((i, *s.lines.iter().find_map(|l| l.cards.first())?)))
        .expect("a line names a card");
    crate::tests::kit::section(&mut app, i);
    let link = Target::Screen(Go::Over(OverGo::Look(card)));
    assert!(targets(&mut app).contains(&link), "no link");
    let [name, _, body] = about(&fight(&mut app), Go::Over(OverGo::Look(card))).expect("tells it");
    assert!(texts(&mut app).contains(&name), "the link names the card");
    assert!(!texts(&mut app).contains(&body), "nothing is pointed at");
    app.world_mut().resource_mut::<Hover>().0 = Some(link);
    app.update();
    assert!(texts(&mut app).contains(&body), "the box shows the card");
}

/// The `?` of a question opens the help on its section; an unknown id opens the first one.
#[test]
fn the_question_mark_opens_its_section() {
    let c = test_content();
    let enemy = c.enemies[0].id.clone();
    let mut app =
        app(Fight::new(c.clone(), start(test_content(), &enemy, 5, false), true).instant());
    fight(&mut app).click(Target::Screen(Go::Nav(NavGo::GuideAt("turn"))));
    app.update();
    let f = fight(&mut app);
    assert!(f.session.nav.has(Sheet::Guide));
    let turn = f.session.content.help.sections.iter();
    let turn = turn.clone().position(|s| s.id == "turn").unwrap();
    assert_eq!(f.session.pages.guide_location(), BookLocation::Page(turn));
}

/// From the shelf the help is a closed book; asked for in a run, it opens on its contents, then where it was read.
#[test]
fn in_a_run_the_help_skips_its_cover() {
    let mut app = run(2);
    let at = |app: &mut App| fight(app).session.pages.guide_location();
    go(&mut app, Go::Nav(NavGo::Guide));
    assert_eq!(at(&mut app), BookLocation::Contents);
    crate::tests::kit::section(&mut app, 1);
    key(&mut app, Key::Cancel);
    go(&mut app, Go::Nav(NavGo::Guide));
    assert_eq!(at(&mut app), BookLocation::Page(1));
}
