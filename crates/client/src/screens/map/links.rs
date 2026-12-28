//! The dotted ways between the nodes.

use super::nodes::{Drawn, center, radius};
use crate::look::theme;
use crate::place;
use crate::state::Fight;
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::NodeRef;

/// Room left between a node and the first dot of its link.
const CLEAR: f32 = 9.0;

pub(super) fn draw(c: &mut ChildSpawnerCommands, f: &Fight, run: &Drawn) {
    for (i, floor) in run.map.floors.iter().enumerate() {
        for (j, n) in floor.iter().enumerate() {
            for &to in &n.next {
                link(c, f, run, (i, j), (i + 1, to));
            }
        }
    }
}

fn link(c: &mut ChildSpawnerCommands, f: &Fight, run: &Drawn, from: NodeRef, to: NodeRef) {
    let (Some(start), Some(end)) = (run.map.node(from), run.map.node(to)) else {
        return;
    };
    let taken = run.path.windows(2).any(|w| w[0] == from && w[1] == to);
    let next = run.at == Some(from) && f.can((run.go)(to));
    let (color, size) = if taken {
        (theme::player(), f.layout.pick(11.0, 8.0))
    } else if next {
        (theme::GLOW, f.layout.pick(9.0, 7.0))
    } else {
        (theme::PANEL_EDGE, f.layout.pick(7.0, 5.0))
    };
    let a = center(f.layout, run.area, run.map, from);
    let b = center(f.layout, run.area, run.map, to);
    let way = (b - a).normalize_or_zero();
    // A route's map is tight: its dots come closer to the nodes.
    let clear = if run.live { CLEAR } else { CLEAR / 2.0 };
    let first = radius(f.layout, run.map, run.area, start.kind) + clear;
    let last = a.distance(b) - radius(f.layout, run.map, run.area, end.kind) - clear;
    let room = (last - first).max(0.0);
    // Evenly spread from one node to the other.
    let gaps = (room / f.layout.pick(18.0, 13.0)).round().max(1.0);
    for k in 0..=gaps as usize {
        let p = a + way * (first + room * k as f32 / gaps);
        c.spawn((
            Node {
                border_radius: BorderRadius::all(px(size / 2.0)),
                ..place(Rect::from_center_size(p, Vec2::splat(size)))
            },
            BackgroundColor(color),
            Pickable::IGNORE,
        ));
    }
}
