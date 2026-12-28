//! A rest site: rest, or swap a card (the deck, then the cards offered), then what it gave.

use super::{cards, frame, scene};
use crate::input::scroll::Memory;
use crate::layout::sizes;
use crate::look::button::button;
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::RestView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = RestView::of(&f.session) else {
        return;
    };
    let done = matches!(view, RestView::Done { .. });
    let (picture, title) = match &view {
        RestView::Card { title, card, verb } => {
            cards::draw_stop(c, cards::Shown { f, icons }, title, (card, *verb), at);
            return;
        }
        RestView::Choose { scene, title, .. } | RestView::Done { scene, title, .. } => {
            (scene, title)
        }
    };
    scene::draw(c, f, picture);
    scene::head(c, f).with_children(|c| {
        c.spawn(centered(title.clone(), theme::SCREEN, theme::player()));
    });
    scene::foot(c, f).with_children(|c| match &view {
        RestView::Done { gain, .. } => {
            c.spawn(centered(gain.clone(), theme::TITLE, theme::player()));
        }
        RestView::Choose { rest, prepare, .. } => {
            c.spawn((row(f), Pickable::IGNORE)).with_children(|c| {
                for ((label, does), go) in [(rest, RunGo::Rest), (prepare, RunGo::Prepare)] {
                    c.spawn((half(f), Pickable::IGNORE)).with_children(|c| {
                        button(c, label, Target::Screen(Go::Run(go)), theme::TITLE);
                        c.spawn(centered(does.clone(), theme::BODY, theme::TEXT));
                    });
                }
            });
        }
        RestView::Card { .. } => {}
    });
    frame::run_bar(c, f, icons);
    if done {
        frame::leave(c, f, icons);
    } else {
        frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), None);
    }
}

/// The two choices side by side.
fn row(f: &Fight) -> Node {
    Node {
        column_gap: px(f.layout.pick(sizes::SPACE_L * 4.0, sizes::SPACE_L)),
        ..default()
    }
}

/// A choice: its button over what it does.
fn half(f: &Fight) -> Node {
    Node {
        width: px(f.layout.pick(520.0, 360.0)),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(sizes::SPACE_S),
        ..default()
    }
}
