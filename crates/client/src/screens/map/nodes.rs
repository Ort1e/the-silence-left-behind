//! The nodes of a map: floors bottom to top. The links are in `links.rs`.

use crate::input::Clickable;
use crate::look::hit_box;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::{Map, NodeKind, NodeRef};

/// Height of an enemy label.
const LABEL: f32 = 26.0;
const CHEST: Color = Color::srgb(0.54, 0.42, 0.14);
const EVENT: Color = Color::srgb(0.47, 0.37, 0.68);
const REST: Color = Color::srgb(0.18, 0.49, 0.31);

/// A map to draw: the run's own, or one of a route.
pub(crate) struct Drawn<'a> {
    pub map: &'a Map,
    /// The enemy rank of each floor; none for a record.
    pub ranks: &'a [u32],
    /// The nodes visited, bottom first.
    pub path: &'a [NodeRef],
    /// Where the run stands, if it can go on from there.
    pub at: Option<NodeRef>,
    /// What picking a node does.
    pub go: fn(NodeRef) -> Go,
    /// The centers of the nodes lie in it.
    pub area: Rect,
    /// The run being played, not a record of one: what is ahead stands out, and only it is named.
    pub live: bool,
}

/// The halo of a node that can be picked: it beats.
#[derive(Component)]
pub struct Halo;

pub fn beat(time: Res<Time>, mut halos: Query<&mut BorderColor, With<Halo>>) {
    let alpha = 0.2 + 0.6 * crate::motion::pulse(time.elapsed_secs());
    for mut border in &mut halos {
        border.set_if_neq(BorderColor::all(theme::GLOW.with_alpha(alpha)));
    }
}

/// Where a node is drawn.
pub(super) fn center(area: Rect, map: &Map, at: NodeRef) -> Vec2 {
    let floors = map.floors.len().max(2) as f32;
    let width = map.width.max(1) as f32;
    let column = map.node(at).filter(|n| n.kind != NodeKind::Boss);
    let up = at.0 as f32 / (floors - 1.0);

    let across = column.map_or(0.5, |n| (n.column as f32 + 0.5) / width);
    area.min + area.size() * Vec2::new(across, 1.0 - up)
}

/// The radius of a node: the boss stands out, a fight or an event is a little smaller than a stop.
pub(super) fn radius(map: &Map, area: Rect, kind: NodeKind) -> f32 {
    let size = match kind {
        NodeKind::Boss => 56.0,
        NodeKind::Elite => 42.0,
        NodeKind::Event => 30.0,
        _ => 36.0,
    };
    // A wide map with many floors in a short area: the nodes shrink to stay apart.
    let gap = area.height() / (map.floors.len().max(2) - 1) as f32;
    size * (gap / 110.0).min(1.0)
}

/// The nodes the run can still come to.
fn ahead(map: &Map, path: &[NodeRef]) -> Vec<NodeRef> {
    let mut found: Vec<NodeRef> = match path.last() {
        Some(&at) => vec![at],
        None => (0..map.floors.first().map_or(0, Vec::len))
            .map(|i| (0, i))
            .collect(),
    };
    let mut seen = 0;
    while seen < found.len() {
        let at = found[seen];
        seen += 1;
        for &to in map.node(at).map_or(&[][..], |n| &n.next[..]) {
            if !found.contains(&(at.0 + 1, to)) {
                found.push((at.0 + 1, to));
            }
        }
    }
    found
}

/// The links, under the nodes, then the nodes.
pub(crate) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, run: &Drawn) {
    super::links::draw(c, f, run);
    let ahead = ahead(run.map, run.path);
    for (i, floor) in run.map.floors.iter().enumerate() {
        for j in 0..floor.len() {
            let lost = run.live && !ahead.contains(&(i, j));
            node(c, f, icons, run, ((i, j), lost));
        }
    }
}

/// A disc of radius `half` around `p`.
fn disc(p: Vec2, half: f32, border: f32) -> Node {
    Node {
        border: px(border).all(),
        border_radius: BorderRadius::all(px(half)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..place(Rect::from_center_size(p, Vec2::splat(2.0 * half)))
    }
}

fn node(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    run: &Drawn,
    (at, lost): (NodeRef, bool),
) {
    let Some(n) = run.map.node(at) else { return };
    let half = radius(run.map, run.area, n.kind);
    let p = center(run.area, run.map, at);
    let visited = run.path.contains(&at);
    let fill = if visited {
        theme::player().darker(0.2)
    } else if lost {
        fill(n.kind).mix(&theme::BACKGROUND, 0.6)
    } else {
        fill(n.kind)
    };
    let go = (run.go)(at);
    let open = f.can(go);
    let beats = run.live && open;
    if beats {
        c.spawn((
            disc(p, half + 7.0, 3.0),
            BorderColor::all(theme::GLOW),
            Halo,
            Pickable::IGNORE,
        ));
    }
    let edge = if open { theme::GLOW } else { theme::PANEL_EDGE };
    let ink = if lost && !visited {
        theme::MUTED.with_alpha(0.6)
    } else {
        theme::TEXT
    };
    c.spawn((
        disc(p, half, 2.0),
        BackgroundColor(fill),
        BorderColor::all(edge),
        crate::look::card::shadow(open.then_some(theme::GLOW)),
        hit_box::Edge(edge),
        Clickable(Target::Screen(go)),
    ))
    .with_child(icons.node(Icon::for_node(n.kind), half * 1.25, ink));
    if run.live && run.path.last() == Some(&at) {
        let small = 17.0;
        c.spawn((
            disc(p - Vec2::splat(half * 0.8), small, 2.0),
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::player()),
            Pickable::IGNORE,
        ))
        .with_child(icons.node(Icon::Person, small * 1.4, theme::TEXT));
    }
    // The rank of a fight still to come, as a number.
    let rank = run.ranks.get(at.0).copied().unwrap_or(0);
    let fought = n.kind.fights();
    if fought && rank > 0 && !lost && !visited {
        let small = 14.0 * theme::text_factor();
        let size = theme::NOTE;
        c.spawn((
            disc(p + Vec2::new(-half * 0.8, half * 0.8), small, 2.0),
            BackgroundColor(theme::PANEL),
            BorderColor::all(theme::TEXT),
            Pickable::IGNORE,
        ))
        .with_child(text(rank.to_string(), size, theme::TEXT));
    }
    let named = match n.kind {
        NodeKind::Boss => true,
        NodeKind::Fight | NodeKind::Elite => beats || !run.live,
        _ => false,
    };
    if named {
        let name = f.session.voice().enemy_of(&n.enemy);
        label(c, name, p + Vec2::new(half + 10.0, 0.0));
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
        NodeKind::Elite => theme::ENEMY.darker(0.4),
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
