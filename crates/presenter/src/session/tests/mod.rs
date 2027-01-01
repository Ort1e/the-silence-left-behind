//! Whole fights and runs, with no window.

mod analytics;
mod answers;
mod binder;
mod challenge;
mod collection;
mod console;
mod event;
mod flavor;
mod fresh;
mod inventory;
mod journal;
mod notes;
mod report;
mod route;
mod save;
mod shop;
mod story;
mod traveler;
mod tutorial;
mod unlock;
mod watch;

use super::*;
use crate::Cue;
use crate::view::EventView;
use duel_core::test_support::test_content;
use duel_core::{Outcome, PlayerAction};

/// The sounds of the events since the last call.
fn heard(s: &mut Session) -> Vec<Cue> {
    s.bout
        .take_events()
        .iter()
        .filter_map(EventView::cue)
        .collect()
}

/// Plays the fight to its end (the bot picks) and returns every cue, in order.
fn play(s: &mut Session, label: &str) -> Vec<Cue> {
    let mut cues = heard(s);
    for _ in 0..20000 {
        let Some(g) = &s.bout.game() else {
            panic!("{label}: no fight");
        };
        if g.outcome().is_some() {
            cues.extend(heard(s));
            return cues;
        }
        if g.busy() {
            s.next();
        } else {
            let index = duel_core::bot::pick(g);
            s.apply(index);
            assert!(s.error.is_none(), "{label}: {:?}", s.error);
        }
        cues.extend(heard(s));
    }
    panic!("{label}: fight never ends");
}

/// Every fight makes the expected sounds, and ends on the sound of its outcome, once.
#[test]
fn fights_give_every_cue() {
    for seed in 0..6 {
        let mut s = Session::new(test_content().clone(), Some(seed));
        let cues = play(&mut s, &format!("seed {seed}"));
        for cue in [Cue::Card, Cue::Summon, Cue::Attack, Cue::Damage] {
            assert!(cues.contains(&cue), "seed {seed}: no {cue:?} in {cues:?}");
        }
        let end = match s.bout.game().and_then(|g| g.outcome()) {
            Some(Outcome::Won) => Cue::Win,
            _ => Cue::Lose,
        };
        assert_eq!(cues.last(), Some(&end), "seed {seed}");
        assert_eq!(cues.iter().filter(|&&c| c == end).count(), 1);
    }
}

#[test]
fn setup_starts_a_fight_with_rewards_against_every_enemy() {
    for enemy in &test_content().enemies {
        let mut s = Session::new(test_content().clone(), None);
        assert!(s.screen == Screen::Menu && s.bout.game().is_none());
        s.open_setup();
        assert_eq!(s.screen, Screen::Setup);
        s.setup.seed = "12".into();
        s.setup.enemy = enemy.id.clone();
        let c = test_content();
        crate::intent::tests::every_reward_that_fits(c, &mut s.setup.rewards);
        for p in &mut s.setup.powers {
            p.on = ["finale", "interlude", "cadenza"].contains(&p.id.as_str());
        }
        s.start_from_setup();
        assert_eq!(s.screen, Screen::Fight, "{:?}", s.setup.error);
        let g = s.bout.game().expect("fight started");
        assert!(g.stepping());
        assert_eq!(g.player().vestiges.len(), 5, "the rewards are in");
        assert!(!s.bout.take_events().is_empty(), "the opening hand is told");
        play(&mut s, &enemy.id);
    }
    let mut s = Session::new(test_content().clone(), None);
    s.open_setup();
    s.setup.seed = "x".into();
    s.start_from_setup();
    assert!(s.setup.error.is_some() && s.screen == Screen::Setup);
}

