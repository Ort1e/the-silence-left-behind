//! The patch notes, over the menu: once after an update (what changed since), or every release from the version
//! button; a page at a time. The notes are the presenter's (`presenter::changelog`), in English.

use super::{column, frame};
use crate::input::scroll::{self, Scrollable};
use crate::layout::notes::{PAGE, PHONE_PAGE};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Lang;
use presenter::changelog::{Line, label, releases};
use presenter::text::Notes;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let s = &f.session;
    let notes = &s.pages.notes();
    let title = match notes.news {
        true => Notes::News {
            version: label(releases(), &notes.current),
        },
        false => Notes::Title,
    };
    let layout = f.layout;
    let top = Rect::new(160.0, 78.0, 1760.0, 166.0);
    let mut head = c.spawn(column(layout.pick(top, Rect::new(10.0, 4.0, 1160.0, 76.0))));
    if layout.compact() {
        head.entry::<Node>().and_modify(|mut n| n.row_gap = px(2.0));
    }
    head.with_children(|c| {
        let size = layout.pick(theme::SCREEN, theme::HEADING);
        c.spawn(text(s.say(title), size, theme::selected()));
        if s.lang() != Lang::En {
            c.spawn(text(s.say(Notes::InEnglish), theme::BODY, theme::MUTED));
        }
    });
    let pages = notes.pages();
    let at = notes.page.min(pages.len().saturating_sub(1));
    if let Some(page) = pages.get(at) {
        scroll_page(c, f, page);
    }
    let (older, newer) = if pages.len() > 1 {
        let before = (at > 0).then(|| {
            (
                s.say(Notes::Previous),
                Target::Screen(Go::Nav(NavGo::NotesPage(at - 1))),
            )
        });
        let after = (at + 1 < pages.len()).then(|| {
            (
                s.say(Notes::Next),
                Target::Screen(Go::Nav(NavGo::NotesPage(at + 1))),
            )
        });
        (before, after)
    } else {
        (None, None)
    };
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
    if pages.len() > 1 {
        let n = Notes::Page {
            n: at + 1,
            all: pages.len(),
        };
        frame::pager(c, f, icons, (older, newer), &s.say(n));
    }
}

/// One release's page: a panel that scrolls, with its bar beside it.
fn scroll_page(c: &mut ChildSpawnerCommands, f: &Fight, page: &presenter::changelog::Page) {
    let (s, layout) = (&f.session, f.layout);
    let full = layout.pick(PAGE, PHONE_PAGE);
    let area = Rect::new(
        full.min.x,
        full.min.y,
        full.max.x - scroll::BAR - scroll::GAP,
        full.max.y,
    );
    // A page that doesn't fit (a narrow window, a long line) scrolls: wheel or finger.
    let mut panel = c.spawn((panel::padded(area), Scrollable, ScrollPosition::default()));
    panel
        .entry::<Node>()
        .and_modify(|mut n| n.overflow = Overflow::scroll_y());
    let panel_id = panel.id();
    panel.with_children(|c| {
        c.spawn(text(
            s.voice().release_title(page.release),
            theme::HEADING,
            theme::TEXT,
        ));
        for line in page.lines {
            // A category stands out, an item is indented and bright, a paragraph muted.
            let (indent, color) = match line {
                Line::Heading(_) => (0.0, theme::selected()),
                Line::Item(_) => (24.0, theme::TEXT),
                Line::Text(_) => (0.0, theme::MUTED),
            };
            let node = Node {
                padding: UiRect::left(px(indent)),
                flex_shrink: 0.0,
                ..default()
            };
            c.spawn((node, Pickable::IGNORE))
                .with_child(text(line.text(), theme::BODY, color));
        }
    });
    scroll::bar(c, area, panel_id);
}
