//! The game played with a controller only: its raw events go in, nothing else. The screens are laid
//! out for real (no window, no GPU): the focus moves over their boxes.

pub(super) mod fit;
mod guide;
mod mouse;
mod play;
mod route;
mod tutorial;
pub(super) mod walk;

use super::{fight, test_content};
use crate::input::pad::Pad;
use crate::state::Fight;
use crate::target::Target;
use crate::{FightScreen, Playing};
use bevy::camera::CameraPlugin;
use bevy::input::InputPlugin;
use bevy::input::gamepad::{
    GamepadButton, GamepadConnection, GamepadConnectionEvent, RawGamepadButtonChangedEvent,
    RawGamepadEvent,
};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use std::time::Duration;

/// A 1920 by 1080 window that isn't opened.
fn laid_out(fight: Fight) -> (App, Entity) {
    laid_out_in(fight, (1920, 1080))
}

/// A window of this size: a low one has the phone's layout.
pub(super) fn laid_out_in(mut fight: Fight, size: (u32, u32)) -> (App, Entity) {
    // The tutorial is offered once: these tests start as a player who has seen it.
    fight.session.keeper.save.progress.tutorial_done = true;
    // The analytics prompt is one-time: these tests start as a player who declined.
    fight
        .session
        .set_analytics(presenter::save::AnalyticsConsent::Declined);
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        WindowPlugin {
            primary_window: Some(Window {
                resolution: size.into(),
                ..default()
            }),
            exit_condition: bevy::window::ExitCondition::DontExit,
            ..default()
        },
        bevy::image::ImagePlugin::default(),
        InputPlugin,
        TransformPlugin,
        (bevy::image::TextureAtlasPlugin, bevy::mesh::MeshPlugin),
        CameraPlugin,
        bevy::text::TextPlugin,
        bevy::picking::PickingPlugin,
        bevy::picking::InteractionPlugin,
        bevy::ui::UiPlugin,
    ))
    .insert_resource(Playing(fight))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
        50,
    )))
    .add_plugins(FightScreen)
    .add_systems(Startup, |mut c: Commands| {
        c.spawn(Camera2d);
    });
    app.finish();
    app.cleanup();
    super::on_this_thread(&mut app);
    let pad = app.world_mut().spawn_empty().id();
    let connected = GamepadConnection::Connected {
        name: "Test".into(),
        vendor_id: None,
        product_id: None,
    };
    app.world_mut()
        .write_message(GamepadConnectionEvent::new(pad, connected));
    frames(&mut app, 3);
    (app, pad)
}

/// The display options a test reads are those its own app wrote: the phone's text floor follows the
/// window, also when a wide window comes after a phone on the same thread.
#[test]
fn a_test_app_keeps_its_layout_on_the_tests_thread() {
    for (size, phone) in [((844, 390), true), ((1920, 1080), false)] {
        let fight = Fight::open(test_content().clone(), true).instant();
        let _app = laid_out_in(fight, size);
        assert_eq!(crate::look::theme::text_floor() > 0.0, phone, "{size:?}");
    }
}

pub(super) fn frames(app: &mut App, n: usize) {
    for _ in 0..n {
        app.update();
    }
}

/// The cards are built a few at a time, the screen veiled until they are: wait for the veil to lift.
pub(super) fn wait_for_cards(app: &mut App) {
    let pending = |app: &App| {
        let icons = app.world().resource::<crate::look::icons::Icons>();
        icons.baked().pending()
    };
    // Each frame builds at least one card: this ends, with no frame count to run out.
    while pending(app) > 0 {
        frames(app, 1);
    }
}

/// A button goes down and up.
fn press(app: &mut App, pad: Entity, button: GamepadButton) {
    for value in [1.0, 0.0] {
        let event = RawGamepadButtonChangedEvent::new(pad, button, value);
        app.world_mut()
            .write_message(RawGamepadEvent::Button(event));
        app.update();
    }
    // The new screen is drawn, laid out, then focused.
    frames(app, 2);
}

fn focused(app: &App) -> Option<Target> {
    let pad = app.world().resource::<Pad>();
    pad.focus.filter(|_| pad.active).map(|s| s.target)
}
