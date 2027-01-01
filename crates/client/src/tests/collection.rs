//! The collection, from the menu: its pages, and Esc back to the menu.

use super::kit;
use super::{app, fight, test_content};
use crate::input::Clickable;
use crate::state::Fight;
use crate::target::{Go, Key, NavGo, OverGo, Target};
use crate::tests::kit::go;
use bevy::prelude::{Children, Entity, World};
use presenter::view::{collection, page_count};
use presenter::{BookLocation, Screen};

#[test]
fn the_collection_opens_from_the_menu_and_shows_every_page() {
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Collection));
    assert_eq!(fight(&mut app).session.screen, Screen::Collection);
    // The book opens on its cover; Contents opens the first double page.
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Cover
    );
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    assert_eq!(
        fight(&mut app).session.pages.collection_location(),
        BookLocation::Contents
    );
    let pages = page_count(&fight(&mut app).session);
    // An entry of the content table opens its page; the page-turn keys walk the others.
    go(&mut app, Go::Nav(NavGo::CollectionPage(pages - 1)));
    assert!(fight(&mut app).chosen(Go::Nav(NavGo::CollectionPage(pages - 1))));
    for i in (0..pages - 1).rev() {
        fight(&mut app).key(Key::Older);
        app.update();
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
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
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

/// A card pointed at is read whole: its big card and its text, fitting their box.
#[test]
fn a_card_pointed_at_in_the_collection_shows_big_and_fits() {
    use crate::input::Hover;
    use crate::screens::about;
    let mut app = app(Fight::open(test_content().clone(), false).instant());
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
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
    assert!(kit::texts(&mut app).contains(&body), "the text");
    assert_eq!(crate::tests::kit::faults(&mut app), Vec::<String>::new());
}

/// Each half of a book entry keeps its own wheel offset.
#[test]
fn collection_book_panels_scroll_independently() {
    use crate::input::scroll::ScrollKey;
    use crate::tests::pad::{fit, laid_out_in};
    use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
    use bevy::prelude::*;
    use bevy::ui::UiGlobalTransform;
    use bevy::window::PrimaryWindow;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
    for _ in 0..3 {
        app.update();
    }

    let mut panels = {
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &ScrollKey, &ComputedNode, &UiGlobalTransform)>();
        let mut panels: Vec<(usize, Entity, Vec2)> = q
            .iter(w)
            .map(|(entity, key, node, transform)| {
                (key.0, entity, fit::rect(node, transform).center())
            })
            .collect();
        panels.sort_by_key(|(key, ..)| *key);
        panels
    };
    assert_eq!(panels.len(), 2, "the entry has two scrollable pages");
    let left = panels.remove(0);
    let right = panels.remove(0);

    let point_at = |app: &mut App, at: Vec2| {
        let scale = app.world().resource::<UiScale>().0;
        let w = app.world_mut();
        let mut q = w.query_filtered::<&mut Window, With<PrimaryWindow>>();
        q.single_mut(w)
            .expect("a window")
            .set_cursor_position(Some(at * scale));
    };
    let wheel = |app: &mut App| {
        app.world_mut().write_message(MouseWheel {
            unit: MouseScrollUnit::Line,
            x: 0.0,
            y: -1.0,
            window: Entity::PLACEHOLDER,
            phase: bevy::input::touch::TouchPhase::Moved,
        });
        app.update();
        app.update();
    };
    let offset = |app: &App, entity| {
        app.world()
            .get::<ScrollPosition>(entity)
            .expect("a scroll position")
            .y
    };

    point_at(&mut app, left.2);
    wheel(&mut app);
    let left_after = offset(&app, left.1);
    assert!(left_after > 0.0, "the left panel scrolls");
    assert_eq!(offset(&app, right.1), 0.0, "the right panel stays put");

    point_at(&mut app, right.2);
    wheel(&mut app);
    assert_eq!(offset(&app, left.1), left_after, "the left panel stays put");
    assert!(offset(&app, right.1) > 0.0, "the right panel scrolls");
}

#[test]
fn book_detail_keeps_its_size_when_a_card_is_hovered() {
    use crate::input::Hover;
    use crate::screens::Detail;
    use crate::tests::pad::laid_out_in;
    use bevy::prelude::*;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
    for _ in 0..3 {
        app.update();
    }
    let size = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<&ComputedNode, With<Detail>>();
        q.single(w).expect("one detail").size()
    };
    let before = size(&mut app);
    let look = kit::targets(&mut app)
        .into_iter()
        .find(|t| matches!(t, Target::Screen(Go::Over(OverGo::Look(_)))))
        .expect("a card");
    app.world_mut().resource_mut::<Hover>().0 = Some(look);
    for _ in 0..3 {
        app.update();
    }
    assert_eq!(
        size(&mut app),
        before,
        "hovering a card must not resize the data panel"
    );
}

