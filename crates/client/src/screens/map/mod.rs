//! The run map: the way to the boss, alone at its end, over the biome's scene. It scrolls, and opens on where
//! the run stands. In the run frame (`frame.rs`) without its Panel: RunBar, legend, DetailBox, ActionBar with
//! Back (the run menu: nothing to go back to here).

mod legend;
mod links;
pub(crate) mod nodes;

pub use legend::Legend;
pub use nodes::EnemyLabel;

use super::{frame, scene};
use crate::input::scroll::{self, Memory, Reveals, Scrollable, Sideways};
use crate::layout::map;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use nodes::Drawn;
use presenter::NodeRef;
use presenter::view::{self, MapView, SceneView};

/// How much of the biome's scene is hidden, for the nodes to read over it.
const VEIL: f32 = 0.6;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = MapView::of(&f.session) else {
        return;
    };
    let l = f.layout;
    scene::parts(c, l, &SceneView::of(&f.session, "map"));
    scene::veil(c, VEIL);
    frame::bar_strip(c, f);
    let size = l.pick(theme::HEADING_L, theme::BODY_L);
    c.spawn((
        Node {
            justify_content: JustifyContent::Center,
            ..place(map::title(l))
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(view.title.clone(), size, theme::GLOW));
    if let Some(intro) = view.intro.clone() {
        let size = l.pick(theme::BODY, theme::NOTE);
        c.spawn((
            Node {
                justify_content: JustifyContent::Center,
                ..place(map::intro(l))
            },
            Pickable::IGNORE,
            crate::look::shrink::Shrink,
        ))
        .with_child((
            text(intro, size, theme::MUTED),
            TextLayout::justify(Justify::Center),
        ));
    }
    legend::draw(c, f, icons);
    scrolled(c, f, icons, &view, at);
    frame::run_bar(c, f, icons);
    // Nothing to go back to: Back opens the run menu. The map has no main action.
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), None);
    if let Some(words) = view.give_up {
        let node = Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..place(map::hint(l))
        };
        c.spawn((node, crate::look::shrink::Shrink, Pickable::IGNORE))
            .with_child(text(
                words,
                l.pick(theme::LABEL, theme::SMALL),
                theme::MUTED,
            ));
    }
    // Last, over the nodes.
    super::fit_detail(super::detail_box(c, l), map::detail(l, false));
}

/// The map in its scrolled view, open on where the run stands.
fn scrolled(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    view: &MapView,
    memory: &Memory,
) {
    let l = f.layout;
    let floors = view.map.floors.len();
    let (size, area) = map::content(l, floors);
    let floor = view.path.last().map_or(0, |n| n.0);
    let offset = if memory.0 == scroll::map_key(&f.session) {
        memory.1
    } else {
        map::start(l, floor, floors)
    };
    let (overflow, position) = if l.compact() {
        (Overflow::scroll_x(), Vec2::new(offset, 0.0))
    } else {
        (Overflow::scroll_y(), Vec2::new(0.0, offset))
    };
    let mut window = c.spawn((
        Node {
            overflow,
            ..place(map::view(l))
        },
        ScrollPosition(position),
        Scrollable,
        Reveals,
        Pickable::IGNORE,
    ));
    if l.compact() {
        window.insert(Sideways);
    }
    window.with_children(|c| {
        let whole = Node {
            width: px(size.x),
            height: px(size.y),
            flex_shrink: 0.0,
            ..default()
        };
        c.spawn((whole, Pickable::IGNORE)).with_children(|c| {
            let drawn = Drawn {
                map: view.map,
                path: view.path,
                at: view.at,
                go: |n| Go::Run(RunGo::Node(n)),
                area,
                live: true,
            };
            nodes::draw(c, f, icons, &drawn);
        });
    });
    let window = window.id();
    if l.compact() {
        scroll::bar_under(c, map::view(l), window);
    } else {
        scroll::bar(c, map::view(l), window);
    }
}

pub fn about(f: &Fight, at: NodeRef) -> Option<[String; 3]> {
    view::node_about(&f.session, at)
}
