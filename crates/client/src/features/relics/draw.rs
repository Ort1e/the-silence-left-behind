//! The run's relics over a screen of the run (the RunBar's chip): each one's name and text, only read.

use super::hud::relics;
use crate::layout::relics::{PAGE, PHONE_PAGE};
use crate::look::icons::Icons;
use crate::look::panel;
use crate::look::theme::{self, text};
use crate::screens::frame;
use crate::state::Fight;
use crate::target::{Go, OverGo};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::text::Hud;
use presenter::view;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    frame::overlay(c, f, icons, Go::Over(OverGo::Relics));
    let (s, voice) = (&f.session, f.session.voice());
    let found = relics(f);
    frame::heading(c, f, &s.say(Hud::RelicsCount { n: found.len() }), "");
    let mut list = c.spawn(panel::padded(f.layout.pick(PAGE, PHONE_PAGE)));
    list.entry::<Node>()
        .and_modify(|mut n| n.row_gap = px(14.0));
    list.with_children(|c| {
        for r in found {
            c.spawn(text(voice.relic(r), theme::TITLE, theme::TEXT));
            c.spawn(text(view::relic_text(voice, r), theme::BODY, theme::MUTED));
        }
    });
}
