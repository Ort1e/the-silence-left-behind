//! How the game works (`data/help.ron`), as a book of the shelf: a cover, a contents spread, then a double page per
//! section, its title and the card a line names on the left, its lines on the right.

use super::book::{self, Part, Row};
use super::column;
use crate::input::Clickable;
use crate::input::scroll::{self, Memory};
use crate::layout::collection::HEAD;
use crate::look::books::Volume;
use crate::look::button::button;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::terms;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Book;
use presenter::view::{GuideLine, GuideView};
use presenter::{BookLocation, CardId, Destination, Voice};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let v = GuideView::of(&f.session);
    let voice = f.session.voice();
    book::draw(c, (f, icons), &v.title, |c, part| match part {
        Part::Head => {
            c.spawn(column(HEAD))
                .with_children(|c| book::title(c, &v.title));
        }
        Part::Contents => {
            let heading = f.session.say(Book::Contents);
            book::contents(c, (icons, at), &heading, rows(f, &v));
        }
        Part::Left(i) => {
            let Some(shown) = &v.page else { return };
            c.spawn(text(&shown.title, theme::HEADING, theme::PAGE_HEAD));
            terms::rules(c, voice, &shown.intro, false, (theme::BODY, theme::TEXT));
            // A box for the cards the lines name, where there are any.
            if shown.lines.iter().all(|l| l.cards.is_empty()) {
                return;
            }
            let key = scroll::guide_detail_key(i);
            book::viewport(
                c,
                key,
                at.get(key),
                (super::Detail, crate::look::detail_box::filling()),
            );
        }
        Part::Right(i) => {
            let Some(shown) = &v.page else { return };
            let key = scroll::guide_lines_key(i);
            book::scrollable(c, key, at.get(key), |c| {
                for line in &shown.lines {
                    rule(c, voice, line, &v.show_me);
                }
            });
        }
    });
}

/// The lines of the content table: the tutorial, replayed, then one per section.
fn rows(f: &Fight, v: &GuideView) -> Vec<Row> {
    let section = |(i, name): (usize, &String)| Row::Entry {
        name: f.session.say(Book::Entry {
            n: i + 1,
            name: name.clone(),
        }),
        icon: None,
        new: false,
        page: BookLocation::Page(i).numbers().0,
        target: Target::Screen(Volume::Help.go(BookLocation::Page(i))),
    };
    // First: the sections scroll, and it is what a new player looks for.
    let mut rows = vec![Row::Entry {
        name: v.tutorial.clone(),
        icon: Some(Destination::Tutorial.icon()),
        new: false,
        page: None,
        target: Target::Screen(Go::Nav(NavGo::Tutorial)),
    }];
    rows.extend(v.sections.iter().enumerate().map(section));
    rows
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

/// A card's name: pointing at it shows the card.
fn link(c: &mut ChildSpawnerCommands, card: CardId, name: &str) {
    c.spawn((
        Node {
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(8.0)),
            padding: UiRect::axes(px(12.0), px(5.0)),
            ..default()
        },
        BackgroundColor(theme::PAGE_CARD),
        BorderColor::all(theme::PAGE_EDGE),
        hit_box::Edge(theme::PAGE_EDGE),
        Clickable(Target::Screen(Go::Over(OverGo::Look(card)))),
    ))
    .with_child(text(name, theme::BODY, theme::TEXT));
}
