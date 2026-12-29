//! The phases of the turn shown (start, main, battle): the current one lit in the color of whose turn it is.

use crate::layout;
use crate::look::shrink::Shrink;
use crate::look::theme::{self, text};
use crate::state::Revision;
use crate::{Playing, Step, place};
use bevy::prelude::*;
use presenter::Phase;
use presenter::Who;
use presenter::text::Hud;

const PHASES: [(Phase, Hud); 3] = [
    (Phase::Start, Hud::PhaseStart),
    (Phase::Main, Hud::PhaseMain),
    (Phase::Battle, Hud::PhaseBattle),
];

/// One phase's pill.
#[derive(Component, Clone, Copy)]
pub(crate) struct Pill(pub Phase);

/// The column of pills.
#[derive(Component)]
pub(crate) struct Phases;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, spawn.run_if(run_once).in_set(Step::Lay))
        .add_systems(Update, show.in_set(Step::Draw));
}

fn spawn(mut commands: Commands) {
    commands
        .spawn((
            Phases,
            Shrink,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(10.0),
                ..place(layout::TABLE.phases)
            },
            Pickable::IGNORE,
        ))
        .with_children(|c| {
            for (phase, _) in PHASES {
                c.spawn((
                    Pill(phase),
                    Shrink,
                    Node {
                        height: px(42.0),
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        border: px(2.0).all(),
                        border_radius: BorderRadius::all(px(21.0)),
                        ..default()
                    },
                    BackgroundColor(theme::PANEL),
                    BorderColor::all(theme::PANEL_EDGE),
                    Pickable::IGNORE,
                ))
                .with_child(text("", theme::LABEL, theme::MUTED));
            }
        });
}

fn show(
    fight: Res<Playing>,
    mut seen: Local<Option<Revision>>,
    mut pills: Query<(&Pill, &Children, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    if seen.replace(fight.revision()) == Some(fight.revision()) {
        return;
    }
    // Only the current one is boxed: the others don't look like buttons.
    let (idle_fill, idle_edge) = (theme::PANEL, theme::PANEL_EDGE);
    let side = match fight.playback.stage().turn {
        Some(Who::Enemy) => theme::ENEMY,
        _ => theme::player(),
    };
    for (pill, children, mut bg, mut edge) in &mut pills {
        let on = fight.playback.stage().phase == Some(pill.0);
        *bg = BackgroundColor(if on { side.with_alpha(0.55) } else { idle_fill });
        *edge = BorderColor::all(if on { side } else { idle_edge });
        let label = PHASES
            .iter()
            .find(|(p, _)| *p == pill.0)
            .map(|(_, h)| h.clone());
        for &child in children {
            if let Ok((mut t, mut color)) = texts.get_mut(child) {
                if let Some(h) = label.clone() {
                    t.set_if_neq(Text::new(fight.session.say(h)));
                }
                color.0 = if on { theme::TEXT } else { theme::MUTED };
            }
        }
    }
}
