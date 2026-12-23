//! The nodes and their links: floors bottom to top, or left to right on a phone.

use crate::input::Clickable;
use crate::layout::Layout;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::view;
use presenter::{Map, NodeKind, NodeRef};

/// Where the nodes of a map are drawn, in a layout (`layout::route`'s, and `layout::map`'s).
pub(crate) type Area = fn(Layout) -> Rect;

/// Room beside the first and the last floor of a phone's map, for their names.
const PHONE_ENDS: f32 = 50.0;
/// Height of an enemy label.
const LABEL: f32 = 26.0;
/// Widest a phone's gets: under its node, never past the gap between two floors.
const PHONE_LABEL: f32 = 104.0;
pub(super) const CHEST: Color = Color::srgb(0.54, 0.42, 0.14);
pub(super) const EVENT: Color = Color::srgb(0.36, 0.28, 0.52);
pub(super) const REST: Color = Color::srgb(0.18, 0.49, 0.31);

/// A map to draw: the run's own, or one of a route.
pub(crate) struct Drawn<'a> {
    pub map: &'a Map,
    /// The nodes visited, bottom first.
    pub path: &'a [NodeRef],
    /// Where the run stands, if it can go on from there.
    pub at: Option<NodeRef>,
    /// What picking a node does.
    pub go: fn(NodeRef) -> Go,
    pub area: Area,
}

/// Where a node is drawn.
fn center(layout: Layout, area: Rect, map: &Map, at: NodeRef) -> Vec2 {
    let floors = map.floors.len().max(2) as f32;
    let width = map.width.max(1) as f32;
    let across = match map.node(at) {
        Some(n) if n.kind != NodeKind::Boss => (n.column as f32 + 0.5) / width,
        _ => 0.5,
    };
    let up = at.0 as f32 / (floors - 1.0);
    if layout.compact() {
        // The outer columns sit on the area's edges: a name fits between two rows.
        let across = match map.node(at) {
            Some(n) if n.kind != NodeKind::Boss && map.width > 1 => n.column as f32 / (width - 1.0),
            _ => 0.5,
        };
        let left = area.min.x + PHONE_ENDS;
        let x = left + up * (area.width() - 2.0 * PHONE_ENDS);
        return Vec2::new(x, area.min.y + across * area.height());
    }
    area.min + area.size() * Vec2::new(across, 1.0 - up)
}

/// The links, under the nodes, then the nodes.
pub(crate) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, run: &Drawn) {
    for (i, floor) in run.map.floors.iter().enumerate() {
        for (j, n) in floor.iter().enumerate() {
            for &to in &n.next {
                link(c, f, run, (i, j), (i + 1, to));
            }
        }
    }
    for (i, floor) in run.map.floors.iter().enumerate() {
        for j in 0..floor.len() {
            node(c, f, icons, run, (i, j));
        }
    }
}

fn link(c: &mut ChildSpawnerCommands, f: &Fight, run: &Drawn, from: NodeRef, to: NodeRef) {
    let taken = run.path.windows(2).any(|w| w[0] == from && w[1] == to);
    let next = run.at == Some(from) && f.can((run.go)(to));
    let (color, thick) = if taken {
        (theme::player(), 6.0)
    } else if next {
        (theme::GLOW, 4.0)
    } else {
        (theme::PANEL_EDGE, 3.0)
    };
    let (a, b) = (
        center(f.layout, (run.area)(f.layout), run.map, from),
        center(f.layout, (run.area)(f.layout), run.map, to),
    );
    let (mid, way) = ((a + b) / 2.0, b - a);
    // A node turns around its center.
    let half = Vec2::new(way.length(), thick) / 2.0;
    c.spawn((
        place(Rect::from_corners(mid - half, mid + half)),
        BackgroundColor(color),
        UiTransform::from_rotation(Rot2::radians(way.y.atan2(way.x))),
        Pickable::IGNORE,
    ));
}

