//! The collection, from the menu, as an open book: a cover, a contents spread with
//! a blank odd page, then one entry per double page. The odd page holds the title and focused detail; the
//! even page holds the cards by rarity or the power/relic lists. What is seen is the presenter's
//! (`presenter::view::collection`).

pub(crate) mod entries;
mod grid;

use super::book::{self, Part, Row};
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
use presenter::view::{self, CollectionView};

pub(super) const GAP: f32 = crate::input::scroll::GAP;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let all = view::collection(&f.session);
    book::draw(c, (f, icons), &all.title, |c, part| match part {
        Part::Head => head(c, &all),
        Part::Contents => {
            let heading = f.session.say(Collection::Contents);
            book::contents(c, (icons, at), &heading, rows(f, &all));
        }
        Part::Left(i) => {
            let Some(p) = all.pages.get(i) else { return };
            let title = p.title(&f.session);
            c.spawn(text(title, theme::HEADING, theme::PAGE_HEAD));
            let key = scroll::collection_detail_key(i);
            book::viewport(
                c,
                key,
                at.get(key),
                (super::Detail, crate::look::detail_box::filling()),
            );
        }
        Part::Right(i) => {
            let Some(p) = all.pages.get(i) else { return };
            match p.rows.is_empty() {
                true => entries::list(c, p, at, scroll::collection_cards_key(i)),
                false => grid::cards(c, f, icons, (i, p), at),
            }
        }
    });
}

/// The screen's title, the counts over all the cards, and the hint.
fn head(c: &mut ChildSpawnerCommands, all: &CollectionView) {
    let mut head = c.spawn(column(HEAD));
    // Tight lines: the hint stays above the book.
    let gap = 4.0;
    head.entry::<Node>()
        .and_modify(move |mut n| n.row_gap = px(gap));
    head.with_children(|c| {
        book::title(c, &all.title);
        let row = Node {
            column_gap: px(48.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            c.spawn(text(all.cards_seen.clone(), theme::BODY, theme::TEXT));
            c.spawn(text(all.flavors.clone(), theme::BODY, theme::TEXT));
        });
        c.spawn(text(all.hint.clone(), theme::NOTE, theme::MUTED));
    });
}

/// The lines of the content table: one per entry, the enemies under their own label.
fn rows(f: &Fight, v: &CollectionView) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut enemies = false;
    for (i, p) in v.pages.iter().enumerate() {
        if p.enemy && !enemies {
            enemies = true;
            rows.push(Row::Label(v.enemies.clone()));
        }
        let name = f.session.say(Book::Entry {
            n: i + 1,
            name: p.tab(&f.session),
        });
        rows.push(Row::Entry {
            name,
            icon: None,
            new: !p.new.is_empty(),
            page: BookLocation::Page(i).numbers().0,
            target: Target::Screen(Volume::Collection.go(BookLocation::Page(i))),
        });
    }
    rows
}
