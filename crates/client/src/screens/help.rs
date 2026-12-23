//! The help screen, opened from the options: every key and the controller's buttons side by side,
//! then what the pointer does (`state/help.rs`). Only read; Esc or its button goes back to the options.
//! A phone has no keys: only what the pointer does, or the controller's once one is used.

use super::frame;
use crate::layout::help::{PHONE, WIDE};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Help;

/// Width of the keys' names.
const NAMES: f32 = 250.0;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::base(c, f);
    let s = &f.session;
    let places = f.layout.pick(&WIDE, &PHONE);
    let size = f.layout.pick(theme::SCREEN, theme::HEADING);
    c.spawn((
        place(crate::layout::frame::title_at(f.layout)),
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(s.say(Help::Title), size, theme::selected()));
    let say = |h: Help| s.say(h);
    if let Some((keys, pad)) = places.keys {
        table(c, keys, say(Help::Keys), f.help_keys(), theme::BODY);
        table(c, pad, say(Help::Controller), f.help_pad(), theme::BODY);
    }
    if places.keys.is_none() && f.controller {
        let title = say(Help::Controller);
        table(c, places.pointer, title, f.help_pad(), theme::SMALL);
    } else {
        c.spawn(panel::padded(places.pointer)).with_children(|c| {
            c.spawn(text(say(Help::Pointer), theme::TITLE, theme::GLOW));
            for line in f.help_pointer() {
                c.spawn(text(line, theme::BODY, theme::MUTED));
            }
        });
    }
    frame::action_bar(c, f, icons, Target::Screen(Go::Nav(NavGo::Back)), None);
}

/// A panel of names and what they do.
fn table(
    c: &mut ChildSpawnerCommands,
    r: Rect,
    title: String,
    lines: Vec<(String, String)>,
    size: f32,
) {
    let mut table = c.spawn(panel::padded(r));
    // Twelve lines on a phone: close together.
    if size < theme::BODY {
        table
            .entry::<Node>()
            .and_modify(|mut n| n.row_gap = px(2.0));
    }
    table.with_children(|c| {
        c.spawn(text(title, theme::TITLE, theme::GLOW));
        for (name, line) in lines {
            c.spawn((
                Node {
                    column_gap: px(16.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                c.spawn((
                    Node {
                        width: px(NAMES),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_child(text(name, size, theme::TEXT));
                let room = Node {
                    flex_shrink: 1.0,
                    ..default()
                };
                c.spawn((text(line, size, theme::MUTED), room));
            });
        }
    });
}
