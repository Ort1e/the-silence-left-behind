//! The run's journal over every screen (L, or the Log button): a page of its lines, the buttons to turn
//! the pages. Its lines are English (`presenter::session::journal`).

use crate::layout::journal::{CONSOLE, PAGE, PHONE_PAGE};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::screens::frame;
use crate::state::Fight;
use crate::target::{Go, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Screen;
use presenter::session::journal::{self, RowKind};
use presenter::text::{Console, Journal};

/// The answers shown above the input line.
const SHOWN: usize = 6;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::overlay(c, f, icons, Go::Over(OverGo::Log));
    let s = &f.session;
    let hint = match s.screen {
        Screen::Fight => Journal::HintFight,
        _ => Journal::Hint,
    };
    // The hint is about keys: a phone has the buttons below.
    let hint = match f.layout.compact() {
        true => String::new(),
        false => s.say(hint),
    };
    frame::heading(c, f, &s.say(Journal::Title), &hint);
    let rows = f.log_rows();
    let (page, pages) = f.log_page();
    let area = f.layout.pick(PAGE, PHONE_PAGE);
    let mut lines = c.spawn(panel::padded(area));
    if f.layout.compact() {
        lines
            .entry::<Node>()
            .and_modify(|mut n| n.row_gap = px(2.0));
    }
    lines.with_children(|c| {
        if rows.is_empty() {
            c.spawn(text(s.say(Journal::Empty), theme::BODY, theme::MUTED));
        }
        for row in journal::page(&rows, f.page_rows(), page) {
            let (size, color) = match row.kind {
                RowKind::Title => (theme::LABEL, theme::selected()),
                RowKind::Line => (theme::NOTE, theme::TEXT),
                RowKind::PlayerTurn => (theme::NOTE, theme::player()),
                RowKind::EnemyTurn => (theme::NOTE, theme::ENEMY),
            };
            c.spawn((
                text(row.text.clone(), size, color),
                Node {
                    flex_shrink: 0.0,
                    ..default()
                },
            ));
        }
    });
    if !f.layout.compact() {
        console(c, f);
    }
    let older = (page > 0).then(|| {
        (
            s.say(Journal::Older),
            Target::Screen(Go::Over(OverGo::LogPage(page - 1))),
        )
    });
    let n = page + 1;
    let newer = (n < pages).then(|| {
        (
            s.say(Journal::Newer),
            Target::Screen(Go::Over(OverGo::LogPage(n))),
        )
    });
    let label = s.say(Journal::Page { n, all: pages });
    frame::pager(c, f, icons, (older, newer), &label);
}

/// The console: the last answers, then the line being typed.
fn console(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    c.spawn(panel::padded(CONSOLE)).with_children(|c| {
        let said = &s.console.said;
        if said.is_empty() {
            c.spawn(text(s.say(Console::Hint), theme::NOTE, theme::MUTED));
        }
        for line in said.iter().skip(said.len().saturating_sub(SHOWN)) {
            c.spawn(text(line.clone(), theme::NOTE, theme::TEXT));
        }
        c.spawn(text(
            format!("> {}_", s.console.input),
            theme::LABEL,
            theme::selected(),
        ));
    });
}
