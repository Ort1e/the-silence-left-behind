//! The end of a run.

use super::frame;
use crate::look::icons::Icons;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use presenter::view::RunOverView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = RunOverView::of(&f.session) else {
        return;
    };
    let color = match view.won {
        true => theme::selected(),
        false => theme::error(),
    };
    frame::base(c, f);
    frame::column(c, f).with_children(|c| {
        let size = f.layout.pick(theme::HERO, theme::SCREEN);
        c.spawn(text(view.title, size, color));
        if let Some(says) = view.unlocked {
            c.spawn(text(says, theme::TITLE, theme::selected()));
        }
        if let Some(line) = view.remembered {
            c.spawn(text(line, theme::TITLE, theme::MUTED));
        }
        for card in view.cards {
            c.spawn(text(card.name, theme::BODY, theme::TEXT));
            c.spawn(text(card.flavor, theme::BODY, theme::MUTED));
        }
    });
    frame::run_bar(c, f, icons);
    let to_menu = (view.to_menu, Target::Screen(Go::Nav(NavGo::Menu)));
    frame::action_bar(
        c,
        f,
        icons,
        Target::Screen(Go::Over(OverGo::RunMenu)),
        Some(to_menu),
    );
}
