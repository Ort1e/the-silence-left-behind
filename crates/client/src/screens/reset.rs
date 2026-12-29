//! Asks before the progression is erased.

use super::{column, frame, menu};
use crate::look::button::big;
use crate::look::theme::{self, text};
use crate::state::Fight;
use crate::target::{Go, NavGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Menu;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight) {
    let say = |m: Menu| f.session.say(m);
    frame::banner(c, &say(Menu::ResetTitle));
    c.spawn(column(crate::layout::frame::confirm_words()))
        .with_children(|c| {
            for s in [say(Menu::ResetErases), say(Menu::ResetFinal)] {
                c.spawn(text(s, theme::TITLE, theme::TEXT));
            }
        });
    let all = crate::layout::menu::area();
    let r = Rect {
        min: all.min + Vec2::Y * 200.0,
        ..all
    };
    menu::buttons(c, r, |c| {
        big(c, &say(Menu::Cancel), Target::Screen(Go::Nav(NavGo::Back)));
        big(
            c,
            &say(Menu::EraseAll),
            Target::Screen(Go::Nav(NavGo::Reset)),
        );
    });
}