/// A whole run: map, fights, rewards, until it is won or lost.
#[test]
fn whole_runs() {
    use duel_core::RunState;
    for seed in 20..23 {
        let mut s = Session::new(test_content().clone(), None);
        s.setup.seed = seed.to_string();
        s.start_run();
        let mut fights = 0;
        loop {
            assert!(s.error.is_none(), "seed {seed}: {:?}", s.error);
            match s.screen {
                Screen::Map => {
                    let node = s.flow.run().expect("a run").choices()[0];
                    s.pick_node(node);
                }
                Screen::Fight => {
                    play(&mut s, &format!("run {seed} fight {fights}"));
                    fights += 1;
                    s.continue_run();
                }
                Screen::Reward => {
                    for slot in [0, 1, 2] {
                        s.toggle_reward(slot);
                    }
                    assert_eq!(s.flow.picked(), vec![0, 1]);
                    let deck = s.run_deck();
                    let rank = |(c, _): &(_, usize)| crate::view::deck_key(&s.content.cards, *c);
                    assert!(deck.is_sorted_by_key(rank));
                    let cards = s.flow.run().expect("a run").cards.len();
                    s.take_rewards();
                    assert_eq!(s.flow.run().expect("a run").cards.len(), cards + 2);
                }
                Screen::Chest => s.leave_chest(),
                Screen::Shop => s.leave_shop(),
                Screen::Rest => play_rest(&mut s),
                Screen::Event => play_event(&mut s),
                Screen::Gear => s.take_gear(),
                Screen::Upgrade => {
                    s.take_upgrade();
                    assert_eq!(s.screen, Screen::Upgrade, "nothing picked");
                    s.flow.pick_upgrade(0);
                    s.flow.pick_upgrade(1);
                    assert_eq!(s.flow.picked(), vec![1]);
                    s.take_upgrade();
                }
                Screen::RunOver => {
                    let run = s.flow.run().expect("a run");
                    assert!(matches!(run.state, RunState::Won | RunState::Lost));
                    break;
                }
                other => panic!("seed {seed}: {other:?} mid-run"),
            }
            assert!(fights < 50, "seed {seed}: run never ends");
        }
        s.open_menu();
        assert!(s.screen == Screen::Menu && s.flow.run().is_none());
    }
}

/// The turn starts of the log are told apart from its other lines, with their side.
#[test]
fn turn_headers_match_the_log() {
    for seed in 0..10 {
        let mut s = Session::new(test_content().clone(), Some(seed));
        play(&mut s, &format!("seed {seed}"));
        let g = s.bout.game().expect("fight");
        for (i, line) in g.log().iter().enumerate() {
            let expected = match s.bout.header(i) {
                Some(h) if h.who == Who::Enemy => format!("--- Enemy turn {} ---", h.turn),
                Some(h) => format!("--- Your turn {} ---", h.turn),
                None => {
                    assert!(!line.starts_with("---"), "seed {seed}: {line}");
                    continue;
                }
            };
            assert_eq!(*line, expected, "seed {seed}");
        }
    }
}

/// An enemy card that answers your action shows; damage to the enemy isn't an answer.
#[test]
fn enemy_answers_are_told_apart_from_enemy_damage() {
    let (mut answers, mut damage) = (0, 0);
    for seed in 0..40 {
        let mut s = Session::start(
            test_content().clone(),
            seed,
            Some("dirgewrought".into()),
            Some("ringborn".into()),
            Setup::default(),
        );
        while let Some(g) = &s.bout.game()
            && g.outcome().is_none()
        {
            if g.busy() {
                s.next();
                assert!(
                    s.response_lines().is_empty(),
                    "an answer lasts until the next step"
                );
                continue;
            }
            let index = duel_core::bot::pick(g);
            let responding = g.window().is_some();
            let before = g.log().len();
            s.bout.take_events();
            s.apply(index);
            let answered = s.bout.take_events().iter().any(|e| {
                matches!(
                    e,
                    EventView::Activated {
                        who: Who::Enemy,
                        ..
                    }
                )
            });
            let told = !s.response_lines().is_empty();
            if answered && !responding {
                assert!(told, "seed {seed}: an enemy answer is not told");
                answers += 1;
            }
            let g = s.bout.game().expect("fight");
            let hurt = g.log()[before..]
                .iter()
                .any(|l| l.starts_with("Enemy takes"));
            if hurt && !told {
                damage += 1;
            }
        }
    }
    assert!(
        answers > 0 && damage > 0,
        "{answers} answers, {damage} hits"
    );
}

/// Sovereign of the Ring negates your spell with nothing of its own activated: that is an answer too.
#[test]
fn a_negated_card_of_yours_is_an_answer() {
    use duel_core::game::FieldMonster;
    let setup = Setup {
        player_first: Some(true),
        ..Setup::default()
    };
    let mut s = Session::start(
        test_content().clone(),
        1,
        None,
        Some("ringborn".into()),
        setup,
    );
    let g = s.bout.game_mut().expect("fight");
    let find = |f: &dyn Fn(&duel_core::CardDef) -> bool| {
        g.reg().cards.iter().position(f).expect("card exists")
    };
    let sovereign = find(&|d| d.id == "rb_sovereign_of_the_ring");
    let spell = find(&|d| d.kind == duel_core::Kind::FieldSpell && !d.draft);
    g.enemy_mut().monsters[0] = Some(FieldMonster::new(sovereign, true));
    g.player_mut().hand = vec![spell];
    let index = g
        .legal_actions()
        .iter()
        .position(|a| matches!(a, PlayerAction::ActivateSpell { .. }))
        .expect("a playable spell");
    s.apply(index);
    assert!(s.error.is_none(), "{:?}", s.error);
    let lines = s.response_lines();
    assert!(lines.iter().any(|l| l.contains(" negates ")), "{lines:?}");
}

