//! Flavor texts where a card is read, and at the end of a won run (with what it unlocked).

use super::kit::texts;
use super::{app, fight, start, test_content};
use crate::fight::hud::preview_text;
use crate::state::Fight;
use crate::target::Target;
use crate::tests::kit::run;
use bevy::prelude::*;
use duel_core::RunState;
use presenter::Screen;

const HIDDEN: &str = "<hidden>";

#[test]
fn the_preview_shows_or_hides_the_flavor() {
    let c = test_content();
    let (sexton, wraith) = (c.cards.id("sexton"), c.cards.id("lyre_wraith"));
    let fights = start(c, "ringborn", 1, false);
    let f = Fight::new(c.clone(), fights, true).instant();
    let flavor = |card| preview_text(&f, Target::Look(card)).expect("a card").flavor;
    assert!(flavor(sexton).is_some_and(|t| t.contains("hums")));
    assert_eq!(flavor(wraith).as_deref(), Some(HIDDEN));
}

#[test]
fn a_reward_tells_that_its_flavor_is_hidden() {
    let mut app = run(20);
    let mut f = fight(&mut app);
    let card = f.session.content.cards.id("lyre_wraith");
    let run = f.session.flow.run_mut().expect("a run");
    run.state = RunState::Reward(vec![card]);
    f.session.screen = Screen::Reward;
    f.touched();
    app.update();
    assert!(texts(&mut app).iter().any(|t| t == HIDDEN));
}

#[test]
fn the_end_of_a_won_run_lists_what_it_revealed() {
    let mut f = Fight::open(test_content().clone(), true).instant();
    let s = &mut f.session;
    s.setup.seed = "5".into();
    s.start_run();
    s.flow.run_mut().expect("a run").state = RunState::Won;
    s.screen = Screen::RunOver;
    let card = s.content.cards.id("lyre_wraith");
    s.flow.set_revealed(vec![card]);
    s.flow
        .set_unlocked(Some(duel_core::run::Unlock::Power("requiem".into())));
    let id = s.content.cards.get(card).id.clone();
    s.keeper.save.progress.revealed.insert(id);
    let name = s.content.cards.name(card).to_owned();
    let flavor = s.flavor(card).expect("a text");
    let mut app = app(f);
    app.update();
    let shown = texts(&mut app);
    assert!(
        shown.contains(&name) && shown.contains(&flavor),
        "{shown:?}"
    );
    assert!(
        shown
            .iter()
            .any(|t| t.contains("New power unlocked: Requiem")),
        "{shown:?}"
    );
}

#[test]
fn the_fight_screen_speaks_the_language_in_use() {
    for (lang_switch, end_turn) in [(false, "End turn (E)"), (true, "Fin du tour (E)")] {
        let c = test_content();
        let fights = start(c, "ringborn", 1, false);
        let mut f = Fight::new(c.clone(), fights, true).instant();
        if lang_switch {
            f.session.switch_language();
        }
        let mut app = super::app(f);
        app.update();
        app.update();
        assert!(texts(&mut app).iter().any(|t| t == end_turn), "{end_turn}");
    }
}
