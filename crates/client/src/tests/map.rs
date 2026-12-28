//! The run map: it names the enemies ahead, and scrolls to where the run stands.

use super::fight;
use super::kit::texts;
use crate::input::Clickable;
use crate::layout::Layout;
use crate::layout::run_bar::Action;
use crate::layout::{action_bar, run_bar};
use crate::screens::frame::RunBar;
use crate::screens::map::EnemyLabel;
use crate::target::RunGo;
use crate::target::{Go, NavGo, OverGo, Target};
use crate::tests::kit::run;
use crate::tests::kit::{buttons, in_fight_bar};
use crate::tests::pad::fit::{rect, scrolled_out};
use bevy::prelude::*;
use bevy::ui::UiGlobalTransform;
use duel_core::Lang;
use duel_core::run::NodeKind;

#[test]
fn the_boss_and_the_fights_to_pick_show_their_enemy() {
    for seed in 0..5 {
        let mut app = run(seed);
        app.update();
        let want = {
            let f = fight(&mut app);
            let run = f.session.flow.run().expect("a run");
            let choices = run.choices();
            let next = choices.iter().filter_map(|&at| run.map.node(at));
            let boss = run.map.floors.last().into_iter().flatten();
            let fights = next.filter(|n| n.kind == NodeKind::Fight).chain(boss);
            let mut names: Vec<String> = fights
                .map(|n| {
                    let c = &f.session.content;
                    let enemy = c.enemy(&n.enemy).expect("an enemy");
                    c.enemy_name(Lang::En, enemy).to_owned()
                })
                .collect();
            names.sort();
            names
        };
        let w = app.world_mut();
        let mut labels = w.query_filtered::<&Children, With<EnemyLabel>>();
        let mut texts = w.query::<&Text>();
        let mut shown: Vec<String> = labels
            .iter(w)
            .flatten()
            .filter_map(|&e| texts.get(w, e).ok())
            .map(|t| t.0.clone())
            .collect();
        shown.sort();
        assert_eq!(shown, want, "seed {seed}");
    }
}

#[test]
fn the_doctrines_line_shows_until_the_first_node() {
    let mut app = run(3);
    app.update();
    let intro = {
        let f = fight(&mut app);
        let class = &f.session.content.archetypes[0];
        let intro = f.session.content.archetype_intro(Lang::En, class);
        intro.expect("a line").to_owned()
    };
    assert!(texts(&mut app).contains(&intro));
    let mut f = fight(&mut app);
    let run = f.session.flow.run_mut().expect("a run");
    let first = run.choices()[0];
    run.path.push(first);
    f.touched();
    app.update();
    assert!(!texts(&mut app).contains(&intro));
}

#[test]
fn the_map_has_its_run_bar_and_back_at_the_spec_rects_in_both_layouts() {
    let mut app = run(2);
    for l in [Layout::Wide, Layout::Compact] {
        fight(&mut app).set_layout(l);
        app.update();
        let w = app.world_mut();
        let mut q = w.query::<(Entity, &RunBar)>();
        let bars = q.iter(w).filter(|(e, _)| !in_fight_bar(w, *e)).count();
        assert_eq!(bars, 1, "{l:?}: the run bar");
        let shown = buttons(&mut app);
        // Nothing to go back to on the map: Back opens the run menu, and there is no main action.
        let menu = Target::Screen(Go::Over(OverGo::RunMenu));
        let backs: Vec<Rect> = shown.iter().filter(|b| b.0 == menu).map(|b| b.1).collect();
        assert!(
            backs.contains(&action_bar::back(l)),
            "{l:?}: Back at its rect"
        );
        for a in Action::shown(l) {
            let spot = run_bar::action(l, *a).expect("a button of the bar");
            let go = match a {
                Action::Deck => Go::Over(OverGo::Deck),
                Action::Log => Go::Over(OverGo::Log),
                Action::Help => Go::Nav(NavGo::Guide),
                Action::Menu => Go::Over(OverGo::RunMenu),
            };
            let there: Vec<Rect> = shown
                .iter()
                .filter(|b| b.0 == Target::Screen(go))
                .map(|b| b.1)
                .collect();
            assert!(there.contains(&spot), "{l:?}: {a:?}");
        }
        // Overlaps, and the rest of the frame: `every_screen`.
    }
}

/// On the start, the middle and the last floor: every node to pick is in the scrolled view.
#[test]
fn the_map_opens_with_the_nodes_to_pick_in_view() {
    for l in [Layout::Wide, Layout::Compact] {
        for steps in [0, 5, 11] {
            let mut app = run(4);
            {
                let mut f = fight(&mut app);
                f.set_layout(l);
                let run = f.session.flow.run_mut().expect("a run");
                for _ in 0..steps {
                    let next = run.choices()[0];
                    run.path.push(next);
                }
                f.touched();
            }
            app.update();
            app.update();
            let choices = fight(&mut app).session.flow.run().expect("a run").choices();
            let w = app.world_mut();
            let mut q = w.query::<(Entity, &Clickable, &ComputedNode, &UiGlobalTransform)>();
            let mut seen = 0;
            for (e, c, n, g) in q.iter(w) {
                let Target::Screen(Go::Run(RunGo::Node(at))) = c.0 else {
                    continue;
                };
                if choices.contains(&at) {
                    seen += 1;
                    let out = scrolled_out(w, e, rect(n, g));
                    assert!(!out, "{l:?}, {steps} steps: {at:?} out of view");
                }
            }
            assert_eq!(seen, choices.len(), "{l:?}, {steps} steps");
        }
    }
}
