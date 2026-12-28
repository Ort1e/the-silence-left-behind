//! The report over any screen: what it holds, the player's own words (wide only: a phone has no keyboard), Send,
//! Copy and Save file, how it went (`features/report/state.rs`). Esc or the button closes it.

use crate::layout::part::corners;
use crate::layout::report::{ABOUT, EXPORTS, MESSAGE, PHONE, RESULT};
use crate::look::button::big;
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::place;
use crate::screens::frame;
use crate::state::Fight;
use crate::target::{Go, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::nav::MESSAGE_MAX;
use presenter::text::Report;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::overlay(c, f, icons, Go::Over(OverGo::Report));
    let s = &f.session;
    let wide = [corners(160.0, 80.0, 1760.0, 170.0), ABOUT, EXPORTS, RESULT];
    let [title, about, exports, result] = f.layout.pick(wide, PHONE);
    let centered = |r: Rect| {
        (
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(20.0),
                ..place(r)
            },
            crate::look::shrink::Shrink,
            Pickable::IGNORE,
        )
    };
    c.spawn(centered(title)).with_child(text(
        s.say(Report::Title),
        theme::SCREEN,
        theme::selected(),
    ));
    c.spawn(panel::padded(about)).with_children(|c| {
        c.spawn(text(s.say(Report::Intro), theme::BODY_L, theme::TEXT));
        c.spawn(text(s.say(Report::Holds), theme::BODY, theme::MUTED));
    });
    if !f.layout.compact() {
        message(c, f);
    }
    c.spawn(centered(exports)).with_children(|c| {
        for (label, go) in [
            (Report::Send, Go::Over(OverGo::SendReport)),
            (Report::Copy, Go::Over(OverGo::CopyReport)),
            (Report::Save, Go::Over(OverGo::SaveReport)),
        ] {
            // As wide as each other.
            let cell = Node {
                flex_grow: 1.0,
                flex_basis: px(0.0),
                flex_direction: FlexDirection::Column,
                ..default()
            };
            c.spawn((cell, Pickable::IGNORE)).with_children(|c| {
                big(c, &s.say(label), Target::Screen(go));
            });
        }
    });
    if let Some((line, failed)) = f.export_line() {
        let color = if failed { theme::error() } else { theme::TEXT };
        c.spawn(centered(result))
            .with_child(text(line, theme::BODY_L, color));
    }
}

/// The box where the player writes: what is typed, or what to write while it is empty.
fn message(c: &mut ChildSpawnerCommands, f: &Fight) {
    let s = &f.session;
    let written = f
        .nav
        .report()
        .map(|p| p.message.as_str())
        .unwrap_or_default();
    let n = written.chars().count();
    let label = s.say(Report::Message {
        n,
        max: MESSAGE_MAX,
    });
    let (words, color) = if written.is_empty() {
        (s.say(Report::MessageHint), theme::MUTED)
    } else {
        // The caret, so that it is clear where the words go.
        (format!("{written}|"), theme::TEXT)
    };
    c.spawn(panel::padded(MESSAGE)).with_children(|c| {
        c.spawn(text(label, theme::BODY, theme::GLOW));
        c.spawn(text(words, theme::BODY, color));
    });
}
