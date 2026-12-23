//! Something kept the game from going on.

use super::frame;
use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, NavGo, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::ErrorView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight) {
    let v = ErrorView::of(&f.session, f.error());
    frame::column(c, f).with_children(|c| {
        c.spawn(text(v.title, theme::SCREEN, theme::error()));
        c.spawn(text(v.message, theme::BODY, theme::TEXT));
        button(
            c,
            &v.to_menu,
            Target::Screen(Go::Nav(NavGo::Menu)),
            theme::TITLE,
        );
        button(
            c,
            &v.report,
            Target::Screen(Go::Over(OverGo::Report)),
            theme::TITLE,
        );
    });
}

/// Without the game data there is no session: a window with only the error.
pub fn error_window(message: String) -> impl Fn(&mut App) {
    move |app: &mut App| {
        let message = message.clone();
        theme::use_font(app);
        app.insert_resource(ClearColor(theme::BACKGROUND))
            .add_systems(Startup, move |mut commands: Commands| {
                commands.spawn(Camera2d);
                commands
                    .spawn(place(Rect::new(60.0, 60.0, 1400.0, 800.0)))
                    .with_child(text(message.clone(), theme::BODY, theme::error()));
            });
    }
}
