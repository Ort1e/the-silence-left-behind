//! An event: its two choices, the card to remove, swap or take, what it gave.

use super::{cards, frame};
use crate::input::scroll::Memory;
use crate::look::button::button;
use crate::look::icons::Icons;
use crate::look::theme::{self, centered};
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::Icon;
use presenter::view::{ChoiceOption, EventStopView};

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = EventStopView::of(&f.session) else {
        return;
    };
    match view {
        EventStopView::Choose {
            name,
            story,
            choices,
        } => choose(c, f, icons, (name, &story), &choices),
        EventStopView::Card { name, card, verb } => {
            cards::draw_stop(c, cards::Shown { f, icons }, &name, (&card, verb), at);
        }
        EventStopView::Done { name, story, gains } => over(c, f, icons, (name, &story), gains),
    }
}

/// The event's picture and its text, at the top of the column.
fn tell(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, story: &str) {
    if !f.layout.compact() {
        c.spawn(icons.node(Icon::Uncertainty, 100.0, theme::selected()));
    }
    c.spawn(centered(story.to_owned(), theme::BODY, theme::TEXT));
}

fn choose(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (name, story): (String, &str),
    choices: &[ChoiceOption],
) {
    frame::base(c, f);
    frame::title(c, f, name);
    frame::column(c, f).with_children(|c| {
        tell(c, f, icons, story);
        // A phone has them side by side.
        if !f.layout.compact() {
            for (i, picked) in choices.iter().enumerate() {
                one(c, (i, picked));
            }
            return;
        }
        let row = Node {
            align_self: AlignSelf::Stretch,
            column_gap: px(16.0),
            ..default()
        };
        c.spawn((row, Pickable::IGNORE)).with_children(|c| {
            for (i, picked) in choices.iter().enumerate() {
                let cell = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0.0),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: px(6.0),
                    ..default()
                };
                c.spawn((cell, Pickable::IGNORE))
                    .with_children(|c| one(c, (i, picked)));
            }
        });
    });
    frame::run_bar(c, f, icons);
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), None);
}

/// A choice: its button, what it does, the cards it names.
fn one(c: &mut ChildSpawnerCommands, (i, choice): (usize, &ChoiceOption)) {
    button(
        c,
        &choice.label,
        Target::Screen(Go::Run(RunGo::EventChoice(i))),
        theme::TITLE,
    );
    c.spawn(centered(choice.does.clone(), theme::BODY, theme::TEXT));
    for card in &choice.cards {
        let color = theme::rarity_color(card.rarity);
        c.spawn(centered(card.name.clone(), theme::BODY_S, color));
        c.spawn(centered(card.text.clone(), theme::LABEL, theme::MUTED));
    }
    if let Some(line) = &choice.kills {
        c.spawn(centered(line.clone(), theme::BODY, theme::error()));
    }
}

fn over(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    (name, story): (String, &str),
    gains: Vec<String>,
) {
    frame::base(c, f);
    frame::title(c, f, name);
    frame::column(c, f).with_children(|c| {
        tell(c, f, icons, story);
        for line in gains {
            c.spawn(centered(line, theme::TITLE, theme::player()));
        }
    });
    frame::run_bar(c, f, icons);
    frame::leave(c, f, icons);
}