fn node(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, run: &Drawn, at: NodeRef) {
    let Some(n) = run.map.node(at) else { return };
    let boss = n.kind == NodeKind::Boss;
    let (usual, big) = f.layout.pick((38.0, 56.0), (22.0, 30.0));
    let area = (run.area)(f.layout);
    // A wide map with many floors in a short area: the nodes shrink to stay apart.
    let gap = area.height() / (run.map.floors.len().max(2) - 1) as f32;
    let fit = if f.layout.compact() {
        1.0
    } else {
        (gap / (2.0 * usual + 4.0)).min(1.0)
    };
    let half = Vec2::splat(fit * if boss { big } else { usual });
    let p = center(f.layout, area, run.map, at);
    let fill = if run.path.contains(&at) {
        theme::player().darker(0.2)
    } else {
        fill(n.kind)
    };
    let go = (run.go)(at);
    let open = f.can(go);
    let edge = if open { theme::GLOW } else { theme::PANEL_EDGE };
    c.spawn((
        Node {
            border: px(3.0).all(),
            border_radius: BorderRadius::all(px(half.x)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..place(Rect::from_corners(p - half, p + half))
        },
        BackgroundColor(fill),
        BorderColor::all(edge),
        crate::look::card::shadow(open.then_some(theme::GLOW)),
        hit_box::Edge(edge),
        Clickable(Target::Screen(go)),
    ))
    .with_child(icons.node(Icon::for_node(n.kind), half.x * 1.1, theme::TEXT));
    if matches!(n.kind, NodeKind::Fight | NodeKind::Boss) {
        let name = view::enemy_name(&f.session, &n.enemy);
        if f.layout.compact() {
            let gap = (area.width() - 2.0 * PHONE_ENDS) / (run.map.floors.len().max(2) - 1) as f32;
            let width = PHONE_LABEL.min(gap - 2.0);
            under(c, name, p + Vec2::new(0.0, half.y + 1.0), width);
        } else {
            label(c, name, p + Vec2::new(half.x + 4.0, 0.0));
        }
    }
}

/// A node's colour, before it is on the path.
pub(super) fn fill(kind: NodeKind) -> Color {
    match kind {
        NodeKind::Boss => theme::ENEMY.darker(0.25),
        NodeKind::Chest => CHEST,
        NodeKind::Rest => REST,
        NodeKind::Event | NodeKind::Reminder => EVENT,
        NodeKind::Fight => theme::CARD,
    }
}

/// The enemy of a node.
#[derive(Component)]
pub struct EnemyLabel;

fn tag(node: Node) -> impl Bundle {
    (
        EnemyLabel,
        crate::look::shrink::Shrink,
        node,
        BackgroundColor(theme::PANEL.with_alpha(0.9)),
        Pickable::IGNORE,
    )
}

/// The enemy's name, right of its node, over the links.
fn label(c: &mut ChildSpawnerCommands, name: String, left: Vec2) {
    let top = left.y - LABEL / 2.0;
    c.spawn(tag(Node {
        position_type: PositionType::Absolute,
        left: px(left.x),
        top: px(top),
        height: px(LABEL),
        padding: UiRect::horizontal(px(6.0)),
        align_items: AlignItems::Center,
        border_radius: BorderRadius::all(px(6.0)),
        ..default()
    }))
    .with_child((text(name, theme::NOTE, theme::TEXT), TextLayout::no_wrap()));
}

/// A phone's, under its node: a long name takes two lines.
fn under(c: &mut ChildSpawnerCommands, name: String, top: Vec2, width: f32) {
    let left = top.x - width / 2.0;
    c.spawn(tag(Node {
        position_type: PositionType::Absolute,
        left: px(left),
        top: px(top.y),
        width: px(width),
        // Two lines of the normal size: a larger text shrinks to them.
        height: px(2.0 * theme::SMALL * 1.25),
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(6.0)),
        ..default()
    }))
    .with_child((
        text(name, theme::SMALL, theme::TEXT),
        TextLayout::justify(Justify::Center),
    ));
}
