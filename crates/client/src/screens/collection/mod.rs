//! The collection, from the menu: a tab per page (the classes, the generic cards, the powers and relics, each
//! enemy), the page's cards by rarity (face down until seen), the card or power pointed at with its flavor.
//! What is seen is the presenter's (`presenter::view::collection`).

mod grid;

use super::setup::label;
use super::{column, detail_box, fit_detail, frame};
use crate::input::Clickable;
use crate::input::scroll::Memory;
use crate::layout::collection::{GRID, HEAD, PHONE, TABS, detail};
use crate::look::button::button_node;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, centered, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{self, CollectionView, Entry, Page};

pub(super) const GAP: f32 = crate::input::scroll::GAP;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    frame::base(c, f);
    let all = view::collection(&f.session);
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
    let layout = f.layout;
    let mut head = c.spawn(column(layout.pick(HEAD.0, HEAD.1)));
    // Tight lines: the hint stays above the grid.
    let gap = layout.pick(4.0, 0.0);
    head.entry::<Node>()
        .and_modify(move |mut n| n.row_gap = px(gap));
    head.with_children(|c| {
        let size = layout.pick(theme::SCREEN, theme::TITLE);
        c.spawn(text(all.title.clone(), size, theme::selected()));
        let row = Node {
            column_gap: px(48.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            c.spawn(text(all.cards_seen.clone(), theme::BODY, theme::TEXT));
            c.spawn(text(all.flavors.clone(), theme::BODY, theme::TEXT));
        });
        if !layout.compact() {
            c.spawn(text(all.hint.clone(), theme::NOTE, theme::MUTED));
        }
    });
    tabs(c, f, &all);
    if let Some(page) = all.pages.get(all.at) {
        match page.rows.is_empty() {
            true => entries(c, f, &all, page),
            false => grid::cards(c, f, icons, (all.at, page), at),
        }
    }
    fit_detail(detail_box(c, layout), detail(layout, false));
}

/// One button per page, the enemies under their own label; Back at the bottom.
fn tabs(c: &mut ChildSpawnerCommands, f: &Fight, v: &CollectionView) {
    let wide = Node {
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::FlexStart,
        column_gap: px(6.0),
        row_gap: px(6.0),
        ..place(TABS)
    };
    let phone = Node {
        flex_wrap: FlexWrap::Wrap,
        align_content: AlignContent::FlexStart,
        column_gap: px(6.0),
        row_gap: px(2.0),
        ..place(PHONE.tabs)
    };
    c.spawn((
        f.layout.pick(wide, phone),
        crate::look::shrink::Shrink,
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let mut enemies = false;
        for (i, p) in v.pages.iter().enumerate() {
            if p.enemy && !enemies {
                enemies = true;
                c.spawn((
                    Node {
                        margin: UiRect::top(px(8.0)),
                        width: percent(100.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(text(v.enemies.clone(), theme::LABEL, theme::MUTED));
            }
            tab(
                c,
                &p.tab(&f.session),
                i,
                f.layout.pick((142.0, 40.0), (147.0, 32.0)),
            );
        }
    });
}

/// A page's button; two a row.
fn tab(c: &mut ChildSpawnerCommands, name: &str, i: usize, (width, height): (f32, f32)) {
    let mut b = c.spawn(button_node(Target::Screen(Go::Nav(NavGo::CollectionPage(
        i,
    )))));
    b.entry::<Node>().and_modify(move |mut n| {
        n.width = px(width);
        n.min_height = px(height);
        n.padding = UiRect::horizontal(px(3.0));
    });
    b.with_child(centered(name, theme::LABEL, theme::TEXT));
}

/// The powers, then the relics.
fn entries(c: &mut ChildSpawnerCommands, f: &Fight, v: &CollectionView, page: &Page) {
    let width = f.layout.pick(334.0, 238.0);
    c.spawn(panel::padded(f.layout.pick(GRID, PHONE.grid)))
        .with_children(|c| {
            label(c, v.powers.clone());
            grid(c, |c| {
                for (i, e) in page.powers.iter().enumerate() {
                    entry(c, e, i, width);
                }
            });
            label(c, v.relics.clone());
            let first = page.powers.len();
            grid(c, |c| {
                for (i, e) in page.relics.iter().enumerate() {
                    entry(c, e, first + i, width);
                }
            });
        });
}

fn grid(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    c.spawn((
        Node {
            flex_wrap: FlexWrap::Wrap,
            column_gap: px(10.0),
            row_gap: px(10.0),
            margin: UiRect::bottom(px(14.0)),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(fill);
}

/// A power or relic: its name and whether it is had; pointed at, its text.
fn entry(c: &mut ChildSpawnerCommands, e: &Entry, i: usize, width: f32) {
    let color = if e.on { theme::TEXT } else { theme::MUTED };
    c.spawn((
        Node {
            width: px(width),
            min_height: px(70.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            padding: UiRect::axes(px(12.0), px(6.0)),
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(8.0)),
            ..default()
        },
        BackgroundColor(if e.on { theme::CARD } else { theme::CARD_DIM }),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
        Clickable(Target::Screen(Go::Nav(NavGo::Entry(i)))),
    ))
    .with_children(|c| {
        c.spawn(text(e.name.clone(), theme::BODY, color));
        c.spawn(text(e.line.clone(), theme::NOTE, theme::MUTED));
    });
}

/// Title, small line, text of a power or relic.
pub fn about(f: &Fight, i: usize) -> Option<[String; 3]> {
    let e = view::entries(&f.session).into_iter().nth(i)?;
    Some([e.name, e.line, e.text])
}