/// Plays the open event: its first choice (and first cards: a swap asks twice) that doesn't lose the run, then leaves.
fn play_event(s: &mut Session) {
    let all = 0..s.content.cards.cards.len();
    while s.flow.event_step() != Some(&duel_core::run::EventStep::Done) {
        let run = s.flow.run().expect("a run");
        let i = run.safe_event_choices(&s.content)[0];
        s.choose_event(i);
        while let Some(card) = all.clone().find(|&c| s.card_offers(c)) {
            s.pick_card(card);
            s.take_card();
            assert!(s.error.is_none(), "{:?}", s.error);
        }
    }
    s.leave_event();
    // No power left to give: a card reward, none taken.
    if s.screen == Screen::Reward {
        s.take_rewards();
    }
    assert!(s.error.is_none() && s.screen == Screen::Map);
}

/// Swaps the first swappable card for the first one offered at the open rest site, then leaves.
fn play_rest(s: &mut Session) {
    let deck = s.run_deck().iter().map(|x| x.1).sum::<usize>();
    s.prepare();
    s.card_back();
    s.prepare();
    let all = 0..s.content.cards.cards.len();
    let card = all.clone().find(|&c| s.card_offers(c));
    s.pick_card(card.expect("a card to give up"));
    s.take_card();
    let offered = all.into_iter().find(|&c| s.card_offers(c));
    s.pick_card(offered.expect("a card on offer"));
    s.take_card();
    assert_eq!(s.run_deck().iter().map(|x| x.1).sum::<usize>(), deck);
    s.leave_rest();
    assert!(s.error.is_none() && s.screen == Screen::Map);
}

/// An event that takes the last life ends the run on the run-over screen.
#[test]
fn an_event_can_lose_the_run() {
    let mut s = Session::new(test_content().clone(), None);
    s.start_run();
    let run = s.flow.run_mut().expect("a run");
    run.start_life = 300;
    run.state = duel_core::RunState::Event(duel_core::run::EventState::open("hollow_well"));
    s.screen = Screen::Event;
    s.choose_event(0);
    assert_eq!(s.screen, Screen::RunOver);
}

/// A skipped fight leaves the run as a real win with that life would.
#[test]
fn a_skipped_fight_is_a_win() {
    let mut s = Session::new(test_content().clone(), None);
    s.setup.seed = "1".into();
    s.start_run();
    s.win_fight(1000);
    assert_eq!(s.screen, Screen::Map, "no fight to win");
    let node = |s: &Session| s.flow.run().expect("run").choices()[0];
    while s.screen != Screen::Fight {
        s.pick_node(node(&s));
        if s.screen == Screen::Event {
            play_event(&mut s)
        }
    }
    let mut real = s.flow.run().cloned().expect("run");
    let full = real.start_life;
    real.end_fight(&s.content, Outcome::Won, full / 2, None)
        .expect("won");
    s.win_fight(full / 2);
    let run = s.flow.run().expect("run");
    assert!(run.state == real.state && run.start_life == real.start_life);
    assert!(run.start_life < full);
    assert!(s.bout.game().is_none() && !s.bout.busy());
    assert!(s.bout.take_events().is_empty());
    // Enough steps for every biome.
    for _ in 0..50 * s.content.biomes.len() {
        match s.screen {
            Screen::Map => s.pick_node(node(&s)),
            Screen::Fight => s.win_fight(i32::MAX),
            Screen::Reward => {
                s.flow.set_picked((0..s.reward_picks()).collect());
                s.take_rewards();
            }
            Screen::Chest => s.leave_chest(),
            Screen::Shop => s.leave_shop(),
            Screen::Rest => play_rest(&mut s),
            Screen::Event => play_event(&mut s),
            Screen::Gear => s.take_gear(),
            Screen::Upgrade => {
                s.flow.pick_upgrade(0);
                s.take_upgrade();
            }
            _ => break,
        }
        assert!(s.error.is_none(), "{:?}", s.error);
    }
    assert!(
        s.flow
            .run()
            .is_some_and(|r| r.state == duel_core::RunState::Won)
    );
}
