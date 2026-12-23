//! The long-press hint: once ever, at the first touch in a fight, a line on the left of the screen until the
//! next touch or the fight's end (`state/help.rs`). Its own entity: the screen under it is not redrawn for it.

use crate::layout::Layout;
use crate::layout::hint::{AREA, PHONE_AREA};
use crate::look::theme::{self, text};
use crate::look::z;
use crate::{Playing, Step, place};
use bevy::prelude::*;

#[derive(Component)]
struct Hint;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, show.in_set(Step::Draw));
}

fn show(
    fight: Res<Playing>,
    mut commands: Commands,
    shown: Query<Entity, With<Hint>>,
    mut was: Local<Option<(Layout, String)>>,
) {
    let layout = fight.layout;
    let wanted = fight.touch_hint().map(|line| (layout, line));
    if *was == wanted {
        return;
    }
    for e in &shown {
        commands.entity(e).despawn();
    }
    if let Some((_, line)) = &wanted {
        commands
            .spawn((
                Hint,
                Node {
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: px(12.0).all(),
                    border: px(theme::EDGE).all(),
                    border_radius: BorderRadius::all(px(theme::RADIUS_PANEL)),
                    ..place(layout.pick(AREA, PHONE_AREA))
                },
                BackgroundColor(theme::PANEL.with_alpha(0.95)),
                BorderColor::all(theme::GLOW),
                GlobalZIndex(z::HINT),
                Pickable::IGNORE,
            ))
            .with_child(text(line.clone(), theme::BODY, theme::TEXT));
    }
    *was = wanted;
}
