//! The collection, from the menu: its pages, and Esc back to the menu.

use super::kit;
use super::{app, fight, test_content};
use crate::input::Clickable;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, Target};
use crate::tests::kit::go;
use presenter::Screen;
use presenter::view::{collection, page_count};

#[test]
fn the_collection_opens_from_the_menu_and_shows_every_page() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Collection));
    assert_eq!(fight(&mut app).session.screen, Screen::Collection);
    let pages = page_count(&fight(&mut app).session);
    for i in (0..pages).rev() {
        go(&mut app, Go::Nav(NavGo::CollectionPage(i)));
        assert!(fight(&mut app).chosen(Go::Nav(NavGo::CollectionPage(i))));
    }
    // The first page: the starter's cards can be read.
    // Page 0 was the last one opened: one readable card for each one seen.
    let seen: usize = {
        let view = collection(&fight(&mut app).session);
        let rows = &view.pages[0].rows;
        rows.iter()
            .flat_map(|r| &r.cards)
            .filter(|c| c.card.is_some())
            .count()
    };
    assert!(seen > 0, "the starter's cards are seen from the start");
    let looks = kit::targets(&mut app)
        .into_iter()
        .filter(|t| matches!(t, Target::Screen(Go::Over(OverGo::Look(_)))))
        .count();
    assert_eq!(looks, seen, "a readable card for each card seen");
    // Some page lists the powers (one per class since 1.3.0).
    let mut powers = false;
    for i in 0..pages {
        go(&mut app, Go::Nav(NavGo::CollectionPage(i)));
        let w = app.world_mut();
        let mut q = w.query::<&Clickable>();
        powers |= q
            .iter(w)
            .any(|c| c.0 == Target::Screen(Go::Nav(NavGo::Entry(0))));
    }
    assert!(powers, "the powers");
    fight(&mut app).key(Key::Cancel);
    app.update();
    assert_eq!(fight(&mut app).session.screen, Screen::Menu);
}

/// A card is never squeezed: each one is whole at its 3:4 frame, a long page scrolls, and nothing else does.
#[test]
fn collection_cards_keep_their_frame_and_the_page_scrolls() {
    use crate::input::scroll::Scrollable;
    use crate::tests::pad::fit;
    use bevy::prelude::*;
    use bevy::ui::UiGlobalTransform;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Collection));
    let w = app.world_mut();
    let mut q = w.query::<(&Clickable, &ComputedNode, &UiGlobalTransform)>();
    let looks: Vec<Rect> = q
        .iter(w)
        .filter(|(c, ..)| matches!(c.0, Target::Screen(Go::Over(OverGo::Look(_)))))
        .map(|(_, n, g)| fit::rect(n, g))
        .collect();
    assert!(!looks.is_empty());
    for r in &looks {
        assert!(
            (r.width() * 4.0 - r.height() * 3.0).abs() <= 4.0,
            "a card keeps 3:4: {r:?}"
        );
    }
    let mut nodes = w.query::<(&Node, Option<&Scrollable>)>();
    assert!(
        nodes
            .iter(w)
            .all(|(n, s)| (n.overflow.y == OverflowAxis::Scroll) == s.is_some()),
        "only the scrollable list scrolls"
    );
}

/// A card pointed at is read whole: its big card and its text, fitting their box, wide and on a phone.
#[test]
fn a_card_pointed_at_in_the_collection_shows_big_and_fits() {
    use crate::input::Hover;
    use crate::layout::Layout;
    use crate::screens::about;
    for layout in [Layout::Wide, Layout::Compact] {
        let mut app = app(Fight::open(test_content().clone(), false).instant());
        go(&mut app, Go::Nav(NavGo::Collection));
        fight(&mut app).set_layout(layout);
        let look = kit::targets(&mut app)
            .into_iter()
            .find(|t| matches!(t, Target::Screen(Go::Over(OverGo::Look(_)))))
            .expect("a card seen");
        let Target::Screen(go) = look else {
            unreachable!()
        };
        let [_, _, body] = about(&fight(&mut app), go).expect("tells it");
        app.world_mut().resource_mut::<Hover>().0 = Some(look);
        for _ in 0..3 {
            app.update();
        }
        assert!(kit::texts(&mut app).contains(&body), "{layout:?}: the text");
        assert_eq!(
            crate::tests::kit::faults(&mut app),
            Vec::<String>::new(),
            "{layout:?}"
        );
    }
}
