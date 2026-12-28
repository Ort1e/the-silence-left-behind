//! A chest: the relic found.

use super::{frame, scene};
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::state::Fight;
use crate::target::{Go, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::ChestView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = ChestView::of(&f.session) else {
        return;
    };
    scene::draw(c, f, &view.scene);
    scene::head(c, f).with_children(|c| {
        c.spawn(centered(view.title.clone(), theme::SCREEN, theme::GLOW));
    });
    let lines = match &view.relic {
        Some(r) => vec![
            (&r.name, theme::TITLE, theme::TEXT),
            (&r.text, theme::BODY, theme::TEXT),
            (&r.passive, theme::LABEL, theme::MUTED),
        ],
        None => vec![(&view.empty, theme::BODY, theme::TEXT)],
    };
    scene::foot(c, f).with_children(|c| {
        for (line, size, color) in lines {
            c.spawn(centered(line.clone(), size, color));
        }
    });
    frame::run_bar(c, f, icons);
    match view.relic {
        Some(r) => {
            let main = (r.take, Target::Screen(Go::Run(RunGo::TakeRelic)));
            let refuse = (r.leave, Target::Screen(Go::Run(RunGo::SkipRelic)));
            frame::action_bar_as(c, f, icons, refuse, Some(main));
        }
        None => frame::leave(c, f, icons),
    }
}
