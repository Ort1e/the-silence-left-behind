//! The patch notes, over the menu: once after an update (what changed since), or every release from the version
//! button; one list, scrolled. The notes are the presenter's (`presenter::changelog`), in English.

use super::{column, frame};
use crate::input::scroll::{self, Memory, Scrollable};
use crate::layout::notes::{PAGE, PHONE_PAGE};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::changelog::{Line, Release, label, releases};
use presenter::text::Notes;
use presenter::{Lang, Screen};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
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
    scroll_notes(c, f, &notes.releases, at);
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
}

/// Every release listed, one under the other: a panel that scrolls, with its bar beside it.
fn scroll_notes(c: &mut ChildSpawnerCommands, f: &Fight, releases: &[&Release], at: &Memory) {
    let (s, layout) = (&f.session, f.layout);
    let full = layout.pick(PAGE, PHONE_PAGE);
    let area = Rect::new(
        full.min.x,
        full.min.y,
        full.max.x - scroll::BAR - scroll::GAP,
        full.max.y,
    );
    let key = scroll::screen_key(Screen::Notes);
    let top = if at.0 == key { at.1 } else { 0.0 };
    let mut panel = c.spawn((
        panel::scrolling(area),
        Scrollable,
        ScrollPosition(Vec2::new(0.0, top)),
    ));
    let panel_id = panel.id();
    panel.with_children(|c| {
        for (i, release) in releases.iter().enumerate() {
            let apart = Node {
                margin: UiRect::top(px(if i == 0 { 0.0 } else { 32.0 })),
                flex_shrink: 0.0,
                ..default()
            };
            c.spawn((apart, Pickable::IGNORE)).with_child(text(
                s.voice().release_title(release),
                theme::HEADING,
                theme::TEXT,
            ));
            for line in &release.lines {
                lines(c, line);
            }
        }
    });
    scroll::bar(c, area, panel_id);
}

/// A category stands out, an item is indented and bright, a paragraph muted.
fn lines(c: &mut ChildSpawnerCommands, line: &Line) {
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
