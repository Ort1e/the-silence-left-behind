// Release builds on Windows: no console window behind the game.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Usage: cargo run -p client -- [seed] [archetype] [enemy] [--add id,id] [--powers a,b,c] [--relics a,b] [--mute]
//! (no arguments: the start menu; same seed and setup = same fight, as in `devtools replay`)

use bevy::prelude::*;
use client::state::Fight;
use client::{FightScreen, NAME, Playing, analytics, arguments, export, screens, sound};

fn main() -> AppExit {
    let (start, muted) = match arguments::parse(std::env::args().skip(1).collect()) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let loaded =
        presenter::Content::load_default().and_then(|c| presenter::text::check(&c).map(|()| c));
    let content = match loaded {
        Ok(c) => c,
        Err(e) => {
            let message = data_error(&e);
            eprintln!("{message}");
            return App::new()
                .add_plugins(window())
                .add_plugins(screens::error_window(message))
                .run();
        }
    };
    let mut fight = match start {
        Some(start) => {
            println!("Seed {} (pass it to replay this fight).", start.seed);
            Fight::new(content, start, muted)
        }
        None => Fight::open(content, muted),
    };
    fight.session.keep_in(presenter::Store::user());
    fight.session.open_news(client::VERSION);
    if let Some(e) = fight.error() {
        eprintln!("{e}");
    }
    App::new()
        .add_plugins(window())
        .insert_resource(Playing(fight))
        .insert_non_send(sound::Sound::open())
        .add_plugins((FightScreen, export::plugin, analytics::plugin))
        .add_systems(Startup, |mut c: Commands| {
            c.spawn(Camera2d);
        })
        .run()
}

#[cfg(not(target_arch = "wasm32"))]
fn data_error(e: &str) -> String {
    let dir = presenter::Content::default_dir();
    format!(
        "Could not load the game data from {}:\n{e}\n\nKeep the data folder next to the game.",
        dir.display()
    )
}

#[cfg(target_arch = "wasm32")]
fn data_error(e: &str) -> String {
    format!("Could not load the game data:\n{e}")
}

fn window() -> impl PluginGroup {
    DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            // The version, so bug reports say which build.
            title: format!("{NAME} v{}", env!("CARGO_PKG_VERSION")),
            resolution: (1600, 900).into(),
            // Web only (`packaging/web/index.html`).
            canvas: Some("#game".into()),
            fit_canvas_to_parent: true,
            ..default()
        }),
        ..default()
    })
}
