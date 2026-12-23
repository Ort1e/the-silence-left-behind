//! The banner across the middle of the board: whose turn it is, or a line of the enemy.

use super::Passing;
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::look::z;
use crate::motion::tween::Pose;
use crate::place;
use bevy::prelude::*;
use presenter::Icon;
use presenter::Voice;
use presenter::Who;
use presenter::text::Hud;

/// A line across the middle, in the color of `who`'s side, with `icon` beside it when there is one.
pub(super) fn banner(
    commands: &mut Commands,
    (icons, voice): (&Icons, Voice),
    (who, s, icon): (Who, Hud, Option<Icon>),
    (at, secs): (Vec2, f32),
) {
    let color = match who {
        Who::Player => theme::player(),
        Who::Enemy => theme::ENEMY,
    };
    let s = voice.say(s);
    let size = Vec2::new(520.0, 92.0);
    let side = match who {
        Who::Player => 1.0,
        Who::Enemy => -1.0,
    };
    let at_pose = |center| Pose {
        center,
        angle: 0.0,
        scale: 1.0,
    };
    let mut card = commands.spawn((
        Node {
            border: px(2.0).all(),
            border_radius: BorderRadius::all(px(14.0)),
            ..place(Rect::from_center_size(at, size))
        },
        BackgroundColor(theme::PANEL),
        BorderColor::all(color),
        Passing {
            from: at_pose(if super::super::reduced() {
                at
            } else {
                at + Vec2::new(0.0, 90.0 * side)
            }),
            to: at_pose(at),
            size,
            t: 0.0,
            secs,
            fade: true,
            hold: 0.7,
        },
        GlobalZIndex(z::BANNER),
        UiTransform::IDENTITY,
        Pickable::IGNORE,
    ));
    card.with_children(|c| {
        c.spawn((
            Node {
                width: percent(100.0),
                height: percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(14.0),
                ..default()
            },
            Shrink,
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            if let Some(icon) = icon {
                c.spawn(icons.node(icon, 46.0, color));
            }
            c.spawn(text(s, 38.0, color));
        });
    });
}
