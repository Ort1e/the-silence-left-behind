//! What is behind everything: a soft light on the dark, one tint per biome and kind of screen. It fills the
//! window, also beside the 16:9 board.

use crate::look::theme;
use crate::look::z;
use crate::state::Fight;
use crate::{Playing, Step, changed};
use bevy::prelude::*;
use presenter::Screen;

/// Under the board.

#[derive(Component)]
pub(crate) struct Backdrop;

pub fn plugin(app: &mut App) {
    app.add_systems(Startup, spawn)
        .add_systems(Update, paint.run_if(changed).in_set(Step::Draw));
}

/// A node as large as the window.
pub fn whole() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100.0),
        height: percent(100.0),
        ..default()
    }
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        Backdrop,
        whole(),
        BackgroundColor(theme::BACKGROUND),
        BackgroundGradient::default(),
        GlobalZIndex(z::BACKDROP_UNDER),
        Pickable::IGNORE,
    ));
}

fn paint(
    fight: Res<Playing>,
    mut q: Query<
        (
            &mut BackgroundGradient,
            &mut GlobalZIndex,
            &mut BackgroundColor,
        ),
        With<Backdrop>,
    >,
) {
    // The pause of a fight: the board shows through, dimmed.
    // The deck over a fight hides it whole: the hand would sit under its button.
    let alpha = if fight.session.paused() && fight.session.pages.options_from() == Screen::Fight {
        0.86
    } else {
        1.0
    };
    let light = RadialGradient::new(
        UiPosition::CENTER,
        RadialGradientShape::FarthestCorner,
        vec![
            ColorStop::percent(tint(&fight).with_alpha(alpha), 0.0),
            ColorStop::percent(theme::BACKGROUND.with_alpha(alpha), 100.0),
        ],
    );
    // The tools are a small panel: in a fight the board stays in sight under it. Elsewhere there is no board.
    let tools = fight.run_menu_over() && fight.screen().is_none();
    let hidden = fight.frozen() && !tools;
    let under = !hidden && !fight.broken();
    for (mut gradient, mut z, mut back) in &mut q {
        back.set_if_neq(BackgroundColor(theme::BACKGROUND.with_alpha(alpha)));
        gradient.set_if_neq(BackgroundGradient::from(light.clone()));
        // Under a screen, over the board it hides.
        z.set_if_neq(GlobalZIndex(if under {
            z::BACKDROP_UNDER
        } else {
            z::BACKDROP_OVER
        }));
    }
}

fn tint(f: &Fight) -> Color {
    let screen = match f.screen() {
        Some(Screen::Options) => {
            Some(f.session.pages.options_from()).filter(|&s| s != Screen::Fight)
        }
        s => s,
    };
    let run = f.session.flow.run();
    let biome = run.and_then(|r| f.session.content.biome(r.biome));
    let boss = f.session.bout.table().is_some_and(|g| g.boss());
    let lights = theme::lights(biome.and_then(|b| b.lights.as_ref()));
    match screen {
        None if boss => lights.boss,
        None => lights.fight,
        Some(Screen::Map | Screen::Inventory | Screen::Route) => lights.map,
        Some(Screen::Chest | Screen::Rest | Screen::Event | Screen::Shop) => lights.site,
        Some(Screen::Reward | Screen::Upgrade | Screen::RunOver | Screen::ChallengeOver) => {
            lights.end
        }
        Some(
            Screen::Menu
            | Screen::NewRun
            | Screen::TutorialOffer
            | Screen::ResetProgress
            | Screen::ChallengeRecords
            | Screen::ResetChallenge
            | Screen::Setup
            | Screen::Fight
            | Screen::Options
            | Screen::Help
            | Screen::Guide
            | Screen::Collection
            | Screen::Notes
            | Screen::Credits,
        ) => theme::LIGHT_SETUP,
    }
}
