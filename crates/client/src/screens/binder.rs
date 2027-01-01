//! The gear screen, from the menu, as an open book.
//! The gear book opens on its cover, then its contents spread, then one traveler per double page.
//! The odd page holds the current loadout; the even page holds the pieces and sets. What is found is
//! the presenter's (`presenter::view::binder`).

use super::binder_pages::{loadout, pieces};
use super::book::{self, Part, Row};
use crate::input::scroll::Memory;
use crate::layout::binder::HEAD;
use crate::layout::sizes;
use crate::look::books::Volume;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::BookLocation;
use presenter::text::{Binder, Book};
use presenter::view::BinderView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let v = BinderView::of(&f.session);
    book::draw(c, (f, icons), &v.title, |c, part| match part {
        Part::Head => head(c, &v),
        Part::Contents => {
            let heading = f.session.say(Binder::Contents);
            book::contents(c, (icons, at), &heading, rows(f, &v));
        }
        Part::Left(i) => loadout(c, f, icons, &v, i, at),
        Part::Right(i) => pieces(c, icons, &v, i, at),
    });
}

/// The screen's title, and what the marks say.
fn head(c: &mut ChildSpawnerCommands, v: &BinderView) {
    let head = Node {
        flex_direction: FlexDirection::Column,
        row_gap: px(sizes::SPACE_XS),
        ..place(HEAD)
    };
    c.spawn((head, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            book::title(c, &v.title);
            c.spawn(text(v.hint.clone(), theme::NOTE, theme::MUTED));
            if v.at.is_some() {
                c.spawn(text(v.starting_hint.clone(), theme::NOTE, theme::GLOW));
            }
        });
}

/// The lines of the content table: one per traveler, with their portrait.
fn rows(f: &Fight, v: &BinderView) -> Vec<Row> {
    let mut rows = Vec::new();
    for (i, tab) in v.tabs.iter().enumerate() {
        rows.push(Row::Entry {
            name: f.session.say(Book::Entry {
                n: i + 1,
                name: tab.name.clone(),
            }),
            icon: Some(tab.portrait),
            new: tab.new,
            page: BookLocation::Page(i).numbers().0,
            target: Target::Screen(Volume::Gear.go(BookLocation::Page(i))),
        });
    }
    rows
}
