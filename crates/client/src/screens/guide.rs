//! How the game works (`data/help.ron`), from the menu, the options and the run menu: the sections on the left, a page
//! of the one picked, a box that shows the card a line names (`presenter::session::guide` cuts the pages).

use super::{column, detail_box, frame};
use crate::input::Clickable;
use crate::input::scroll::{self, Memory, Scrollable};
use crate::layout::guide::{PAGE, PHONE_PAGE, PHONE_SECTIONS, SECTIONS};
use crate::look::button::{button, button_node};
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::terms;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{GuideLine, GuideView};
use presenter::{CardId, Voice};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    frame::base(c, f);
    let v = GuideView::of(&f.session);
    let layout = f.layout;
    let title = crate::layout::frame::title_at(layout);
    let size = layout.pick(theme::SCREEN, theme::HEADING);
    c.spawn((place(title), crate::look::shrink::Shrink, Pickable::IGNORE))
        .with_child(text(v.title.clone(), size, theme::selected()));
    sections(c, f, &v);
    page(c, f, &v, at);
    detail_box(c, layout);
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
}

/// One button per section, the one shown marked.
fn sections(c: &mut ChildSpawnerCommands, f: &Fight, v: &GuideView) {
    let area = f.layout.pick(SECTIONS, PHONE_SECTIONS);
    let wide = f.layout.compact();
    let mut list = c.spawn(column(area));
    list.entry::<Node>().and_modify(move |mut n| {
        n.align_items = AlignItems::Stretch;
        n.row_gap = px(8.0);
        if wide {
            n.flex_direction = FlexDirection::Row;
            n.flex_wrap = FlexWrap::Wrap;
            n.align_content = AlignContent::FlexStart;
            n.column_gap = px(8.0);
        }
    });
    let size = f.layout.pick(theme::TITLE, theme::BODY);
    list.with_children(|c| {
        for (i, title) in v.sections.iter().enumerate() {
            let go = Target::Screen(Go::Nav(NavGo::GuideSection(i)));
            let mut b = c.spawn(button_node(go));
            if wide {
                b.entry::<Node>().and_modify(|mut n| n.width = px(236.0));
            }
            b.with_child(text(title, size, theme::TEXT));
        }
        // The tutorial, replayed: one more entry after the sections.
        let go = Target::Screen(Go::Nav(NavGo::Tutorial));
        let mut b = c.spawn(button_node(go));
        if wide {
            b.entry::<Node>().and_modify(|mut n| n.width = px(236.0));
        }
        b.with_child(text(&v.tutorial, size, theme::TEXT));
    });
}

fn page(c: &mut ChildSpawnerCommands, f: &Fight, v: &GuideView, at: &Memory) {
    let Some(shown) = &v.page else {
        return;
    };
    let whole = f.layout.pick(PAGE, PHONE_PAGE);
    let area = Rect::new(
        whole.min.x,
        whole.min.y,
        whole.max.x - scroll::BAR - scroll::GAP,
        whole.max.y,
    );
    let section = f.session.pages.guide().section;
    let top = if at.0 == section { at.1 } else { 0.0 };
    let mut list = c.spawn((
        panel::scrolling(area),
        ScrollPosition(Vec2::new(0.0, top)),
        Scrollable,
    ));
    let list_id = list.id();
    list.with_children(|c| {
        let size = f.layout.pick(theme::HEADING, theme::TITLE);
        c.spawn(text(shown.title.clone(), size, theme::GLOW));
        let voice = f.session.voice();
        terms::rules(c, voice, &shown.intro, false, (theme::BODY, theme::MUTED));
        for line in &shown.lines {
            rule(c, voice, line, &v.show_me);
        }
    });
    scroll::bar(c, area, list_id);
}

/// A line after its bullet, and under it the cards it names.
fn rule(c: &mut ChildSpawnerCommands, voice: Voice, line: &GuideLine, show_me: &str) {
    let row = Node {
        column_gap: px(10.0),
        width: percent(100.0),
        align_items: AlignItems::Center,
        flex_shrink: 0.0,
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        c.spawn(text("·", theme::BODY, theme::GLOW));
        let room = Node {
            flex_shrink: 1.0,
            flex_grow: 1.0,
            ..default()
        };
        terms::rules(c, voice, &line.text, false, (theme::BODY, theme::TEXT)).insert(room);
        if let Some(i) = line.show {
            let go = Target::Screen(Go::Nav(NavGo::ShowMe(i)));
            // At the right end of the row.
            let end = Node {
                flex_shrink: 0.0,
                ..default()
            };
            c.spawn((end, Pickable::IGNORE))
                .with_children(|c| button(c, show_me, go, theme::BODY));
        }
    });
    if line.cards.is_empty() {
        return;
    }
    let row = Node {
        column_gap: px(10.0),
        padding: UiRect::left(px(20.0)),
        flex_shrink: 0.0,
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for (card, name) in &line.cards {
            link(c, *card, name);
        }
    });
}

/// A card's name: pointing at it (or a long press) shows the card.
fn link(c: &mut ChildSpawnerCommands, card: CardId, name: &str) {
    c.spawn((
        Node {
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(8.0)),
            padding: UiRect::axes(px(12.0), px(5.0)),
            ..default()
        },
        BackgroundColor(theme::CARD),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
        Clickable(Target::Screen(Go::Over(OverGo::Look(card)))),
    ))
    .with_child(text(name, theme::BODY, theme::TEXT));
}
