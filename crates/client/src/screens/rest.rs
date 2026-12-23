//! A rest site: rest, or swap a card (the deck, then the cards offered), then what it gave.

use super::{cards, frame};
use crate::input::scroll::Memory;
use crate::look::button::button;
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use presenter::Icon;
use presenter::view::RestView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = RestView::of(&f.session) else {
        return;
    };
    let done = matches!(view, RestView::Done { .. });
    let title = match &view {
        RestView::Card { title, card, verb } => {
            cards::draw_stop(c, cards::Shown { f, icons }, title, (card, *verb), at);
            return;
        }
        RestView::Choose { title, .. } | RestView::Done { title, .. } => title,
    };
    frame::base(c, f);
    frame::column(c, f).with_children(|c| {
        c.spawn(centered(title.clone(), theme::SCREEN, theme::player()));
        let size = f.layout.pick(130.0, 70.0);
        c.spawn(icons.node(Icon::Hearts, size, theme::player()));
        match &view {
            RestView::Done { gain, .. } => {
                c.spawn(centered(gain.clone(), theme::TITLE, theme::player()));
            }
            RestView::Choose { rest, prepare, .. } => {
                for ((label, does), go) in [(rest, RunGo::Rest), (prepare, RunGo::Prepare)] {
                    button(c, label, Target::Screen(Go::Run(go)), theme::TITLE);
                    c.spawn(centered(does.clone(), theme::BODY, theme::TEXT));
                }
            }
            RestView::Card { .. } => {}
        }
    });
    frame::run_bar(c, f, icons);
    if done {
        frame::leave(c, f, icons);
    } else {
        frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), None);
    }
}
