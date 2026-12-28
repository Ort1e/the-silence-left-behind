//! The panels a choice is made in: the card picker, the next power.

use super::{Panel, clear, panel};
use crate::Playing;
use crate::layout::Layout;
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::Choice;
use bevy::prelude::*;
use presenter::text::Ask;

pub(super) fn picker(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(usize, String, Layout)>,
) {
    let n = fight.picker().len();
    let question = fight.prompt().text;
    let layout = fight.layout;
    if shown.0 == n && (n == 0 || (shown.1 == question && shown.2 == layout)) {
        return;
    }
    *shown = (n, question.clone(), layout);
    clear(&mut commands, &panels, Panel::Picker);
    if n > 0 {
        commands
            .spawn((
                Panel::Picker,
                panel(layout.picker_panel(n)),
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::target()),
                GlobalZIndex(z::PROMPT_PICKER),
            ))
            .with_child(text(question, theme::BODY, theme::TEXT));
    }
}

pub(super) fn choices(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(Layout, Vec<Choice>)>,
) {
    let list = fight.choices();
    if shown.0 == fight.layout && shown.1 == list {
        return;
    }
    clear(&mut commands, &panels, Panel::Choices);
    if !list.is_empty() {
        let half = Vec2::new(330.0, 40.0 + 70.0 * list.len() as f32);
        let mid = fight.layout.screen() / 2.0;
        commands
            .spawn((
                Panel::Choices,
                Node {
                    flex_direction: FlexDirection::Column,
                    justify_content: JustifyContent::Center,
                    row_gap: px(8.0),
                    ..panel(Rect::from_corners(mid - half, mid + half))
                },
                BackgroundColor(theme::PANEL),
                BorderColor::all(theme::GLOW),
                GlobalZIndex(z::PROMPT_PICKER),
            ))
            .with_children(|c| {
                c.spawn(text(
                    fight.session.say(Ask::PickNextPowerTitle),
                    theme::TITLE,
                    theme::TEXT,
                ));
                for choice in &list {
                    button(c, &choice.title, choice.target, theme::BODY);
                    c.spawn(text(choice.text.clone(), theme::LABEL, theme::MUTED));
                }
            });
    }
    *shown = (fight.layout, list);
}
