//! The powers and relics book, from the menu's shelf: a cover, a contents
//! spread, then a page per list (the powers, the relics). It mirrors the collection book; what is seen is
//! the presenter's (`presenter::view::powers_book`).

use super::book::{self, Part, Row};
use super::collection::entries;
use super::column;
use crate::input::scroll::{self, Memory};
use crate::layout::collection::HEAD;
use crate::look::books::Volume;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::Target;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::BookLocation;
use presenter::text::{Book, Collection};
use presenter::view::{self, PowersView};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let all = view::powers_book(&f.session);
    book::draw(c, (f, icons), &all.title, |c, part| match part {
        Part::Head => {
            c.spawn(column(HEAD))
                .with_children(|c| book::title(c, &all.title));
        }
        Part::Contents => {
            let heading = f.session.say(Collection::Contents);
            book::contents(c, (icons, at), &heading, rows(f, &all));
        }
        Part::Left(i) => {
            let Some(p) = all.pages.get(i) else { return };
            c.spawn(text(p.name.clone(), theme::HEADING, theme::PAGE_HEAD));
            let key = scroll::powers_detail_key(i);
            book::viewport(
                c,
                key,
                at.get(key),
                (super::Detail, crate::look::detail_box::filling()),
            );
        }
        Part::Right(i) => {
            if let Some(p) = all.pages.get(i) {
                entries::list(c, p, at, scroll::powers_cards_key(i));
            }
        }
    });
}

/// The lines of the content table: one per list.
fn rows(f: &Fight, v: &PowersView) -> Vec<Row> {
    let row = |(i, p): (usize, &view::Page)| Row::Entry {
        name: f.session.say(Book::Entry {
            n: i + 1,
            name: p.name.clone(),
        }),
        icon: None,
        new: !p.new.is_empty(),
        page: BookLocation::Page(i).numbers().0,
        target: Target::Screen(Volume::Powers.go(BookLocation::Page(i))),
    };
    v.pages.iter().enumerate().map(row).collect()
}

/// Title, small line, text of a power or relic.
pub fn about(f: &Fight, i: usize) -> Option<[String; 3]> {
    let e = view::powers_entries(&f.session).into_iter().nth(i)?;
    Some([e.name, e.line, e.text])
}
