//! Scrolling: the wheel and a finger's drag move a `Scrollable` node; its `Bar` thumb follows.
//! The layout clamps the position itself, so a system only adds to it.

use crate::Playing;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input::gamepad::{Gamepad, GamepadAxis};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;

/// A node whose content scrolls up and down.
#[derive(Component)]
pub struct Scrollable;

/// The thumb of a scrollable's bar; the bar's track is its parent (`track`, `thumb`).
#[derive(Component)]
pub struct Thumb(pub Entity);

/// The room between a scrolled area and its bar.
pub const GAP: f32 = 8.0;
/// Design pixels a wheel line moves.
const LINE: f32 = 60.0;
/// The bar's width, in design pixels.
pub const BAR: f32 = 10.0;

/// The options have one scrollable panel, so they use their own key rather than a page number.
pub const OPTIONS: usize = usize::MAX;

/// The memory key of a run screen's own scrollable (a deck grid): distinct from the collection's
/// page numbers, the guide's sections and `OPTIONS`.
pub fn screen_key(s: presenter::Screen) -> usize {
    1000 + s as usize
}

/// Where the page was scrolled to, kept over a redraw: `(page or help section, y)`.
#[derive(Resource, Default)]
pub struct Memory(pub usize, pub f32);

pub fn plugin(app: &mut App) {
    app.init_resource::<Memory>()
        .add_systems(Update, (wheel, drag, stick, follow).chain());
}

fn wheel(
    mut wheel: MessageReader<MouseWheel>,
    mut q: Query<&mut ScrollPosition, With<Scrollable>>,
) {
    let dy: f32 = wheel
        .read()
        .map(|w| match w.unit {
            MouseScrollUnit::Line => -w.y * LINE,
            MouseScrollUnit::Pixel => -w.y,
        })
        .sum();
    if dy != 0.0 {
        for mut p in &mut q {
            p.y = (p.y + dy).max(0.0);
        }
    }
}

/// A controller's right stick: up reads what is above, down what is below.
fn stick(
    pads: Query<&Gamepad>,
    time: Res<Time>,
    mut q: Query<&mut ScrollPosition, With<Scrollable>>,
) {
    const SPEED: f32 = 900.0;
    let y: f32 = pads
        .iter()
        .map(|p| p.get(GamepadAxis::RightStickY).unwrap_or(0.0))
        .sum();
    if y.abs() < 0.2 {
        return;
    }
    for mut p in &mut q {
        p.y = (p.y - y * SPEED * time.delta_secs()).max(0.0);
    }
}

/// A finger dragged up moves the content up.
fn drag(
    mut touches: MessageReader<TouchInput>,
    scale: Res<UiScale>,
    mut last: Local<Vec<(u64, Vec2)>>,
    mut q: Query<&mut ScrollPosition, With<Scrollable>>,
) {
    for t in touches.read() {
        match t.phase {
            TouchPhase::Started => last.push((t.id, t.position)),
            TouchPhase::Moved => {
                if let Some((_, at)) = last.iter_mut().find(|(id, _)| *id == t.id) {
                    let dy = (at.y - t.position.y) / scale.0.max(0.01);
                    *at = t.position;
                    for mut p in &mut q {
                        p.y = (p.y + dy).max(0.0);
                    }
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => last.retain(|(id, _)| *id != t.id),
        }
    }
}

/// The thumb's size and place along its track, from what is scrolled.
fn follow(
    scrolled: Query<(&ScrollPosition, &ComputedNode), With<Scrollable>>,
    mut thumbs: Query<(&Thumb, &mut Node)>,
    mut memory: ResMut<Memory>,
    fight: Res<Playing>,
) {
    for (Thumb(of), mut node) in &mut thumbs {
        let Ok((pos, c)) = scrolled.get(*of) else {
            continue;
        };
        let (view, all) = (c.size.y, c.content_size.y);
        let on = all > view + 1.0;
        node.display = if on { Display::Flex } else { Display::None };
        if on {
            let k = c.inverse_scale_factor;
            let share = view / all;
            node.height = percent(share * 100.0);
            let top = (pos.y / (k * all)).clamp(0.0, 1.0 - share);
            node.top = percent(top * 100.0);
        }
        let s = &fight.0.session;
        memory.0 = match s.screen {
            presenter::Screen::Guide => s.pages.guide().section,
            presenter::Screen::Options => OPTIONS,
            presenter::Screen::Collection => s.pages.collection_page(),
            other => screen_key(other),
        };
        memory.1 = pos.y;
    }
}

/// The scroll bar: a track beside the area, its thumb shown only when there is something to scroll.
pub fn bar(c: &mut ChildSpawnerCommands, area: Rect, of: Entity) {
    let track = Rect::new(
        area.max.x + GAP,
        area.min.y,
        area.max.x + GAP + BAR,
        area.max.y,
    );
    c.spawn((
        Node {
            border_radius: BorderRadius::all(px(BAR * 0.5)),
            ..crate::place(track)
        },
        BackgroundColor(crate::look::theme::PANEL_EDGE.with_alpha(0.25)),
        Pickable::IGNORE,
    ))
    .with_child((
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.0),
            border_radius: BorderRadius::all(px(BAR * 0.5)),
            ..default()
        },
        BackgroundColor(crate::look::theme::MUTED),
        Thumb(of),
        Pickable::IGNORE,
    ));
}