#[test]
fn book_focus_does_not_scroll_either_panel() {
    use crate::input::Clickable;
    use crate::input::scroll::{Reveal, ScrollKey};
    use crate::tests::pad::laid_out_in;
    use bevy::prelude::*;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    go(&mut app, Go::Nav(NavGo::Powers));
    go(&mut app, Go::Nav(NavGo::PowersContents));
    go(&mut app, Go::Nav(NavGo::PowersPage(0)));
    for _ in 0..3 {
        app.update();
    }
    let entry = {
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &Clickable)>();
        q.iter(w)
            .filter(|(_, c)| matches!(c.0, Target::Screen(Go::Nav(NavGo::Entry(_)))))
            .map(|(e, _)| e)
            .last()
            .expect("an entry")
    };
    let positions = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &ScrollKey, &ScrollPosition)>();
        let mut positions = q.iter(w).map(|(_, k, p)| (k.0, p.y)).collect::<Vec<_>>();
        positions.sort_by_key(|(key, ..)| *key);
        positions
    };
    let before = positions(&mut app);
    assert_eq!(before.len(), 2, "both book panels are present");
    app.world_mut().resource_mut::<Reveal>().0 = Some(entry);
    app.update();
    assert_eq!(
        positions(&mut app),
        before,
        "focus changes must leave both scroll offsets untouched"
    );
}

/// The odd page's detail stays while the pointer is over the book, so it can be scrolled,
/// and goes away when the pointer leaves it.
#[test]
fn book_detail_stays_while_the_pointer_is_over_the_book() {
    use crate::input::Hover;
    use crate::input::scroll::{ScrollKey, collection_detail_key};
    use crate::screens::Detail;
    use crate::tests::pad::{fit, frames, laid_out_in};
    use bevy::prelude::*;
    use bevy::ui::UiGlobalTransform;
    use bevy::window::PrimaryWindow;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
    frames(&mut app, 3);

    let populated = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<Option<&Children>, With<Detail>>();
        q.single(w)
            .expect("one detail")
            .is_some_and(|c| !c.is_empty())
    };
    let point_at = |app: &mut App, at: Vec2| {
        let scale = app.world().resource::<UiScale>().0;
        let w = app.world_mut();
        let mut q = w.query_filtered::<&mut Window, With<PrimaryWindow>>();
        q.single_mut(w)
            .expect("a window")
            .set_cursor_position(Some(at * scale));
    };

    let card = {
        let w = app.world_mut();
        let mut q = w.query::<&Clickable>();
        q.iter(w)
            .map(|c| c.0)
            .find(|t| matches!(t, Target::Screen(Go::Over(OverGo::Look(_)))))
            .expect("a card")
    };
    app.world_mut().resource_mut::<Hover>().0 = Some(card);
    frames(&mut app, 3);
    assert!(populated(&mut app), "the detail shows");

    // The pointer moves over the odd page to wheel there; the hover is lost but the book is under it.
    let center = {
        let w = app.world_mut();
        let mut q = w.query::<(&ScrollKey, &ComputedNode, &UiGlobalTransform)>();
        let (_, n, g) = q
            .iter(w)
            .find(|(k, ..)| k.0 == collection_detail_key(0))
            .expect("the odd page panel");
        fit::rect(n, g).center()
    };
    point_at(&mut app, center);
    app.world_mut().resource_mut::<Hover>().0 = None;
    frames(&mut app, 3);
    assert!(
        populated(&mut app),
        "the detail stays while the pointer is over the book"
    );

    // Off the book, nothing is pointed at: the detail goes away.
    point_at(&mut app, Vec2::new(60.0, 60.0));
    frames(&mut app, 3);
    assert!(!populated(&mut app), "the detail goes away off the book");
}

/// Every entity under `e`.
fn descendants(w: &World, e: Entity, out: &mut Vec<Entity>) {
    if let Some(children) = w.get::<Children>(e) {
        for c in children.iter() {
            out.push(*c);
            descendants(w, *c, out);
        }
    }
}

