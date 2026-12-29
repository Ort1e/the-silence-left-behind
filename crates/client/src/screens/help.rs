//! The help screen, opened from the options: every key and the controller's buttons side by side,
//! then what the pointer does (`state/help.rs`). Only read; Esc or its button goes back to the options.

use super::frame;
use crate::layout::help::{KEYS, PAD, POINTER};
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
    frame::base(c);
    let s = &f.session;
    let size = theme::SCREEN;
    c.spawn((
        place(crate::layout::frame::title_at()),
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(s.say(Help::Title), size, theme::selected()));
    let say = |h: Help| s.say(h);
    table(c, KEYS, say(Help::Keys), f.help_keys(), theme::BODY);
    table(c, PAD, say(Help::Controller), f.help_pad(), theme::BODY);
    c.spawn(panel::padded(POINTER)).with_children(|c| {
        c.spawn(text(say(Help::Pointer), theme::TITLE, theme::GLOW));
        for line in f.help_pointer() {
            c.spawn(text(line, theme::BODY, theme::MUTED));
        }
    });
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
