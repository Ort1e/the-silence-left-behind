//! The question bar, the verb buttons by the held card, the picker and power panels, the end of
//! the fight. Each is rebuilt only when what it shows changes.

mod bar;
mod end;
mod held;
mod pick;

use crate::look::panel;
use crate::{Step, changed};
use bar::bar;
#[cfg(test)]
pub(crate) use bar::spawn_bar;
use bevy::prelude::*;
use end::end;
use held::{tags, verbs};
use pick::{choices, picker};

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Panel {
    Bar,
    Note,
    Verbs,
    Tags,
    Picker,
    Choices,
    End,
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (bar, picker, choices, end)
            .run_if(changed)
            .in_set(Step::Draw),
    )
    // After the cards: it stands by one of them.
    .add_systems(
        PostUpdate,
        (verbs, tags).before(bevy::ui::UiSystems::Layout),
    );
}

fn clear(commands: &mut Commands, panels: &Query<(Entity, &Panel)>, which: Panel) {
    for (e, p) in panels {
        if *p == which {
            commands.entity(e).despawn();
        }
    }
}

fn panel(r: Rect) -> Node {
    Node {
        padding: UiRect::axes(px(16.0), px(2.0)),
        ..panel::node(r)
    }
}
