//! The game window (Bevy): draws the presenter, turns the pointer and the keys into clicks and
//! drags. No rules: every choice comes from `presenter::Selection`.

pub mod analytics;
pub mod arguments;
pub mod export;
pub mod features;
pub mod fight;
pub mod input;
pub mod layout;
pub mod look;
pub mod motion;
// Only the browser writes it; a test reads it.
#[cfg(any(test, target_arch = "wasm32"))]
pub mod probe;
pub mod screens;
mod slice;
pub mod sound;
pub mod stage;
pub mod state;
pub mod target;
#[cfg(test)]
mod tests;

use bevy::prelude::*;
use state::Fight;

/// The game's title.
pub const NAME: &str = "The Silence Left Behind";

/// The game's version: the patch notes show what changed since the save's.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// Where the project lives: shown on the report's screen, and opened for an issue.
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// The fight being played.
#[derive(Resource, Deref, DerefMut)]
pub struct Playing(pub Fight);

/// The order of a frame.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Step {
    Input,
    Tick,
    /// What is put on screen once, again when the layout changes.
    Lay,
    Draw,
}

/// The parts of `Step::Input` that read the pointers, in this order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Read {
    /// The window's size: the layout and the scale.
    Scale,
    /// A finger that left.
    Touch,
    /// The controller's focus.
    Pad,
}

/// The parts of `Step::Draw` that depend on one another, in this order.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Draw {
    /// The screen over the fight: its buttons are spawned here, and start on.
    Screens,
    /// What turns off the buttons that do nothing now: it must see the new ones in the same frame.
    Buttons,
}

/// The fight screen. Needs `Playing` and the Bevy plugins (a window or not).
pub struct FightScreen;

impl Plugin for FightScreen {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiScale>()
            .init_resource::<look::icons::Icons>()
            .insert_resource(ClearColor(look::theme::BACKGROUND))
            .configure_sets(
                Update,
                (Step::Input, Step::Tick, Step::Lay, Step::Draw).chain(),
            )
            .configure_sets(
                Update,
                (Read::Scale, Read::Touch, Read::Pad)
                    .chain()
                    .in_set(Step::Input),
            )
            .configure_sets(
                Update,
                (Draw::Screens, Draw::Buttons).chain().in_set(Step::Draw),
            )
            .add_systems(
                Update,
                (
                    look::theme::follow_text_size,
                    look::baked::preload,
                    look::baked::bake,
                    look::baked::veil,
                    look::theme::follow_palette,
                    motion::follow_reduced_motion,
                )
                    .in_set(Step::Tick),
            )
            .add_plugins((
                look::theme::use_font,
                input::plugin,
                motion::anim::plugin,
                motion::effects::plugin,
                fight::sync::plugin,
                fight::board::plugin,
                fight::piles::plugin,
                fight::hud::plugin,
                fight::phases::plugin,
                fight::prompt::plugin,
                motion::arrow::plugin,
                screens::plugin,
                (
                    look::backdrop::plugin,
                    look::button::plugin,
                    look::shrink::plugin,
                    input::hover::plugin,
                ),
            ))
            .add_systems(Update, quit.in_set(Step::Draw));
        #[cfg(target_arch = "wasm32")]
        app.add_plugins(probe::plugin);
    }
}

fn quit(fight: Res<Playing>, mut exit: MessageWriter<AppExit>) {
    if fight.quit {
        exit.write(AppExit::Success);
    }
}

/// An absolute node filling `r`.
pub fn place(r: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(r.min.x),
        top: px(r.min.y),
        width: px(r.width()),
        height: px(r.height()),
        ..default()
    }
}

/// Runs a draw system only when the fight changed since its last run.
pub fn changed(fight: Res<Playing>, mut seen: Local<Option<state::Revision>>) -> bool {
    let rev = fight.revision();
    let new = *seen != Some(rev);
    *seen = Some(rev);
    new
}
