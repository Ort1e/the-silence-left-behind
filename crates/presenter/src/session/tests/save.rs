//! The run and the progress kept between two sessions.

use super::*;
use crate::save::Store;
use crate::save::tests::Folder;
use duel_core::run::NodeRef;

/// A session that keeps its save there.
pub(super) fn open(dir: &Folder) -> Session {
    let mut s = Session::new(test_content().clone(), None);
    s.keep_in(dir.store());
    assert!(s.keeper.notice.is_none(), "{:?}", s.keeper.notice);
    s
}

pub(super) fn begin(dir: &Folder, seed: u64) -> Session {
    let mut s = open(dir);
    s.setup.seed = seed.to_string();
    s.start_run();
    s
}

/// The game is closed and opened again, and the run goes on.
pub(super) fn reopen(dir: &Folder) -> Session {
    let mut s = open(dir);
    assert!(s.flow.run().is_none() && s.saved_run().is_some());
    s.resume();
    assert!(s.screen == Screen::Map && s.error.is_none());
    s
}

pub(super) fn choices(s: &Session) -> Vec<NodeRef> {
    s.flow.run().expect("a run").choices()
}

fn shown(s: &Session) -> String {
    format!("{:?}", s.flow.run().expect("a run"))
}

/// From the map to the map again, or to a fight.
pub(super) fn visit(s: &mut Session, node: NodeRef) {
    s.pick_node(node);
    match s.screen {
        Screen::Chest => s.leave_chest(),
        Screen::Shop => s.leave_shop(),
        Screen::Rest => play_rest(s),
        Screen::Event => play_event(s),
        _ => {}
    }
}

