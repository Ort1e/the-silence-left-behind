//! The run's journal: what it records, what the save keeps of it, what a fight may show.

use super::save::{begin, choices, open, reopen, visit};
use super::*;
use crate::save::tests::Folder;
use crate::session::journal::{self, BYTES, FIGHT_LINES, RowKind};

fn titles(j: &Journal) -> Vec<&str> {
    j.sections.iter().map(|s| s.title.as_str()).collect()
}

/// The lines of the run, not of its fights.
fn lines(j: &Journal) -> Vec<&str> {
    let all = j
        .sections
        .iter()
        .filter(|s| !s.fight)
        .flat_map(|s| &s.lines);
    all.map(String::as_str).collect()
}

/// One step of a run, a fight played by the bot to its end.
fn step(s: &mut Session, label: &str) {
    match s.screen {
        Screen::Map => {
            let node = choices(s)[0];
            visit(s, node);
        }
        Screen::Fight => {
            let _ = play(s, label);
            s.continue_run();
        }
        Screen::Reward => {
            s.toggle_reward(0);
            s.take_rewards();
        }
        Screen::Gear => s.take_gear(),
        Screen::Upgrade => {
            s.flow.pick_upgrade(0);
            s.take_upgrade();
        }
        other => panic!("{label}: {other:?}"),
    }
    assert!(s.error.is_none(), "{label}: {:?}", s.error);
}

/// Every node and every fight of a whole run, kept across closings, then archived when it ends.
#[test]
fn a_whole_run_is_in_its_journal() {
    let dir = Folder::new("journal-run");
    let mut s = begin(&dir, 33);
    let mut steps = 0;
    while s.screen != Screen::RunOver {
        if s.screen == Screen::Map && steps % 3 == 0 {
            let before = s.journal().clone();
            s = reopen(&dir);
            let mut after = s.journal().clone();
            let run = after.sections.iter_mut().rev().find(|x| !x.fight);
            let last = run.and_then(|x| x.lines.pop());
            assert_eq!(after, before, "the journal of the map is kept whole");
            assert!(last.is_some_and(|l| l.contains("opened again")));
        }
        step(&mut s, &format!("step {steps}"));
        steps += 1;
        assert!(steps < 200, "the run never ends");
    }
    let run = s.flow.run().expect("a run");
    let j = s.last_journal().expect("archived").clone();
    assert_eq!(&j, s.journal());
    let t = titles(&j);
    assert!(
        t[0].starts_with("New run: ") && t[0].ends_with("seed 33"),
        "{t:?}"
    );
    let nodes = t.iter().filter(|x| x.starts_with("Floor ")).count();
    // The path holds the current biome only.
    let earlier = run.biome * (s.content.rules.map.floors + 1);
    assert_eq!(nodes, earlier + run.path.len(), "{t:?}");
    let fights = j.sections.iter().filter(|x| x.fight).count();
    assert!(fights >= 2, "fights {fights}: {t:?}");
    assert_eq!(
        t.iter().filter(|x| x.starts_with("Fight log: ")).count(),
        fights
    );
    let all = lines(&j);
    assert!(
        all.iter().any(|l| l.starts_with("Took ")),
        "rewards: {all:?}"
    );
    let end = all.iter().filter(|l| l.starts_with("The run is ")).count();
    assert_eq!(end, 1, "{:?}", all.last());
    // The sizes the caps were chosen from.
    let longest = j.sections.iter().map(|x| x.lines.len()).max().unwrap_or(0);
    eprintln!(
        "journal: {} bytes, {fights} fights, longest section {longest} lines",
        j.size()
    );
    assert!(j.size() < BYTES && longest <= FIGHT_LINES + 1);
    let back = open(&dir);
    assert!(back.saved_run().is_none() && back.keeper.save.journal.is_empty());
    assert_eq!(back.last_journal(), Some(&j));
}

/// A node gone to before the game was closed is written once: closed there, the visit is resumed where it
/// was, and its journal section is written once.
#[test]
fn an_interrupted_visit_is_written_once() {
    let dir = Folder::new("journal-visit");
    let mut s = begin(&dir, 3);
    let node = choices(&s)[0];
    s.pick_node(node);
    let screen = s.screen;
    assert_ne!(screen, Screen::Map);
    let mut s = open(&dir);
    s.resume();
    assert_eq!(s.screen, screen);
    assert_eq!(s.flow.run().expect("a run").at(), Some(node));
    match s.screen {
        Screen::Chest => s.leave_chest(),
        Screen::Shop => s.leave_shop(),
        Screen::Rest => play_rest(&mut s),
        Screen::Event => play_event(&mut s),
        other => panic!("{other:?}"),
    }
    while s.screen != Screen::Map {
        step(&mut s, "first node");
    }
    let floor_1 = titles(s.journal())
        .iter()
        .filter(|t| t.starts_with("Floor 1:"))
        .count();
    assert_eq!(floor_1, 1, "{:?}", titles(s.journal()));
}

