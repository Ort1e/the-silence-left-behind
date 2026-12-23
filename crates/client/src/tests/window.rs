//! What surrounds the fight: the command line, the sound, the bar that tells the enemy's answer.

use super::{app, fight, play, start, test_content};
use crate::arguments;
use crate::fight::hud::PowerBox;
use crate::look::card;
use crate::state::Fight;
use crate::state::Step;
use crate::target::{Key, Target};
use bevy::prelude::*;
use duel_core::{Outcome, PlayerAction};
use presenter::{Cue, Screen};

fn words(s: &str) -> Vec<String> {
    s.split_whitespace().map(str::to_owned).collect()
}

/// The bot's choice, and its place in the legal actions.
fn choice(f: &Fight) -> (PlayerAction, usize) {
    let g = f.game().expect("a fight");
    let i = duel_core::bot::pick(g);
    (g.legal_actions()[i].clone(), i)
}

#[test]
fn the_command_line_starts_a_stepped_fight() {
    let line = "7 dirgewrought ringborn --powers finale,cadenza --mute";
    let (start, muted) = arguments::parse(words(line)).expect("arguments parse");
    assert!(muted);
    let mut app = app(Fight::new(test_content().clone(), start.expect("a fight"), muted).instant());
    let f = fight(&mut app);
    assert!(f.error().is_none() && f.session.screen == Screen::Fight && f.muted());
    assert_eq!(f.session.seed, 7);
    let g = f.game().expect("a fight");
    assert!(g.stepping());
    assert_eq!(g.enemy_ai().def.id, "ringborn");
    play(&mut app, false, "command line");

    let (start, muted) = arguments::parse(vec![]).expect("no arguments");
    assert!(start.is_none() && !muted, "the start menu");
    assert!(arguments::parse(words("seven")).is_err());
    assert!(arguments::parse(words("7 --powers")).is_err());
}

/// M and its button, in a fight and on a screen.
#[test]
fn the_sound_can_be_cut_anywhere() {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 0, false);
    for mut f in [
        Fight::new(c.clone(), start, false).instant(),
        Fight::open(c.clone(), false),
    ] {
        f.click(Target::Mute);
        assert!(f.muted() && f.session.settings().muted && f.loudness() == 0.0);
        f.key(Key::Mute);
        assert!(!f.muted() && f.loudness() > 0.0);
    }
    // `--mute` is for the session: the save isn't muted, the first M brings the sound back.
    let mut f = Fight::open(c.clone(), true);
    assert!(f.muted() && !f.session.settings().muted);
    f.key(Key::Mute);
    assert!(!f.muted() && !f.session.settings().muted);
}

/// A fight makes the expected sounds and ends on the sound of its outcome, once. An attack that
/// deals damage in the same update is heard as the damage, so a fight may have no `Attack`.
#[test]
fn fights_make_sounds() {
    let c = test_content();
    let mut attacks = 0;
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        let mut f = Fight::new(c.clone(), start(c, &enemy, 1, false), true).instant();
        let mut heard = Vec::new();
        let mut steps = 0;
        while !f.over() {
            if f.session.bout.busy() {
                f.click(Target::Next);
            } else {
                let (_, i) = choice(&f);
                f.play(Step::Act(i));
            }
            heard.extend(f.playback.take_effects().2.into_iter().max());
            steps += 1;
            assert!(steps < 5000, "{enemy}: never ends");
        }
        attacks += heard.iter().filter(|&&c| c == Cue::Attack).count();
        for cue in [Cue::Summon, Cue::Damage, Cue::Card] {
            assert!(heard.contains(&cue), "{enemy}: no {cue:?} in {heard:?}");
        }
        let end = match f.game().and_then(|g| g.outcome()) {
            Some(Outcome::Won) => Cue::Win,
            _ => Cue::Lose,
        };
        assert_eq!(heard.last(), Some(&end), "{enemy}");
        assert_eq!(heard.iter().filter(|&&c| c == end).count(), 1, "{enemy}");
    }
    assert!(attacks > 0, "no attack is heard");
}

/// An enemy card that answers your action is told in the bar, until you act again.
#[test]
fn an_enemy_answer_is_told_in_the_bar() {
    let c = test_content();
    for seed in 0..50 {
        let mut app = app(Fight::new(c.clone(), start(c, "ringborn", seed, false), true).instant());
        while !fight(&mut app).over() {
            if fight(&mut app).session.bout.busy() {
                fight(&mut app).click(Target::Skip);
                continue;
            }
            let (_, i) = choice(&fight(&mut app));
            fight(&mut app).play(Step::Act(i));
            let f = fight(&mut app);
            let told = f.session.response_lines().join("  ");
            let g = f.game().expect("a fight");
            // A question to the player goes first in the bar.
            let asked = g.window().is_some() || g.prompt().is_some() || g.choosing_power();
            if told.is_empty() || f.session.bout.busy() || asked || f.over() {
                continue;
            }
            assert_eq!(f.prompt().text, told, "seed {seed}");
            app.update();
            let w = app.world_mut();
            let mut q = w.query::<&Text>();
            assert!(q.iter(w).any(|t| t.0 == told), "seed {seed}: not drawn");
            return;
        }
    }
    panic!("no enemy card answered a player action in 50 fights");
}

/// The power's box has a halo exactly while the power can be used.
#[test]
fn the_power_glows_when_it_is_ready() {
    let c = test_content();
    let start = start(c, &c.enemies[0].id.clone(), 3, true);
    let mut app = app(Fight::new(c.clone(), start, true).instant());
    let (mut lit, mut unlit) = (0, 0);
    for _ in 0..300 {
        app.update();
        let ready = fight(&mut app).glows(Target::Power);
        let mut boxes = app
            .world_mut()
            .query_filtered::<&BoxShadow, With<PowerBox>>();
        let shadow = boxes.single(app.world()).expect("one power box");
        assert_eq!(*shadow != card::shadow(None), ready);
        *(if ready { &mut lit } else { &mut unlit }) += 1;
        let mut f = fight(&mut app);
        if f.over() {
            break;
        } else if f.session.bout.busy() {
            f.click(Target::Next);
        } else {
            let (_, i) = choice(&f);
            f.play(Step::Act(i));
        }
    }
    assert!(lit > 0 && unlit > 0, "lit {lit}, unlit {unlit}");
}

/// The log is for the journal (`presenter::session::journal`) and the report: the rest of the screen is made
/// from the events.
#[test]
fn only_the_journal_reads_the_log() {
    fn files(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for e in std::fs::read_dir(dir).expect("a source folder") {
            let path = e.expect("an entry").path();
            if path.is_dir() && path.file_name().is_some_and(|n| n != "tests") {
                files(&path, out);
            } else if path.extension().is_some_and(|x| x == "rs") {
                out.push(path);
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    files(&root.join("src"), &mut all);
    files(&root.join("../presenter/src"), &mut all);
    for path in all {
        let readers = ["session/journal/record.rs", "session/report.rs"];
        if readers.iter().any(|r| path.ends_with(r)) {
            continue;
        }
        let code = std::fs::read_to_string(&path).expect("readable");
        for line in code.lines() {
            // Its length alone says how much of it the journal shows.
            let read = line.contains("g.log") && !line.contains("g.log().len()");
            assert!(!read, "{}: {line}", path.display());
        }
    }
}
