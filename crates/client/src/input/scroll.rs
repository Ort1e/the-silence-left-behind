//! Scrolling: the wheel and a controller's stick move a `Scrollable` node (up and down, or across with `Sideways`);
//! its `Bar` thumb follows.
//! The layout clamps the position itself, so a system only adds to it.

use super::PointerAt;
use crate::{Playing, Step};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::input::gamepad::{Gamepad, GamepadAxis};
use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use presenter::nav::Sheet;
use std::collections::BTreeMap;

/// A node whose content scrolls, up and down unless it is `Sideways`.
#[derive(Component)]
pub struct Scrollable;

/// An explicit key for a scrollable panel, when a screen has more than one.
#[derive(Component)]
pub struct ScrollKey(pub usize);

/// A `Scrollable` whose place is not kept over a redraw: a panel beside a screen's own list.
#[derive(Component)]
pub struct Unremembered;

/// A `Scrollable` whose content scrolls left and right.
#[derive(Component)]
pub struct Sideways;

/// A `Scrollable` that moves to show what a controller's focus goes to.
#[derive(Component)]
pub struct Reveals;

/// What a controller's focus went to, to be brought in view.
#[derive(Resource, Default)]
pub struct Reveal(pub Option<Entity>);

/// Room kept around what is brought in view.
const MARGIN: f32 = 150.0;

