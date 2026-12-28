//! The question bar, and the panel its words go to when there is room.

use super::{Panel, clear, panel};
use crate::Playing;
use crate::layout::Layout;
use crate::look::button::button;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::{Prompt, Tone};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;

pub(super) fn bar(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<Option<(Layout, Prompt)>>,
) {
    let p = fight.prompt();
    let layout = fight.layout;
    if shown.as_ref().is_some_and(|(l, s)| *l == layout && *s == p) {
        return;
    }
    clear(&mut commands, &panels, Panel::Bar);
    clear(&mut commands, &panels, Panel::Note);
    spawn_bar(&mut commands, layout, &p);
    *shown = Some((layout, p));
}

/// The bar as it shows `p`.
pub(crate) fn spawn_bar(commands: &mut Commands, layout: Layout, p: &Prompt) {
    let edge = match p.tone {
        Tone::Choose => theme::target(),
        Tone::Quiet if p.buttons.is_empty() => theme::PANEL_EDGE,
        _ => theme::GLOW,
    };
    let room = match p.tone {
        Tone::Answer => layout.answer_bar(),
        _ => layout.prompt_bar(),
    };
    // The words go to the left panel when there is room, the buttons stay in the bar.
    let note = layout.note_bar().filter(|_| !p.text.is_empty());
    let words_aside = note.is_some();
    if let Some(room) = note {
        commands
            .spawn((
                Panel::Note,
                Shrink,
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(10.0),
                    padding: UiRect::all(px(20.0)),
                    overflow: Overflow::clip(),
                    ..panel(room)
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(edge),
                GlobalZIndex(z::PROMPT_BAR),
                Pickable::IGNORE,
            ))
            .with_children(|c| spawn_words(c, p, true));
        if p.buttons.is_empty() {
            return;
        }
    }
    commands
        .spawn((
            Panel::Bar,
            Shrink,
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(14.0),
                overflow: Overflow::clip(),
                ..panel(room)
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(edge),
            GlobalZIndex(z::PROMPT_BAR),
        ))
        .with_children(|c| {
            if !words_aside {
                spawn_words(c, p, false);
            }
            let size = match p.tone {
                Tone::Answer => theme::NOTE,
                _ => theme::BODY_S,
            };
            for (label, target) in &p.buttons {
                button(c, label, *target, size);
            }
        });
}

/// The question and its detail. `aside`: in the large panel on the left, else in the thin bar.
fn spawn_words(c: &mut ChildSpawnerCommands, p: &Prompt, aside: bool) {
    let color = if p.error { theme::error() } else { theme::TEXT };
    let (main, detail) = if aside {
        (theme::BODY_L, theme::BODY)
    } else {
        // A long enemy step takes more lines, in smaller type.
        let main = if p.text.chars().count() > 110 {
            theme::SMALL
        } else {
            theme::BODY_S
        };
        (if p.detail.is_empty() { main } else { 15.0 }, theme::SMALL)
    };
    let column = Node {
        flex_direction: FlexDirection::Column,
        flex_shrink: 1.0,
        row_gap: px(if aside { 10.0 } else { 0.0 }),
        ..default()
    };
    c.spawn((column, Pickable::IGNORE)).with_children(|c| {
        c.spawn(text(p.text.clone(), main, color));
        if !p.detail.is_empty() {
            c.spawn(text(p.detail.clone(), detail, theme::MUTED));
        }
    });
}
