//! The end of a run.

use super::{frame, scene, unlocked};
use crate::layout::sizes;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::RunOverView;

/// Cards remembered, one above the other.
const COLUMN: usize = 3;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = RunOverView::of(&f.session) else {
        return;
    };
    let color = match view.won {
        true => theme::selected(),
        false => theme::error(),
    };
    scene::draw(c, &view.scene);
    let size = theme::HERO;
    scene::head(c).with_children(|c| {
        c.spawn(text(view.title, size, color));
        c.spawn((
            text(view.line, theme::TITLE, theme::TEXT),
            TextLayout::justify(Justify::Center),
        ));
    });
    scene::foot(c).with_children(|c| {
        for says in view.unlocked {
            c.spawn(text(says, theme::TITLE, theme::selected()));
        }
        if let Some(line) = view.remembered {
            c.spawn(text(line, theme::TITLE, theme::MUTED));
        }
        c.spawn(Node {
            column_gap: px(sizes::SPACE_L),
            ..default()
        })
        .with_children(|c| {
            for cards in view.cards.chunks(COLUMN) {
                c.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(sizes::SPACE_XS),
                    ..default()
                })
                .with_children(|c| {
                    for card in cards {
                        c.spawn(text(card.name.clone(), theme::BODY, theme::TEXT));
                        c.spawn(text(card.flavor.clone(), theme::BODY, theme::MUTED));
                    }
                });
            }
        });
    });
    if let Some(met) = &view.met {
        unlocked::arrival(c, icons, met);
    }
    frame::run_bar(c, f, icons);
    frame::look_at_board(c, f);
    let to_menu = (view.to_menu, Target::Screen(Go::Nav(NavGo::Menu)));
    frame::action_bar(
        c,
        f,
        icons,
        Target::Screen(Go::Over(OverGo::RunMenu)),
        Some(to_menu),
    );
}
