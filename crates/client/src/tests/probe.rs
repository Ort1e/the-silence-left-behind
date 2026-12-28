//! What the device pass reads of a frame (`crate::probe`).

use super::event::rolling;
use super::kit::go;
use super::pad::{frames, laid_out_in, wait_for_cards};
use super::{fight, test_content};
use crate::Playing;
use crate::input::Hover;
use crate::look::icons::Icons;
use crate::probe::snapshot::{self, Shown};
use crate::state::Fight;
use crate::target::{Go, NavGo, SetupGo};
use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

fn read(app: &mut App) -> String {
    app.world_mut()
        .run_system_once(|f: Res<Playing>, i: Res<Icons>, h: Res<Hover>, s: Shown| {
            snapshot::json(7, &f, &i, &h, &s)
        })
        .expect("the snapshot runs")
}

#[test]
fn the_snapshot_names_the_screen_its_targets_and_the_next_nodes() {
    let fight = Fight::open(test_content().clone(), false).instant();
    let (mut app, _) = laid_out_in(fight, (844, 390));
    wait_for_cards(&mut app);
    let menu = read(&mut app);
    assert!(
        menu.starts_with("{\"frame\":7,\"screen\":\"Menu\",\"run\":\"\","),
        "{menu}"
    );
    assert!(menu.contains("\"compact\":true"), "{menu}");
    assert!(
        menu.contains("{\"name\":\"Screen(Nav(NewRun))\",\"on\":true,\"x\":"),
        "{menu}"
    );
    assert!(menu.contains("\"next\":[]"), "{menu}");
    go(&mut app, Go::Nav(NavGo::NewRun));
    go(&mut app, Go::Setup(SetupGo::StartRun));
    frames(&mut app, 2);
    wait_for_cards(&mut app);
    let map = read(&mut app);
    assert!(map.contains("\"screen\":\"Map\",\"run\":\"Map\""), "{map}");
    assert!(map.contains("\"next\":[\"Screen(Run(Node("), "{map}");
}

#[test]
fn the_game_is_busy_until_an_events_roll_ends() {
    let mut app = rolling();
    let during = read(&mut app);
    assert!(during.contains("\"busy\":true"), "{during}");
    fight(&mut app).end_roll();
    let after = read(&mut app);
    assert!(after.contains("\"busy\":false"), "{after}");
}