/// A scrolled node, and whether it scrolls across.
type Scrolled = (&'static mut ScrollPosition, Has<Sideways>);

/// A scrollable panel, its explicit key, and its laid-out rectangle.
type ScrollInput = (
    &'static mut ScrollPosition,
    Has<Sideways>,
    Option<&'static ScrollKey>,
    &'static ComputedNode,
    &'static UiGlobalTransform,
);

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

/// The key of a book's content table.
pub const CONTENTS: usize = usize::MAX - 1;

/// The memory key of a run screen's own scrollable (a deck grid): distinct from the collection's
/// page numbers, the guide's sections and `OPTIONS`.
pub fn screen_key(s: presenter::Screen) -> usize {
    1000 + s as usize
}

/// The memory key of a traveler's page of the gear screen.
pub fn binder_key(page: usize) -> usize {
    3000 + page
}

/// The memory key of a traveler's loadout on the gear book's odd page.
pub fn binder_loadout_key(page: usize) -> usize {
    4000 + page
}

/// The memory key of a collection entry's detail on the odd page.
pub fn collection_detail_key(page: usize) -> usize {
    5000 + page * 2
}

/// The memory key of a collection entry's cards or lists on the even page.
pub fn collection_cards_key(page: usize) -> usize {
    5001 + page * 2
}

/// The memory key of a powers book entry's detail on the odd page.
pub fn powers_detail_key(page: usize) -> usize {
    6000 + page * 2
}

/// The memory key of a powers book entry's lists on the even page.
pub fn powers_cards_key(page: usize) -> usize {
    6001 + page * 2
}

/// The memory key of a help section's card detail on the odd page.
pub fn guide_detail_key(section: usize) -> usize {
    7000 + section * 2
}

/// The memory key of a help section's lines on the even page.
pub fn guide_lines_key(section: usize) -> usize {
    7001 + section * 2
}

/// The memory key of a run's map: a step on it opens it anew on where the run stands.
pub fn map_key(s: &presenter::Session) -> usize {
    let run = s.flow.run();
    2000 + run.map_or(0, |r| r.biome * 100 + r.path.len())
}

/// Where each panel was scrolled to, kept over a redraw. The first two fields are the legacy
/// current-panel values; the map keeps independent panels on the same screen.
#[derive(Resource, Default)]
pub struct Memory(pub usize, pub f32, BTreeMap<usize, f32>);

impl Memory {
    /// The saved offset of one explicitly keyed panel.
    pub fn get(&self, key: usize) -> f32 {
        self.2.get(&key).copied().unwrap_or(0.0)
    }

    fn set(&mut self, key: usize, position: f32) {
        self.0 = key;
        self.1 = position;
        self.2.insert(key, position);
    }
}

pub fn plugin(app: &mut App) {
    app.init_resource::<Memory>()
        .init_resource::<Reveal>()
        .add_systems(
            Update,
            (wheel, stick, reveal, follow)
                .chain()
                .after(Step::Input)
                .before(Step::Tick),
        );
}

/// The design-pixel rectangle of a laid-out UI node.
pub(crate) fn rect(n: &ComputedNode, g: &UiGlobalTransform) -> Rect {
    let k = n.inverse_scale_factor();
    Rect::from_center_size(g.translation * k, n.size() * k)
}

/// Unkeyed panels keep the legacy wheel behavior. A keyed panel is active only under the pointer;
/// without a pointer there is no panel to choose, so keyed panels stay still.
fn active(
    pointer: &PointerAt,
    key: Option<&ScrollKey>,
    node: &ComputedNode,
    transform: &UiGlobalTransform,
) -> bool {
    if key.is_none() {
        return true;
    }
    let Some(at) = pointer.0 else {
        return false;
    };
    rect(node, transform).contains(at)
}

fn wheel(
    pointer: Res<PointerAt>,
    mut wheel: MessageReader<MouseWheel>,
    mut q: Query<ScrollInput, With<Scrollable>>,
) {
    let turned: Vec2 = wheel
        .read()
        .map(|w| match w.unit {
            MouseScrollUnit::Line => -Vec2::new(w.x, w.y) * LINE,
            MouseScrollUnit::Pixel => -Vec2::new(w.x, w.y),
        })
        .sum();
    if turned != Vec2::ZERO {
        for (mut p, sideways, key, node, transform) in &mut q {
            if !active(&pointer, key, node, transform) {
                continue;
            }
            // A mouse has one wheel: it scrolls across too.
            if sideways {
                p.x = (p.x + turned.x + turned.y).max(0.0);
            } else {
                p.y = (p.y + turned.y).max(0.0);
            }
        }
    }
}

/// A controller's right stick: up reads what is above, down what is below; across, what is beside.
fn stick(
    pointer: Res<PointerAt>,
    pads: Query<&Gamepad>,
    time: Res<Time>,
    mut q: Query<ScrollInput, With<Scrollable>>,
) {
    const SPEED: f32 = 900.0;
    let pushed: Vec2 = pads
        .iter()
        .map(|p| {
            let axis = |a| p.get(a).unwrap_or(0.0);
            Vec2::new(
                axis(GamepadAxis::RightStickX),
                axis(GamepadAxis::RightStickY),
            )
        })
        .sum();
    let by = SPEED * time.delta_secs();
    for (mut p, sideways, key, node, transform) in &mut q {
        if !active(&pointer, key, node, transform) {
            continue;
        }
        if sideways && pushed.x.abs() >= 0.2 {
            p.x = (p.x + pushed.x * by).max(0.0);
        } else if !sideways && pushed.y.abs() >= 0.2 {
            p.y = (p.y - pushed.y * by).max(0.0);
        }
    }
}

/// How far to move along one axis for `at` to lie `MARGIN` inside `view`.
fn short(at: (f32, f32), view: (f32, f32)) -> f32 {
    (at.0 - MARGIN - view.0).min(0.0) + (at.1 + MARGIN - view.1).max(0.0)
}

/// Moves a `Reveals` list so that what the focus went to is well in view.
fn reveal(
    mut wanted: ResMut<Reveal>,
    parents: Query<&ChildOf>,
    boxes: Query<(&ComputedNode, &UiGlobalTransform)>,
    mut lists: Query<Scrolled, With<Reveals>>,
) {
    let Some(entity) = wanted.0.take() else {
        return;
    };
    let Some(list) = parents.iter_ancestors(entity).find(|&e| lists.contains(e)) else {
        return;
    };
    let (Ok(at), Ok(view)) = (boxes.get(entity), boxes.get(list)) else {
        return;
    };
    let max = (view.0.content_size() - view.0.size()) * view.0.inverse_scale_factor();
    let (at, view) = (rect(at.0, at.1), rect(view.0, view.1));
    if let Ok((mut p, sideways)) = lists.get_mut(list) {
        if sideways {
            let by = short((at.min.x, at.max.x), (view.min.x, view.max.x));
            p.x = (p.x + by).clamp(0.0, max.x.max(0.0));
        } else {
            let by = short((at.min.y, at.max.y), (view.min.y, view.max.y));
            p.y = (p.y + by).clamp(0.0, max.y.max(0.0));
        }
    }
}

/// What a bar follows: the last part says its place is not kept.
type Followed = (
    &'static ScrollPosition,
    &'static ComputedNode,
    Has<Sideways>,
    Has<Unremembered>,
    Option<&'static ScrollKey>,
);

/// The thumb's size and place along its track, from what is scrolled.
fn follow(
    scrolled: Query<Followed, With<Scrollable>>,
    mut thumbs: Query<(&Thumb, &mut Node)>,
    mut memory: ResMut<Memory>,
    fight: Res<Playing>,
) {
    for (Thumb(of), mut node) in &mut thumbs {
        let Ok((pos, c, sideways, unremembered, key)) = scrolled.get(*of) else {
            continue;
        };
        let along = |v: Vec2| if sideways { v.x } else { v.y };
        let (view, all) = (along(c.size), along(c.content_size));
        let on = all > view + 1.0;
        node.display = if on { Display::Flex } else { Display::None };
        if on {
            let k = c.inverse_scale_factor;
            let share = view / all;
            let size = percent(share * 100.0);
            let start = percent((along(pos.0) / (k * all)).clamp(0.0, 1.0 - share) * 100.0);
            if sideways {
                (node.width, node.left) = (size, start);
            } else {
                (node.height, node.top) = (size, start);
            }
        }
        if unremembered {
            continue;
        }
        let key = key.map_or_else(
            || {
                let s = &fight.0.session;
                // The panels of the books have keys of their own.
                if s.nav.has(Sheet::Options) {
                    OPTIONS
                } else {
                    match s.screen {
                        presenter::Screen::Map => map_key(s),
                        other => screen_key(other),
                    }
                }
            },
            |key| key.0,
        );
        memory.set(key, along(pos.0));
    }
}

/// The scroll bar: a track beside the area, its thumb shown only when there is something to scroll.
pub fn bar(c: &mut ChildSpawnerCommands, area: Rect, of: Entity) {
    let left = area.max.x + GAP;
    let track = Rect::new(left, area.min.y, left + BAR, area.max.y);
    let thumb = Node {
        width: percent(100.0),
        ..default()
    };
    spawn_bar(c, crate::place(track), thumb, of);
}

/// The scroll bar as a flex child beside a list that fills its parent (a book page), not at an absolute rect.
pub fn bar_in(c: &mut ChildSpawnerCommands, of: Entity) {
    let track = Node {
        width: px(BAR),
        ..default()
    };
    let thumb = Node {
        width: percent(100.0),
        ..default()
    };
    spawn_bar(c, track, thumb, of);
}

/// The bar of a `Sideways` area, under it.
pub fn bar_under(c: &mut ChildSpawnerCommands, area: Rect, of: Entity) {
    let track = Rect::new(
        area.min.x,
        area.max.y + GAP,
        area.max.x,
        area.max.y + GAP + BAR,
    );
    let thumb = Node {
        height: percent(100.0),
        ..default()
    };
    spawn_bar(c, crate::place(track), thumb, of);
}

fn spawn_bar(c: &mut ChildSpawnerCommands, track: Node, thumb: Node, of: Entity) {
    c.spawn((
        Node {
            border_radius: BorderRadius::all(px(BAR * 0.5)),
            ..track
        },
        BackgroundColor(crate::look::theme::PANEL_EDGE.with_alpha(0.25)),
        Pickable::IGNORE,
    ))
    .with_child((
        Node {
            position_type: PositionType::Absolute,
            border_radius: BorderRadius::all(px(BAR * 0.5)),
            ..thumb
        },
        BackgroundColor(crate::look::theme::MUTED),
        Thumb(of),
        Pickable::IGNORE,
    ));
}