/// In a fight the journal stops at what the board has shown: not the end of the fight before it is seen.
#[test]
fn a_fight_shows_only_what_was_shown() {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "5".into();
    s.start_run();
    while s.screen != Screen::Fight {
        step(&mut s, "to a fight");
    }
    let rows = s.journal_rows(0);
    let last = rows.last().expect("rows");
    assert!(last.kind == RowKind::Title && last.text.starts_with("This fight so far: "));
    assert_eq!(s.journal_rows(3).len(), rows.len() + 3);
    let _ = play(&mut s, "the fight");
    let len = s.bout.game().expect("a fight").log().len();
    let shown: Vec<String> = s
        .journal_rows(len - 2)
        .into_iter()
        .map(|r| r.text)
        .collect();
    let spoiled = |l: &String| {
        l.starts_with("Fight log: ") || l.starts_with("Won the fight") || l == "Lost the fight."
    };
    assert!(
        !shown.iter().any(spoiled),
        "{:?}",
        &shown[shown.len() - 4..]
    );
    s.continue_run();
    let after: Vec<String> = s.journal_rows(0).into_iter().map(|r| r.text).collect();
    assert!(after.iter().any(|l| l.starts_with("Fight log: ")));
    assert!(!after.iter().any(|l| l.starts_with("This fight so far")));
    let turns = s
        .journal_rows(0)
        .iter()
        .filter(|r| r.kind == RowKind::PlayerTurn)
        .count();
    assert!(turns > 0, "the turns of an old fight are told apart");
}

/// A single fight has only its own lines.
#[test]
fn a_single_fight_shows_its_log() {
    let mut s = Session::new(test_content().clone(), Some(2));
    let _ = play(&mut s, "single");
    let len = s.bout.game().expect("a fight").log().len();
    assert_eq!(s.journal_rows(len).len(), len + 1);
    assert!(s.journal().is_empty() && s.last_journal().is_none());
}

/// A fight lost ends the run at once, and its journal with it; the run-over screen doesn't end it twice.
#[test]
fn a_lost_run_is_archived_at_once() {
    let dir = Folder::new("journal-lost");
    for seed in 0..40 {
        let mut s = begin(&dir, seed);
        s.flow.run_mut().expect("a run").start_life = 100;
        while s.screen == Screen::Map {
            step(&mut s, "to a fight");
        }
        if s.screen != Screen::Fight {
            continue;
        }
        let _ = play(&mut s, "a short fight");
        if s.bout.game().and_then(|g| g.outcome()) != Some(Outcome::Lost) {
            continue;
        }
        let kept = open(&dir)
            .last_journal()
            .cloned()
            .expect("archived at once");
        assert!(titles(&kept).iter().any(|t| t.starts_with("Fight log: ")));
        assert_eq!(lines(&kept).last(), Some(&"The run is lost."));
        s.continue_run();
        assert_eq!(s.screen, Screen::RunOver);
        assert_eq!(open(&dir).last_journal(), Some(&kept));
        return;
    }
    panic!("no fight lost with 100 life points");
}

/// Given up, replaced by a new run, or saved before the journal: each says so; a reset erases both.
#[test]
fn the_end_of_a_run_is_told_and_a_reset_erases_the_journals() {
    let dir = Folder::new("journal-end");
    let mut s = begin(&dir, 1);
    s.abandon();
    let given_up = s.last_journal().cloned().expect("archived");
    assert_eq!(lines(&given_up).last(), Some(&"The run was given up."));
    let _ = begin(&dir, 2);
    let mut s = begin(&dir, 3);
    let replaced = s.last_journal().cloned().expect("archived");
    assert!(titles(&replaced)[0].ends_with("seed 2"));
    assert_eq!(
        lines(&replaced).last(),
        Some(&"A new run was started in its place.")
    );
    // A save from before the journal.
    s.keeper.save.journal = Journal::default();
    s.keeper.write();
    let s = reopen(&dir);
    assert!(lines(s.journal())[0].starts_with("The journal starts here"));
    let mut s = open(&dir);
    s.reset_progress();
    let back = open(&dir);
    assert!(back.last_journal().is_none() && back.keeper.save.journal.is_empty());
}

/// A long fight keeps its start and its end; a long journal drops its oldest fight logs, never a node.
#[test]
fn the_journal_has_a_size() {
    let mut j = Journal::default();
    j.section("Floor 1".into());
    let log: Vec<String> = (0..1000)
        .map(|i| format!("line {i} {}", "x".repeat(200)))
        .collect();
    j.fight("Fight log: long".into(), &log);
    let fight = &j.sections[1].lines;
    assert_eq!(fight.len(), FIGHT_LINES + 1);
    assert!(fight[0].starts_with("line 0 ") && fight[FIGHT_LINES].starts_with("line 999 "));
    for floor in 2..20 {
        j.section(format!("Floor {floor}"));
        j.line(format!("Took card {floor}."));
        j.fight(format!("Fight log: {floor}"), &log);
        assert!(j.size() <= BYTES, "{}", j.size());
    }
    let kept = j.sections.iter().filter(|x| x.fight && x.lines.len() > 1);
    assert!(j.sections[1].lines.len() == 1 && kept.count() > 0);
    assert_eq!(
        lines(&j).iter().filter(|l| l.starts_with("Took")).count(),
        18
    );
    let rows = j.rows();
    assert_eq!(journal::pages(rows.len(), 40), rows.len().div_ceil(40));
    let last = journal::page(&rows, 40, usize::MAX);
    assert_eq!(last.last(), rows.last());
}
