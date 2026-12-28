//! An event (`docs/design/ui/system.md` section 6): you stand in its scene (`screens/scene.rs`), the story at the top and
//! the choices as cards along the bottom (`choice.rs`, a roll's `odds.rs`), then what it gave (`result.rs`). The
//! card to remove, swap or take is picked on the screen every stop shares.

mod choice;
mod odds;
mod result;

#[cfg(test)]
pub use choice::Choice;

use super::{cards, detail_box, fit_detail, frame, scene};
use crate::input::scroll::Memory;
use crate::layout::{detail_box as detail_layout, event as layout};
use crate::look::icons::Icons;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, centered};
use crate::place;
use crate::state::Fight;
use crate::target::{Go, OverGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use bevy::prelude::*;
use presenter::view::{ChoiceOption, EventStopView};

pub fn plugin(app: &mut App) {
    app.add_plugins((choice::plugin, odds::plugin));
}

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons, at: &Memory) {
    let Some(view) = EventStopView::of(&f.session) else {
        return;
    };
    match view {
        EventStopView::Card { name, card, verb } => {
            cards::draw_stop(c, cards::Shown { f, icons }, &name, (&card, verb), at);
        }
        EventStopView::Choose {
            scene,
            name,
            story,
            choices,
        } => {
            scene::draw(c, f, &scene);
            match f.playback.roll() {
                Some(roll) => odds::draw(c, f, icons, (&name, roll)),
                None => choose(c, f, icons, (&name, &story), &choices),
            }
        }
        EventStopView::Done {
            scene,
            name,
            story,
            gains,
        } => {
            scene::draw(c, f, &scene);
            match f.playback.roll() {
                Some(roll) => odds::draw(c, f, icons, (&name, roll)),
                None => {
                    head(c, f, (&name, &story));
                    result::draw(c, f, icons, &gains);
                    frame::run_bar(c, f, icons);
                    frame::leave(c, f, icons);
                }
            }
        }
    }
}

/// The title and the story, over the scene's dark top.
fn head(c: &mut ChildSpawnerCommands, f: &Fight, (name, story): (&str, &str)) {
    let l = f.layout;
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        row_gap: px(l.pick(8.0, 2.0)),
        ..place(layout::head(l))
    };
    c.spawn((node, Shrink, Pickable::IGNORE))
        .with_children(|c| {
            let size = l.pick(theme::SCREEN, theme::TITLE);
            c.spawn(centered(name.to_owned(), size, theme::GLOW));
            let size = l.pick(theme::BODY_L, theme::SMALL);
            c.spawn(centered(story.to_owned(), size, theme::TEXT));
        });
}

fn choose(
    c: &mut ChildSpawnerCommands,
    f: &Fight,
    icons: &Icons,
    words: (&str, &str),
    choices: &[ChoiceOption],
) {
    head(c, f, words);
    for (i, picked) in choices.iter().enumerate() {
        choice::draw(c, f, icons, (i, choices.len()), picked);
    }
    frame::run_bar(c, f, icons);
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), None);
    // A named card is read whole beside the pointer's side.
    let named = |x: &ChoiceOption| choice::card(x).is_some();
    if choices.iter().any(named) {
        let l = f.layout;
        let mut e = detail_box(c, l);
        e.insert((super::Sides::of(l), super::Floating));
        if !l.compact() {
            fit_detail(e, detail_layout::area(l, false));
        }
    }
}

/// The card a choice of the event names, to be read in the detail box.
pub fn named_card(f: &Fight, i: usize) -> Option<presenter::CardId> {
    match EventStopView::of(&f.session)? {
        EventStopView::Choose { choices, .. } => choice::card(choices.get(i)?),
        _ => None,
    }
}
