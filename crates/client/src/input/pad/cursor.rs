//! The brackets around what a controller has focused, over everything: four thick corners, a shape
//! no state of a card has, so it never rests on color alone.

use super::Pad;
use crate::look::theme;
use crate::look::z;
use crate::{Step, place};
use bevy::prelude::*;

/// The frame of brackets around the focus.
#[derive(Component)]
pub struct Cursor;

/// Design pixels between the focused box and the brackets, their width, their arm length, and the
/// dark edge around them.
const AROUND: f32 = 5.0;
const THICK: f32 = 5.0;
const ARM: f32 = 24.0;
const EDGE: f32 = 2.0;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, draw.in_set(Step::Draw));
}

fn draw(pad: Res<Pad>, mut commands: Commands, mut ring: Query<(Entity, &mut Node), With<Cursor>>) {
    let wanted = pad.focus.filter(|_| pad.active);
    let wanted = wanted.map(|s| place(s.rect.inflate(AROUND + THICK / 2.0)));
    let Ok((e, mut node)) = ring.single_mut() else {
        if let Some(wanted) = wanted {
            commands
                .spawn((Cursor, wanted, GlobalZIndex(z::CURSOR), Pickable::IGNORE))
                .with_children(|p| {
                    // Dark under the white, so the brackets show on anything.
                    for corner in Corner::ALL {
                        p.spawn(bracket(corner, THICK + EDGE * 2.0, EDGE, Color::BLACK));
                    }
                    for corner in Corner::ALL {
                        p.spawn(bracket(corner, THICK, 0.0, theme::CURSOR));
                    }
                });
        }
        return;
    };
    match wanted {
        Some(w) => {
            if (node.left, node.top, node.width, node.height) != (w.left, w.top, w.width, w.height)
            {
                (node.left, node.top, node.width, node.height) = (w.left, w.top, w.width, w.height);
            }
        }
        None => commands.entity(e).despawn(),
    }
}

#[derive(Clone, Copy)]
enum Corner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    const ALL: [Corner; 4] = [
        Corner::TopLeft,
        Corner::TopRight,
        Corner::BottomLeft,
        Corner::BottomRight,
    ];
}

/// One L-shaped corner: a square with two borders, `out` design pixels past the frame.
fn bracket(corner: Corner, thick: f32, out: f32, color: Color) -> impl Bundle {
    let at_left = matches!(corner, Corner::TopLeft | Corner::BottomLeft);
    let at_top = matches!(corner, Corner::TopLeft | Corner::TopRight);
    let side = |on: bool| if on { px(-out) } else { Val::Auto };
    let width = |on: bool| if on { px(thick) } else { px(0.0) };
    (
        Node {
            position_type: PositionType::Absolute,
            left: side(at_left),
            right: side(!at_left),
            top: side(at_top),
            bottom: side(!at_top),
            width: px(ARM + out * 2.0),
            height: px(ARM + out * 2.0),
            border: UiRect {
                left: width(at_left),
                right: width(!at_left),
                top: width(at_top),
                bottom: width(!at_top),
            },
            ..default()
        },
        BorderColor::all(color),
        Pickable::IGNORE,
    )
}
