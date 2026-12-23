//! A record opened: the player's result beside Mirror Bot's, and the way to watch it play.

use crate::look::button::button;
use crate::look::theme::{self, text};
use crate::screens::frame;
use crate::state::Fight;
use crate::target::{ChallengeGo, Go, NavGo, Route as Of, Target, Watch};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::ChallengeOverView;
use std::cmp::Ordering;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight) {
    let Some(v) = ChallengeOverView::of(&f.session, crate::VERSION) else {
        return;
    };
    frame::column(c, f).with_children(|c| {
        let size = f.layout.pick(theme::HERO, theme::SCREEN);
        c.spawn(text(v.title, size, theme::TEXT));
        let color = match v.outcome {
            Some(Ordering::Greater) => theme::selected(),
            Some(Ordering::Less) => theme::error(),
            _ => theme::MUTED,
        };
        if let Some(verdict) = v.verdict {
            c.spawn(text(verdict, theme::TITLE, color));
        }
        for line in v.results {
            c.spawn(text(line, theme::TITLE, theme::TEXT));
        }
        if let Some((line, _)) = &v.daily {
            c.spawn(text(line.clone(), theme::BODY, theme::MUTED));
        }
        for line in v.earned {
            c.spawn(text(line, theme::BODY, theme::selected()));
        }
        let row = Node {
            flex_wrap: FlexWrap::Wrap,
            justify_content: JustifyContent::Center,
            column_gap: px(16.0),
            row_gap: px(8.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            if let Some((_, label)) = v.daily {
                let go = Target::Screen(Go::Challenge(ChallengeGo::CopyDaily));
                button(c, &label, go, theme::TITLE);
            }
            if let Some(label) = v.watch {
                let go = Target::Screen(Go::Watch(Watch::Start));
                button(c, &label, go, theme::TITLE);
            }
            if let Some((side, label)) = v.route {
                let go = Target::Screen(Go::Route(Of::Of(side)));
                button(c, &label, go, theme::TITLE);
            }
            let go = Target::Screen(Go::Nav(NavGo::Back));
            button(c, &v.back, go, theme::TITLE);
        });
    });
}