#[test]
fn a_run_goes_on_after_the_game_is_closed_on_the_map() {
    let dir = Folder::new("run-map");
    let mut s = begin(&dir, 20);
    let mut reopened = 0;
    while s.screen != Screen::RunOver {
        match s.screen {
            Screen::Map => {
                let before = shown(&s);
                s = reopen(&dir);
                assert_eq!(shown(&s), before);
                reopened += 1;
                let node = choices(&s)[0];
                visit(&mut s, node);
            }
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => {
                s.flow.set_picked(vec![0]);
                s.take_rewards();
            }
            Screen::Gear => s.take_gear(),
            Screen::Upgrade => {
                s.flow.pick_upgrade(0);
                s.take_upgrade();
            }
            other => panic!("{other:?}"),
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
    assert!(reopened > 5);
    assert!(s.saved_run().is_none() && open(&dir).saved_run().is_none());
}

/// Closing in a fight gives the same fight again, and no other node.
#[test]
fn an_interrupted_fight_can_not_be_dodged() {
    let dir = Folder::new("run-fight");
    let mut s = begin(&dir, 20);
    let node = loop {
        let node = choices(&s)[0];
        visit(&mut s, node);
        if s.screen == Screen::Fight {
            break node;
        }
    };
    let log = s.bout.game().expect("a fight").log().to_vec();
    let mut s = reopen(&dir);
    assert_eq!(choices(&s), [node]);
    visit(&mut s, node);
    assert_eq!(s.screen, Screen::Fight);
    assert_eq!(s.bout.game().expect("a fight").log(), log);
    s.win_fight(1000);
    s.take_rewards();
    let s = reopen(&dir);
    assert_eq!(s.flow.run().expect("a run").path.last(), Some(&node));
}

/// An open chest, event or rest site is resumed where it was left, not from the map.
#[test]
fn an_interrupted_visit_is_resumed_where_it_was() {
    let dir = Folder::new("run-visit");
    for seed in 0..20 {
        let mut s = begin(&dir, seed);
        let node = choices(&s)[0];
        s.pick_node(node);
        if s.screen == Screen::Event {
            let mut s = open(&dir);
            s.resume();
            assert!(s.error.is_none(), "{:?}", s.error);
            assert_eq!(s.screen, Screen::Event);
            assert_eq!(s.flow.run().expect("a run").at(), Some(node));
            return;
        }
    }
    panic!("no event on a first floor");
}

/// Closed on the reward screen after a won fight, the run comes back on that reward, and goes on from there.
#[test]
fn an_interrupted_reward_is_resumed_where_it_was() {
    let dir = Folder::new("run-reward");
    let mut s = begin(&dir, 20);
    let node = loop {
        let node = choices(&s)[0];
        visit(&mut s, node);
        if s.screen == Screen::Fight {
            break node;
        }
    };
    s.win_fight(7000);
    assert_eq!(s.screen, Screen::Reward);
    let life = s.flow.run().expect("a run").start_life;
    let mut s = open(&dir);
    s.resume();
    assert!(s.error.is_none(), "{:?}", s.error);
    assert_eq!(s.screen, Screen::Reward);
    let run = s.flow.run().expect("a run");
    assert_eq!(run.at(), Some(node));
    assert_eq!(run.start_life, life);
    s.take_rewards();
    assert_eq!(s.screen, Screen::Map);
}

/// The steps since the map made on other data are not applied: the run resumes from the map, with that node
/// as the only choice.
#[test]
fn steps_of_other_data_are_not_applied() {
    let dir = Folder::new("run-since-data");
    let mut s = begin(&dir, 20);
    let node = loop {
        let node = choices(&s)[0];
        if !s
            .flow
            .run()
            .expect("a run")
            .map
            .node(node)
            .expect("a node")
            .kind
            .fights()
        {
            s.pick_node(node);
            break node;
        }
        visit(&mut s, node);
        if s.screen == Screen::Fight {
            s.win_fight(i32::MAX);
        }
        if s.screen == Screen::Reward {
            s.take_rewards();
        }
    };
    assert_ne!(s.screen, Screen::Map);
    let mut s = open(&dir);
    assert!(!s.keeper.save.since.steps.is_empty(), "the steps are kept");
    s.keeper.save.since.data_hash = s.keeper.save.since.data_hash.wrapping_add(1);
    s.resume();
    assert_eq!(s.screen, Screen::Map);
    assert_eq!(choices(&s), [node]);
}

#[test]
fn a_lost_fight_ends_the_saved_run_at_once() {
    let dir = Folder::new("run-lost");
    for seed in 0..40 {
        let mut s = begin(&dir, seed);
        s.flow.run_mut().expect("a run").start_life = 100;
        while s.screen == Screen::Map {
            let node = choices(&s)[0];
            visit(&mut s, node);
        }
        if s.screen != Screen::Fight {
            continue;
        }
        assert!(open(&dir).saved_run().is_some(), "the fight is on");
        let _ = play(&mut s, "a short fight");
        let lost = s.bout.game().and_then(|g| g.outcome()) == Some(Outcome::Lost);
        assert_eq!(open(&dir).saved_run().is_none(), lost);
        if lost {
            return;
        }
    }
    panic!("no fight lost with 100 life points");
}

#[test]
fn a_new_run_replaces_the_saved_one_and_a_single_fight_does_not() {
    let dir = Folder::new("run-new");
    let _ = begin(&dir, 1);
    let s = begin(&dir, 2);
    let mut other = reopen(&dir);
    assert_eq!(shown(&other), shown(&s));
    other.open_menu();
    other.setup.seed = "7".into();
    other.start_from_setup();
    let _ = play(&mut other, "single fight");
    assert_eq!(shown(&reopen(&dir)), shown(&s));
    other.setup.seed = "no number".into();
    other.start_run();
    assert_eq!(shown(&reopen(&dir)), shown(&s), "no run started");
}

#[test]
fn a_run_that_does_not_fit_the_data_is_dropped_with_a_notice() {
    let dir = Folder::new("run-data");
    let _ = begin(&dir, 1);
    let mut c = test_content().clone();
    c.events.clear();
    let mut s = Session::new(c, None);
    s.keep_in(dir.store());
    assert!(s.saved_run().is_none() && s.keeper.notice.is_some());
    s.resume();
    assert!(s.flow.run().is_none());
}

/// Without a place to keep it, the run still goes on from the menu of the same session.
#[test]
fn nothing_kept_still_continues_in_the_session() {
    let mut s = Session::new(test_content().clone(), None);
    s.start_run();
    let before = shown(&s);
    s.open_menu();
    assert!(s.flow.run().is_none());
    s.resume();
    assert_eq!(shown(&s), before);
    s.keep_in(Store::None);
    assert!(s.saved_run().is_none());
}

/// A setting changed is written at once; the next session starts with it.
#[test]
fn the_settings_are_written_and_the_speed_starts_from_them() {
    let dir = Folder::new("session-settings");
    let mut s = open(&dir);
    assert_eq!(s.speed, Speed::Slow, "the default");
    s.next_speed();
    s.set_volume(64);
    s.toggle_mute();
    s.toggle_fullscreen();
    assert_eq!(s.speed, Speed::Normal);
    let back = open(&dir);
    assert_eq!(back.speed, Speed::Normal);
    let kept = back.settings();
    assert!(
        kept.volume == 60 && kept.muted && kept.fullscreen,
        "{kept:?}"
    );
}

/// Over a fight the options are a pause: they are an overlay, and closing them leaves the fight as it was.
#[test]
fn the_options_are_an_overlay_over_the_screen() {
    use crate::nav::Sheet;
    let mut s = Session::new(test_content().clone(), Some(4));
    assert_eq!(s.screen, Screen::Fight);
    s.open_options();
    assert!(s.nav.has(Sheet::Options) && s.paused());
    assert_eq!(s.screen, Screen::Fight, "the screen under is untouched");
    s.close_options();
    assert!(!s.nav.has(Sheet::Options) && !s.paused());
    assert!(s.screen == Screen::Fight && s.bout.game().is_some());
    s.open_menu();
    s.open_options();
    assert!(!s.paused(), "over the menu, no pause");
    s.close_options();
    assert_eq!(s.screen, Screen::Menu);
}

#[test]
fn the_next_biome_is_kept_as_soon_as_the_boss_is_left() {
    let dir = Folder::new("run-next-biome");
    let mut s = begin(&dir, 20);
    while s.flow.run().is_some_and(|r| r.biome == 0) {
        match s.screen {
            Screen::Map => {
                let node = choices(&s)[0];
                visit(&mut s, node);
            }
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => s.take_rewards(),
            Screen::Gear => s.take_gear(),
            Screen::Upgrade => {
                s.flow.pick_upgrade(0);
                s.take_upgrade();
            }
            other => panic!("{other:?}"),
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
    let before = shown(&s);
    assert_eq!(shown(&reopen(&dir)), before);
}
