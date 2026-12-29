//! The run map: the way to the boss, alone at its end, over the biome's scene. It scrolls, and opens on where
//! the run stands. In the run frame (`frame.rs`) without its Panel: RunBar, legend, DetailBox, ActionBar with
//! Back (the run menu: nothing to go back to here), and the traveler's page while a point waits.

mod legend;
mod links;
pub(crate) mod nodes;

pub use legend::Legend;
pub use nodes::EnemyLabel;

use super::{frame, scene};
use crate::input::scroll::{self, Memory, Reveals, Scrollable};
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
    scene::parts(c, &SceneView::of(&f.session, "map"));
    scene::veil(c, VEIL);
    frame::bar_strip(c);
    let size = theme::HEADING_L;
    c.spawn((
        Node {
            justify_content: JustifyContent::Center,
            ..place(map::title())
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(view.title.clone(), size, theme::GLOW));
    if let Some(intro) = view.intro.clone() {
        let size = theme::BODY;
        c.spawn((
            Node {
                justify_content: JustifyContent::Center,
                ..place(map::intro())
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
    // Nothing to go back to: Back opens the run menu. A main button only while a point waits.
    let traveler = Target::Screen(Go::Run(RunGo::Traveler));
    let main = view.traveler.map(|words| (words, traveler));
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), main);
    if let Some(words) = view.first_hint.or(view.give_up) {
        let node = Node {
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..place(map::hint())
        };
        c.spawn((node, crate::look::shrink::Shrink, Pickable::IGNORE))
            .with_child(text(words, theme::LABEL, theme::MUTED));
    }
    // Last, over the nodes.
    super::detail_box(c);
}

/// The map in its scrolled view, open on where the run stands.
fn scrolled(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    view: &MapView,
    memory: &Memory,
) {
    let floors = view.map.floors.len();
    let (size, area) = map::content(floors);
    let floor = view.path.last().map_or(0, |n| n.0);
    let offset = if memory.0 == scroll::map_key(&f.session) {
        memory.1
    } else {
        map::start(floor, floors)
    };
    let (overflow, position) = (Overflow::scroll_y(), Vec2::new(0.0, offset));
    let mut window = c.spawn((
        Node {
            overflow,
            ..place(map::view())
        },
        ScrollPosition(position),
        Scrollable,
        Reveals,
        Pickable::IGNORE,
    ));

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
                ranks: &view.ranks,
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
    scroll::bar(c, map::view(), window);
}

pub fn about(f: &Fight, at: NodeRef) -> Option<[String; 3]> {
    view::node_about(&f.session, at)
}
