//! The traveler's loadout and pieces on the two pages of the gear book.

use super::setup::label;
use crate::input::Clickable;
use crate::input::scroll::{self, GAP, Memory, ScrollKey, Scrollable};
use crate::layout::binder::PIECE;
use crate::layout::{book as book_layout, sizes};
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Gear;
use presenter::view::{BinderPiece, BinderView, Entry};

/// The width of a mark of tempering.
const MARK: f32 = 14.0;

/// The odd page: the traveler's name, the loadout (worn pieces, empty slots, then the bag),
/// and what is pointed at told in full under it.
#[expect(clippy::too_many_arguments, reason = "draw context")]
pub fn loadout(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    v: &BinderView,
    i: usize,
    at: &Memory,
) {
    let l = &v.loadout;
    let page_w =
        book_layout::right_page().width() - 2.0 * book_layout::PAGE_PAD - 2.0 * theme::EDGE;
    let width = (page_w - scroll::BAR - GAP - sizes::SPACE_S) / 2.0;
    let key = scroll::binder_loadout_key(i);
    super::book::scrollable(c, key, at.get(key), |c| {
        // The traveler's name as the page's heading.
        if let Some(name) = &v.traveler_name {
            c.spawn(text(name.clone(), theme::HEADING, theme::PAGE_HEAD));
        }
        c.spawn(text(l.heading.clone(), theme::HEADING, theme::PAGE_HEAD));
        if l.worn.is_empty() {
            // No gear worn: show an empty emplacement per slot.
            empty_slots(c, &f.session, icons, width);
        } else {
            row(c, |c| {
                for p in &l.worn {
                    worn(c, icons, p, width);
                }
            });
        }
        if !l.bag.1.is_empty() {
            label(c, l.bag.0.clone());
            row(c, |c| {
                for p in &l.bag.1 {
                    worn(c, icons, p, width);
                }
            });
        }
        // The detail sizes to its content: the column above it scrolls as a whole.
        c.spawn((super::Detail, crate::look::detail_box::growing()));
    });
}

/// An empty emplacement per slot, when no starting piece is chosen.
fn empty_slots(c: &mut ChildSpawnerCommands, s: &presenter::Session, icons: &Icons, width: f32) {
    // The three gear slots: Tool, Garb, Token.
    let slots = [
        (Gear::Tool, presenter::Icon::OldLantern),
        (Gear::Garb, presenter::Icon::Hanger),
        (Gear::Token, presenter::Icon::RuneStone),
    ];
    row(c, |c| {
        for (gear_key, icon) in slots {
            let tint = theme::MUTED;
            c.spawn((
                Node {
                    width: px(width),
                    min_height: px(56.0),
                    align_items: AlignItems::Center,
                    column_gap: px(10.0),
                    padding: UiRect::axes(px(12.0), px(4.0)),
                    border: px(theme::EDGE).all(),
                    border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
                    ..default()
                },
                BackgroundColor(theme::PAGE_CARD_DIM),
                BorderColor::all(theme::PAGE_EDGE),
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn(icons.node(icon, 24.0, tint));
                lines(c, |c| {
                    c.spawn(text(s.say(gear_key), theme::BODY_S, theme::MUTED));
                    c.spawn(text(s.say(Gear::Empty), theme::NOTE, theme::MUTED));
                });
            });
        }
    });
}

/// A loadout piece, compact: its picture, its name and what it gives. Read on the even page, not here.
fn worn(c: &mut ChildSpawnerCommands, icons: &Icons, p: &BinderPiece, width: f32) {
    let tint = p
        .rarity
        .map_or(theme::MUTED, |r| theme::rarity_color(Some(r)));
    c.spawn((
        Node {
            width: px(width),
            min_height: px(56.0),
            align_items: AlignItems::Center,
            column_gap: px(10.0),
            padding: UiRect::axes(px(12.0), px(4.0)),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            ..default()
        },
        BackgroundColor(theme::PAGE_CARD),
        BorderColor::all(theme::PAGE_EDGE),
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        c.spawn(icons.node(p.icon, 24.0, tint));
        lines(c, |c| {
            c.spawn(text(p.name.clone(), theme::BODY_S, theme::TEXT));
            c.spawn(text(p.line.clone(), theme::NOTE, theme::MUTED));
        });
    });
}

/// The even page: the columns and the sets, scrolled together when they are too long.
pub fn pieces(c: &mut ChildSpawnerCommands, icons: &Icons, v: &BinderView, i: usize, at: &Memory) {
    let page_w = book_layout::left_page().width() - 2.0 * book_layout::PAGE_PAD;
    // Two piece boxes a row, with the bar beside the list.
    let width = (panel::filled_inner(page_w - scroll::BAR - GAP) - sizes::SPACE_S) / 2.0;
    let key = scroll::binder_key(i);
    let top = at.get(key);
    c.spawn((
        Node {
            flex_direction: FlexDirection::Row,
            column_gap: px(GAP),
            width: percent(100.0),
            flex_grow: 1.0,
            min_height: px(0.0),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|c| {
        let mut list = c.spawn((
            panel::scrolling_fill(),
            ScrollPosition(Vec2::new(0.0, top)),
            ScrollKey(key),
            Scrollable,
        ));
        let id = list.id();
        list.with_children(|c| {
            let mut n = 0;
            row(c, |c| {
                for (slot, pieces) in &v.slots {
                    column(c, |c| {
                        label(c, slot.clone());
                        for p in pieces {
                            piece(c, icons, n, p, width);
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
                    set(c, n + i, e, width);
                }
            });
        });
        scroll::bar_in(c, id);
    });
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

/// The box of the thing numbered `i`, told in full when pointed at; `go`: what a click does.
fn told(on: bool, chosen: bool, width: f32, go: Go) -> impl Bundle {
    (
        Node {
            width: px(width),
            min_height: px(PIECE.y),
            align_items: AlignItems::Center,
            column_gap: px(10.0),
            padding: UiRect::axes(px(12.0), px(6.0)),
            border: px(theme::EDGE).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_BOX)),
            ..default()
        },
        BackgroundColor(if on {
            theme::PAGE_CARD
        } else {
            theme::PAGE_CARD_DIM
        }),
        BorderColor::all(if chosen {
            theme::GLOW
        } else {
            theme::PAGE_EDGE
        }),
        hit_box::Edge(theme::PAGE_EDGE),
        Clickable(Target::Screen(go)),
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
/// A found piece is clicked to toggle it as the starting one of its slot.
fn piece(c: &mut ChildSpawnerCommands, icons: &Icons, i: usize, p: &BinderPiece, width: f32) {
    let on = p.temper.is_some();
    let go = match on {
        true => Go::Nav(NavGo::StartingPiece(p.gear_index)),
        false => Go::Nav(NavGo::Entry(i)),
    };
    c.spawn(told(on, p.chosen, width, go)).with_children(|c| {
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
            let said = [
                (&p.starting_label, theme::GLOW),
                (&p.tempered, theme::TEXT),
                (&p.new, theme::GLOW),
            ];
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

fn set(c: &mut ChildSpawnerCommands, i: usize, e: &Entry, width: f32) {
    let color = if e.on { theme::TEXT } else { theme::MUTED };
    c.spawn(told(e.on, false, width, Go::Nav(NavGo::Entry(i))))
        .with_children(|c| {
            lines(c, |c| {
                c.spawn(text(e.name.clone(), theme::BODY, color));
                c.spawn(text(e.line.clone(), theme::NOTE, theme::MUTED));
            });
        });
}