/// On the book's odd page a detail's texts are never shrunk to fit the box (French texts are
/// longer and used to shrink): a long detail scrolls inside the box instead.
#[test]
fn book_detail_texts_are_never_shrunk_to_fit() {
    use crate::input::Hover;
    use crate::screens::Detail;
    use crate::tests::pad::{frames, laid_out_in};
    use bevy::prelude::*;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    fight(&mut app).session.switch_language();
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    frames(&mut app, 3);

    let pages = page_count(&fight(&mut app).session);
    for i in 0..pages {
        go(&mut app, Go::Nav(NavGo::CollectionPage(i)));
        frames(&mut app, 3);
        let targets = {
            let w = app.world_mut();
            let mut q = w.query::<&Clickable>();
            q.iter(w)
                .map(|c| c.0)
                .filter(|t| {
                    matches!(
                        t,
                        Target::Screen(Go::Over(OverGo::Look(_)))
                            | Target::Screen(Go::Nav(NavGo::Entry(_)))
                    )
                })
                .collect::<Vec<_>>()
        };
        for t in targets {
            app.world_mut().resource_mut::<Hover>().0 = Some(t);
            frames(&mut app, 3);
            let w = app.world_mut();
            let detail_entity = {
                let mut q = w.query_filtered::<Entity, With<Detail>>();
                q.single(w).expect("one detail")
            };
            let mut desc = Vec::new();
            descendants(w, detail_entity, &mut desc);
            assert!(
                desc.iter()
                    .all(|&e| crate::look::shrink::requested(w, e).is_none()),
                "page {i} {t:?}: a detail text was shrunk to fit instead of scrolling"
            );
        }
    }
}

/// A detail taller than the odd page's box scrolls when wheeled over: what is shown moves.
#[test]
fn book_detail_wheels_when_its_text_is_too_long() {
    use crate::input::Hover;
    use crate::input::scroll::{ScrollKey, collection_detail_key};
    use crate::screens::Detail;
    use crate::tests::pad::{fit, frames, laid_out_in};
    use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
    use bevy::prelude::*;
    use bevy::ui::UiGlobalTransform;
    use bevy::window::PrimaryWindow;

    let (mut app, _) = laid_out_in(
        Fight::open(test_content().clone(), false).instant(),
        (1920, 1080),
    );
    fight(&mut app).session.switch_language();
    go(&mut app, Go::Nav(NavGo::Collection));
    go(&mut app, Go::Nav(NavGo::CollectionContents));
    go(&mut app, Go::Nav(NavGo::CollectionPage(0)));
    frames(&mut app, 3);

    // A card on the first page whose detail is taller than the box.
    let targets = {
        let w = app.world_mut();
        let mut q = w.query::<&Clickable>();
        q.iter(w)
            .map(|c| c.0)
            .filter(|t| matches!(t, Target::Screen(Go::Over(OverGo::Look(_)))))
            .collect::<Vec<_>>()
    };
    let mut overflowing = None;
    for t in targets {
        app.world_mut().resource_mut::<Hover>().0 = Some(t);
        frames(&mut app, 3);
        let w = app.world_mut();
        let mut q = w.query_filtered::<&ComputedNode, With<Detail>>();
        let n = q.single(w).expect("one detail");
        if n.content_size().y > n.size().y {
            overflowing = Some(t);
            break;
        }
    }
    if overflowing.is_none() {
        panic!("no detail is taller than its box: the scroll path is not exercised");
    }

    // Wheel over the odd page with that detail shown: what is shown moves.
    let (entity, center) = {
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &ScrollKey, &ComputedNode, &UiGlobalTransform)>();
        let (e, _, n, g) = q
            .iter(w)
            .find(|(_, k, ..)| k.0 == collection_detail_key(0))
            .expect("the odd page panel");
        (e, fit::rect(n, g).center())
    };
    let scale = app.world().resource::<UiScale>().0;
    {
        let w = app.world_mut();
        let mut q = w.query_filtered::<&mut Window, With<PrimaryWindow>>();
        q.single_mut(w)
            .expect("a window")
            .set_cursor_position(Some(center * scale));
    }
    app.world_mut().write_message(MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: -1.0,
        window: Entity::PLACEHOLDER,
        phase: bevy::input::touch::TouchPhase::Moved,
    });
    frames(&mut app, 3);
    let rendered = app
        .world()
        .get::<ComputedNode>(entity)
        .expect("the odd page panel")
        .scroll_position;
    assert!(
        rendered.y > 0.0,
        "wheeling over the odd page moves what is shown: {rendered:?}"
    );
}
