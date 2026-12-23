//! The run's relics show under the power in a fight, and read in the preview panel.

use super::kit;
use super::{app, fight, start, test_content};
use crate::fight::hud::preview_text;
use crate::layout::Layout;
use crate::state::Fight;
use crate::target::Target;
use crate::tests::kit::{run, walk_to_fight};
use bevy::prelude::*;
use presenter::view;

fn targets(app: &mut App) -> Vec<Target> {
    let relic = |t: &Target| matches!(t, Target::Relic(_) | Target::Relics);
    kit::targets(app).into_iter().filter(relic).collect()
}

/// A run with its starter relic and one more, at its first fight.
fn fight_with_a_relic() -> (App, String) {
    let mut app = run(21);
    let (id, name, text) = {
        let f = fight(&mut app);
        let class = &f.session.content.archetypes[0];
        let r = class
            .relics
            .iter()
            .find(|r| r.implemented() && r.id != class.starter_relic)
            .expect("a relic");
        let voice = f.session.voice();
        (r.id.clone(), voice.relic(r), view::relic_text(voice, r))
    };
    let mut f = fight(&mut app);
    f.session.flow.run_mut().expect("a run").relics.push(id);
    f.touched();
    walk_to_fight(&mut app, 0);
    app.update();
    let told = preview_text(&fight(&mut app), Target::Relic(1)).expect("a preview");
    assert_eq!(told.name, name);
    assert_eq!(told.body, text);
    (app, name)
}

#[test]
fn a_run_fight_shows_its_relics() {
    let (mut app, name) = fight_with_a_relic();
    assert_eq!(targets(&mut app), [Target::Relic(0), Target::Relic(1)]);
    assert!(!fight(&mut app).answers(Target::Relic(0)), "only read");
    // A phone: one chip for all, its preview lists them.
    fight(&mut app).set_layout(Layout::Compact);
    app.update();
    app.update();
    assert_eq!(targets(&mut app), [Target::Relics]);
    let all = preview_text(&fight(&mut app), Target::Relics).expect("a preview");
    assert!(all.body.contains(&name), "{}", all.body);
}

#[test]
fn a_single_fight_has_no_relic() {
    let c = test_content();
    let s = start(c, "ringborn", 1, false);
    let mut app = app(Fight::new(c.clone(), s, true).instant());
    app.update();
    assert!(targets(&mut app).is_empty());
}
