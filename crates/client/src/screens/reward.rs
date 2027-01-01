//! The cards offered after a run fight, or the run's deck in their place.

use super::{cards, frame, scene};
use crate::input::scroll::Memory;
use crate::look::icons::Icons;
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use presenter::nav::Sheet;
use presenter::view::RewardView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = RewardView::of(&f.session) else {
        return;
    };
    let over = f.session.nav.has(Sheet::Deck);
    let line = if over { &view.deck_line } else { &view.line };
    // The deck is read on the plain Panel, the offer over its scene.
    if over {
        frame::base(c);
    } else {
        scene::behind(c, &view.scene);
        frame::bar_strip(c);
    }
    frame::heading(c, &view.title, line);
    if let Some(spoils) = view.spoils.as_ref().filter(|_| !over) {
        super::spoils::chip(c, icons, spoils);
    }
    if over {
        cards::draw_deck(
            c,
            cards::Shown { f, icons },
            &view.deck,
            |c| Go::Over(OverGo::Look(c)),
            at,
        );
    } else {
        cards::draw_offer(c, f, icons, &view.offer, |i, _| Go::Run(RunGo::Reward(i)));
    }
    frame::run_bar(c, f, icons);
    frame::look_at_board(c, f);
    // The deck is open over the cards: Back shuts it.
    let back = Target::Screen(if over {
        Go::Over(OverGo::Deck)
    } else {
        Go::Over(OverGo::RunMenu)
    });
    let take = view.take.filter(|_| !over);
    let take = take.map(|label| (label, Target::Screen(Go::Run(RunGo::Take))));
    frame::action_bar(c, f, icons, back, take);
}
