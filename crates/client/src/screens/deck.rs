//! The run's deck over the map, a stop of the run or a run fight: only read, a card's text on hover
//! (or a long press). The reward screen shows it in place of its offer (`reward.rs`).

use super::{cards, frame};
use crate::input::scroll::Memory;
use crate::look::icons::Icons;
use crate::state::Fight;
use crate::target::{Go, OverGo};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use presenter::Screen;
use presenter::text::Stop;
use presenter::view::deck_views;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    frame::overlay(c, f, icons, Go::Over(OverGo::Deck));
    let s = &f.session;
    let deck = s.run_deck();
    let size: usize = deck.iter().map(|(_, n)| n).sum();
    let line = if s.screen == Screen::Fight {
        s.say(Stop::DeckInFight { size })
    } else {
        s.say(Stop::DeckLine { size })
    };
    frame::heading(c, f, &s.say(Stop::DeckTitle), &line);
    let on = cards::Shown { f, icons };
    cards::draw_deck(
        c,
        on,
        &deck_views(s, &deck),
        |c| Go::Over(OverGo::Look(c)),
        at,
    );
}
