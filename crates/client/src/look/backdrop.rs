//! What is behind everything: a soft light on the dark, one tint per biome and kind of screen. It fills the
//! window, also beside the 16:9 board.

use crate::look::theme;
use crate::look::z;
use crate::state::{Covering, Fight};
use crate::{Playing, Step, changed};
use bevy::prelude::*;
use presenter::Screen;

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
    let alpha = if fight.session.paused() && fight.session.screen == Screen::Fight {
        0.86
    } else {
        1.0
    };
    let edge = if in_room(&fight) {
        theme::MENU_BACK
    } else {
        theme::BACKGROUND
    };
    // The start menu is lit as a room: one wide light low in it, away from the title, and one on the shelf.
    let menu = fight.cover() == Some(Covering::Screen(Screen::Menu));
    let center = if menu {
        UiPosition::CENTER.at(percent(4.0), percent(18.0))
    } else {
        UiPosition::CENTER
    };
    let light = RadialGradient::new(
        center,
        RadialGradientShape::FarthestCorner,
        vec![
            ColorStop::percent(tint(&fight).with_alpha(alpha), 0.0),
            ColorStop::percent(edge.with_alpha(alpha), 100.0),
        ],
    );
    let mut lights = vec![Gradient::from(light)];
    if menu {
        lights.push(shelf_light().into());
    }
    // The tools are a small panel: in a fight the board stays in sight under it. Elsewhere there is no board.
    let tools = fight.run_menu_over() && fight.screen().is_none();
    let hidden = fight.frozen() && !tools;
    let under = !hidden && !fight.broken();
    for (mut gradient, mut z, mut back) in &mut q {
        back.set_if_neq(BackgroundColor(edge.with_alpha(alpha)));
        gradient.set_if_neq(BackgroundGradient(lights.clone()));
        // Under a screen, over the board it hides.
        z.set_if_neq(GlobalZIndex(if under {
            z::BACKDROP_UNDER
        } else {
            z::BACKDROP_OVER
        }));
    }
}

/// The start menu and the books taken from its shelf: one room, in one light.
fn in_room(f: &Fight) -> bool {
    matches!(
        f.screen(),
        Some(Screen::Menu | Screen::Collection | Screen::Binder | Screen::Powers)
    )
}

/// The weaker light on the start menu's shelf, over the room's.
fn shelf_light() -> RadialGradient {
    let screen = crate::layout::TABLE.screen;
    let off = (crate::layout::menu::bookshelf_at().center() / screen - 0.5) * 100.0;
    let color = theme::MENU_SHELF_LIGHT;
    RadialGradient::new(
        UiPosition::CENTER.at(percent(off.x), percent(off.y)),
        RadialGradientShape::Circle(vw(55.0)),
        vec![
            ColorStop::percent(color, 0.0),
            ColorStop::percent(color.with_alpha(0.0), 100.0),
        ],
    )
}

fn tint(f: &Fight) -> Color {
    let screen = f.screen();
    let boss = f.session.bout.table().is_some_and(|g| g.boss());
    let lights = theme::run_lights(&f.session);
    match screen {
        None if boss => lights.boss,
        None => lights.fight,
        Some(Screen::Map | Screen::Traveler | Screen::Inventory | Screen::Route) => lights.map,
        Some(Screen::Chest | Screen::Rest | Screen::Event | Screen::Shop) => lights.site,
        Some(
            Screen::Reward
            | Screen::Upgrade
            | Screen::Gear
            | Screen::RunOver
            | Screen::ChallengeOver,
        ) => lights.end,
        Some(Screen::Menu | Screen::Collection | Screen::Binder | Screen::Powers) => {
            theme::MENU_LIGHT
        }
        Some(
            Screen::NewRun
            | Screen::TutorialOffer
            | Screen::ResetProgress
            | Screen::ChallengeRecords
            | Screen::ResetChallenge
            | Screen::Setup
            | Screen::Fight
            | Screen::Notes
            | Screen::Credits,
        ) => theme::LIGHT_SETUP,
    }
}
