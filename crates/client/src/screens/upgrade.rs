//! The boss reward: the upgrades offered, each with the card it replaces.

use super::{cards, frame, scene};
use crate::look::icons::Icons;
use crate::state::Fight;
use crate::target::{Go, OverGo, RunGo, Target};
use bevy::ecs::hierarchy::ChildSpawnerCommands;
use presenter::view::UpgradeView;

pub fn draw(c: &mut ChildSpawnerCommands, f: &Fight, icons: &Icons) {
    let Some(view) = UpgradeView::of(&f.session) else {
        return;
    };
    scene::behind(c, f, &view.scene);
    frame::bar_strip(c, f);
    frame::heading(c, f, &view.title, &view.line);
    cards::draw_offer(c, f, icons, &view.offer, |i, _| Go::Run(RunGo::Upgrade(i)));
    frame::run_bar(c, f, icons);
    frame::look_at_board(c, f);
    let take = view
        .take
        .map(|label| (label, Target::Screen(Go::Run(RunGo::Take))));
    frame::action_bar(c, f, icons, Target::Screen(Go::Over(OverGo::RunMenu)), take);
}
