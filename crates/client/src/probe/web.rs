//! Writes the snapshot to the page, once the frame is laid out.

use super::snapshot::{self, Shown};
use crate::Playing;
use crate::input::Hover;
use crate::look::icons::Icons;
use bevy::prelude::*;
use bevy::ui::UiSystems;
use web_sys::js_sys::{JSON, Reflect};

/// Was the page asked for it (`?probe`)?
fn asked() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| q.trim_start_matches('?').split('&').any(|p| p == "probe"))
}

pub fn plugin(app: &mut App) {
    if asked() {
        app.add_systems(PostUpdate, publish.after(UiSystems::PostLayout));
    }
}

fn publish(
    mut frame: Local<u64>,
    fight: Res<Playing>,
    icons: Res<Icons>,
    hover: Res<Hover>,
    shown: Shown,
) {
    *frame += 1;
    let text = snapshot::json(*frame, &fight, &icons, &hover, &shown);
    let (Some(window), Ok(value)) = (web_sys::window(), JSON::parse(&text)) else {
        return;
    };
    let _ = Reflect::set(&window, &"__probe".into(), &value);
}
