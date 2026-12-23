//! The run map: the way to the boss, alone at its end. Drawn in the run frame (`frame.rs`): RunBar, Panel with the
//! legend and the DetailBox, ActionBar with Back (the run menu: nothing to go back to here).

mod legend;
pub(crate) mod nodes;

pub use nodes::EnemyLabel;

use super::frame;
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
use presenter::view::{self, MapView};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = MapView::of(&f.session) else {
        return;
    };
    let l = f.layout;
    frame::base(c, f);
    let size = l.pick(theme::HEADING_L, theme::BODY_L);
    c.spawn((
        Node {
            justify_content: JustifyContent::Center,
            ..place(map::title(l))
        },
        Pickable::IGNORE,
        crate::look::shrink::Shrink,
    ))
    .with_child(text(view.title, size, theme::GLOW));
    if let Some(intro) = view.intro {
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
    let drawn = Drawn {
        map: view.map,
        path: view.path,
        at: view.at,
        go: |n| Go::Run(RunGo::Node(n)),
        area: map::area,
    };
    nodes::draw(c, f, icons, &drawn);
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

pub fn about(f: &Fight, at: NodeRef) -> Option<[String; 3]> {
    view::node_about(&f.session, at)
}
