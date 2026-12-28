//! The end of the fight: the word, over its scene, and what comes next.

use super::{Panel, clear, panel};
use crate::fight::outcome_scene;
use crate::layout::Layout;
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::state::Fight;
use crate::target::{Go, RunGo, Target};
use crate::{Playing, place};
use bevy::prelude::*;
use presenter::Outcome;
use presenter::text::{Ask, Hud};

fn outcome(f: &Fight) -> Option<Outcome> {
    let shown = f.screen().is_none() && !f.end_dismissed && !f.playback.playing();
    (shown && !f.session.mirror.watching() && !f.session.tutorialing())
        .then(|| f.session.bout.table()?.outcome())
        .flatten()
}

pub(super) fn end(
    fight: Res<Playing>,
    mut commands: Commands,
    panels: Query<(Entity, &Panel)>,
    mut shown: Local<(Layout, Option<Outcome>)>,
) {
    let now = outcome(&fight);
    if *shown == (fight.layout, now) {
        return;
    }
    *shown = (fight.layout, now);
    clear(&mut commands, &panels, Panel::End);
    let Some(o) = now else { return };
    let (title, color) = match o {
        Outcome::Won => (fight.session.say(Ask::Victory), theme::selected()),
        Outcome::Lost => (fight.session.say(Ask::Defeat), theme::error()),
    };
    outcome_scene::spawn(&mut commands, &fight, o).insert(Panel::End);
    // Under the subject of the scene.
    let mid = crate::layout::event::foot(fight.layout).center();
    let half = Vec2::new(360.0, 90.0);
    // A run's fight goes on by itself: only the word, and a click skips the wait.
    if fight.session.ends_by_itself() {
        let skip = Target::Screen(Go::Run(RunGo::Continue));
        let node = Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..place(Rect::from_corners(mid - half, mid + half))
        };
        commands
            .spawn((Panel::End, node, GlobalZIndex(z::PROMPT_END)))
            .with_children(|c| button(c, &title, skip, theme::SCREEN));
        return;
    }
    commands
        .spawn((
            Panel::End,
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                row_gap: px(20.0),
                ..panel(Rect::from_corners(mid - half, mid + half))
            },
            BackgroundColor(theme::PANEL),
            BorderColor::all(color),
            GlobalZIndex(z::PROMPT_END),
        ))
        .with_children(|c| {
            c.spawn(text(title, theme::SCREEN, color));
            c.spawn((
                Node {
                    column_gap: px(12.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|c| {
                for (label, target) in fight.end_buttons() {
                    button(c, &label, target, theme::BODY);
                }
                button(
                    c,
                    &fight.session.say(Hud::LookAtBoard),
                    Target::LookAtBoard,
                    theme::BODY,
                );
            });
        });
}
