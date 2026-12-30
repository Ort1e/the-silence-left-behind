//! The gear screen, from the menu: a button per traveler, their pieces in a column per slot, each with the marks of
//! how tempered it is, then their sets. The one pointed at is told in full. What is found is the presenter's
//! (`presenter::view::binder`).

use super::setup::label;
use super::{detail_box, frame};
use crate::input::Clickable;
use crate::input::scroll::{self, GAP, Memory, Reveals, Scrollable};
use crate::layout::binder::{HEAD, PIECE, PIECES, TABS};
use crate::layout::sizes;
use crate::look::button::{Role, with_icon};
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::new_mark;
use crate::look::panel;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{BinderPiece, BinderView, Entry};

/// The width of a mark of tempering.
const MARK: f32 = 14.0;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    frame::base(c);
    let v = BinderView::of(&f.session);
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
    let head = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(sizes::SPACE_XS),
        ..place(HEAD)
    };
    c.spawn((head, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            c.spawn(text(v.title.clone(), theme::SCREEN, theme::selected()));
            c.spawn(text(v.hint.clone(), theme::NOTE, theme::MUTED));
        });
    let tabs = Node {
        column_gap: px(sizes::SPACE_S),
        align_items: AlignItems::Center,
        ..place(TABS)
    };
    c.spawn((tabs, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            for (i, tab) in v.tabs.iter().enumerate() {
                let go = Target::Screen(Go::Nav(NavGo::BinderPage(i)));
                let look = (Role::Secondary, theme::BODY);
                let mut b = with_icon(c, icons, (tab.portrait, &tab.name), go, look);
                if tab.new {
                    b.with_children(new_mark::dot);
                }
            }
        });
    pieces(c, icons, &v, at);
    detail_box(c);
}

/// The columns and the sets, scrolled together when they are too long.
fn pieces(c: &mut ChildSpawnerCommands, icons: &Icons, v: &BinderView, at: &Memory) {
    let area = Rect {
        max: Vec2::new(PIECES.max.x - scroll::BAR - GAP, PIECES.max.y),
        ..PIECES
    };
    let same = at.0 == scroll::binder_key(v.at);
    let mut list = c.spawn((
        panel::scrolling(area),
        ScrollPosition(Vec2::new(0.0, if same { at.1 } else { 0.0 })),
        Scrollable,
        Reveals,
    ));
    let id = list.id();
    list.with_children(|c| {
        let mut n = 0;
        row(c, |c| {
            for (slot, pieces) in &v.slots {
                column(c, |c| {
                    label(c, slot.clone());
                    for p in pieces {
                        piece(c, icons, n, p);
                        n += 1;
                    }
                });
            }
        });
        let (heading, sets) = &v.sets;
        if !sets.is_empty() {
            label(c, heading.clone());
        }
        row(c, |c| {
            for (i, e) in sets.iter().enumerate() {
                set(c, n + i, e);
            }
        });
    });
    scroll::bar(c, area, id);
}

fn row(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    let node = Node {
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(sizes::SPACE_S),
        row_gap: px(sizes::SPACE_S),
        // A scrolled column must not squeeze its rows.
        flex_shrink: 0.0,
        ..default()
    };
    c.spawn((node, Pickable::IGNORE)).with_children(fill);
}

fn column(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    let node = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(sizes::SPACE_S),
        ..default()
    };
    c.spawn((node, Pickable::IGNORE)).with_children(fill);
}

/// The box of the thing numbered `i`, told in full when pointed at.
fn told(i: usize, on: bool) -> impl Bundle {
    (
        Node {
            width: px(PIECE.x),
            min_height: px(PIECE.y),
            align_items: AlignItems::Center,
            column_gap: px(10.0),
            padding: UiRect::axes(px(12.0), px(6.0)),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            ..default()
        },
        BackgroundColor(if on { theme::CARD } else { theme::CARD_DIM }),
        BorderColor::all(theme::PANEL_EDGE),
        hit_box::Edge(theme::PANEL_EDGE),
        Clickable(Target::Screen(Go::Nav(NavGo::Entry(i)))),
    )
}

/// The lines of a box, taking the room its picture and marks leave.
fn lines(c: &mut ChildSpawnerCommands, fill: impl FnOnce(&mut ChildSpawnerCommands)) {
    let node = Node {
        flex_direction: FlexDirection::Column,
        flex_grow: 1.0,
        flex_shrink: 1.0,
        flex_basis: px(0.0),
        ..default()
    };
    c.spawn((node, Pickable::IGNORE)).with_children(fill);
}

/// Its picture, its name and what it gives, then its marks; a shadow and where to find it until then.
fn piece(c: &mut ChildSpawnerCommands, icons: &Icons, i: usize, p: &BinderPiece) {
    let on = p.temper.is_some();
    c.spawn(told(i, on)).with_children(|c| {
        let tint = p
            .rarity
            .map_or(theme::MUTED, |r| theme::rarity_color(Some(r)));
        c.spawn(icons.node(p.icon, 36.0, tint));
        let (name, line) = match on {
            true => (theme::TEXT, theme::GLOW),
            false => (theme::MUTED, theme::MUTED),
        };
        lines(c, |c| {
            c.spawn(text(p.name.clone(), theme::BODY, name));
            c.spawn(text(p.line.clone(), theme::NOTE, line));
            let said = [(&p.tempered, theme::TEXT), (&p.new, theme::GLOW)];
            for (words, color) in said {
                if let Some(words) = words {
                    c.spawn(text(words.clone(), theme::NOTE, color));
                }
            }
        });
        if let Some(temper) = p.temper {
            marks(c, temper);
        }
    });
}

/// A round mark per tempering, full once it is done.
fn marks(c: &mut ChildSpawnerCommands, temper: u8) {
    let row = Node {
        column_gap: px(sizes::SPACE_XS),
        ..default()
    };
    c.spawn((row, Pickable::IGNORE)).with_children(|c| {
        for n in 0..BinderView::TEMPERS {
            let (fill, edge) = match n < temper {
                true => (theme::GLOW, theme::GLOW),
                false => (Color::NONE, theme::MUTED),
            };
            c.spawn((
                Node {
                    width: px(MARK),
                    height: px(MARK),
                    border: px(theme::EDGE).all(),
                    border_radius: BorderRadius::MAX,
                    ..default()
                },
                BackgroundColor(fill),
                BorderColor::all(edge),
                Pickable::IGNORE,
            ));
        }
    });
}

fn set(c: &mut ChildSpawnerCommands, i: usize, e: &Entry) {
    let color = if e.on { theme::TEXT } else { theme::MUTED };
    c.spawn(told(i, e.on)).with_children(|c| {
        lines(c, |c| {
            c.spawn(text(e.name.clone(), theme::BODY, color));
            c.spawn(text(e.line.clone(), theme::NOTE, theme::MUTED));
        });
    });
}
