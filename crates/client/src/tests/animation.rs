//! Fights on the clock: events shown one after the other, at 60 frames a second.

use super::{app, check, fight, start, test_content};
use crate::Playing;
use crate::fight::sync::{Face, Home, Slot, Staged};
use crate::motion::effects::{Acts, Passing};
use crate::motion::tween::Motion;
use crate::state::Fight;
use crate::state::Step;
use crate::target::{Key, Target};
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use duel_core::Zone;
use duel_core::{Content, Kind, PlayerAction, Who};
use presenter::Speed;
use std::time::Duration;

pub(super) fn timed(c: &Content, enemy: &str, seed: u64, speed: Speed) -> App {
    let mut f = Fight::new(c.clone(), start(c, enemy, seed, true), true);
    f.session.speed = speed;
    let mut app = app(f);
    let frame = Duration::from_micros(16_667);
    app.insert_resource(TimeUpdateStrategy::ManualDuration(frame));
    app
}

/// Until nothing is shown anymore and the player must act.
pub(super) fn wait(app: &mut App) {
    for _ in 0..6000 {
        let f = fight(app);
        if f.over() && !f.playback.playing() || !f.playback.playing() && !f.session.bout.busy() {
            return;
        }
        app.update();
    }
    panic!("the queue never drains");
}

fn rest(app: &mut App) {
    for _ in 0..120 {
        app.update();
    }
    let w = app.world_mut();
    assert_eq!(w.query::<&Passing>().iter(w).count(), 0, "effects stay");
    for m in w.query::<&Motion>().iter(w) {
        assert!(!m.moving(), "{m:?}");
    }
}

pub(super) fn choice(app: &mut App) -> (PlayerAction, usize) {
    let f = fight(app);
    let g = f.game().expect("a fight");
    let i = duel_core::bot::pick(g);
    (g.legal_actions()[i].clone(), i)
}

#[test]
fn timed_fights_drain_and_match() {
    let c = test_content();
    for (n, enemy) in c.enemies.iter().map(|e| e.id.clone()).enumerate() {
        let mut app = timed(c, &enemy, n as u64, Speed::Fast);
        let mut windows = 0;
        for step in 0.. {
            assert!(step < 400, "never ends");
            wait(&mut app);
            app.update();
            check(&mut app, &format!("{enemy} {step}"));
            if fight(&mut app).over() {
                break;
            }
            windows += usize::from(fight(&mut app).game().is_some_and(|g| g.window().is_some()));
            let (_, i) = choice(&mut app);
            fight(&mut app).play(Step::Act(i));
            // Nothing is asked before it is shown.
            let f = fight(&mut app);
            if f.playback.playing() {
                assert!(f.next_picks().is_empty() && f.prompt().buttons.is_empty());
                assert!(f.picker().is_empty() && f.attack_window().is_none());
            }
        }
        rest(&mut app);
        assert!(app.world().resource::<Acts>().none(), "{enemy}: {windows}");
    }
}

/// From the hand to the field it is the same entity.
#[test]
fn a_summoned_card_keeps_its_entity() {
    let c = test_content();
    let mut app = timed(c, &c.enemies[0].id.clone(), 42, Speed::Normal);
    wait(&mut app);
    app.update();
    let found = {
        let f = fight(&mut app);
        let acts = f.game().expect("a fight").legal_actions();
        acts.iter().enumerate().find_map(|(i, a)| match a {
            PlayerAction::NormalSummon {
                hand,
                tributes,
                defense: false,
            } if tributes.is_empty() => Some((i, *hand)),
            _ => None,
        })
    };
    let (i, hand) = found.expect("a summon");
    let at = |app: &mut App, t: Target| {
        let w = app.world_mut();
        let mut q = w.query_filtered::<(Entity, &Slot), With<Staged>>();
        q.iter(w).find(|(_, s)| s.target == t).map(|(e, _)| e)
    };
    let e = at(&mut app, Target::Hand(hand)).expect("a card");
    fight(&mut app).play(Step::Act(i));
    let mut moved = false;
    for _ in 0..200 {
        app.update();
        moved |= app.world().get::<Motion>(e).is_some_and(|m| m.moving());
    }
    let zone = (0..3).map(|z| Target::Field(Who::Player, Zone::Monster(z)));
    assert!(zone.into_iter().any(|t| at(&mut app, t) == Some(e)) && moved);
}

/// A click while cards move finishes them; it acts only on the card it was aimed at.
#[test]
fn a_click_fast_forwards() {
    let c = test_content();
    let mut app = timed(c, &c.enemies[0].id.clone(), 42, Speed::Normal);
    app.update();
    assert!(fight(&mut app).playback.playing(), "the opening is dealt");
    let before = fight(&mut app).game().map(|g| g.log().len());
    fight(&mut app).click(Target::EndTurn);
    assert!(!fight(&mut app).playback.playing());
    let after = fight(&mut app).game().map(|g| g.log().len());
    assert_eq!(before, after, "the click only finished the opening");
    wait(&mut app);
    // Your own action: a click on a card that stays there isn't lost.
    let (a, i) = choice(&mut app);
    assert_ne!(a, PlayerAction::EndTurn);
    fight(&mut app).play(Step::Act(i));
    let own = fight(&mut app).playback.playing();
    fight(&mut app).key(Key::EndTurn);
    let f = fight(&mut app);
    let asked = f
        .game()
        .is_some_and(|g| g.prompt().is_some() || g.window().is_some());
    assert!(own && (asked || f.session.bout.busy()), "the turn is ended");
    fight(&mut app).key(Key::Skip);
    assert!(!fight(&mut app).playback.playing() && !fight(&mut app).session.bout.busy());
    app.update();
    check(&mut app, "skipped");
}

#[test]
fn a_replay_leaves_nothing_behind() {
    let c = test_content();
    let mut app = timed(c, &c.enemies[1].id.clone(), 3, Speed::Normal);
    wait(&mut app);
    for _ in 0..3 {
        let (_, i) = choice(&mut app);
        fight(&mut app).play(Step::Act(i));
        for _ in 0..8 {
            app.update();
        }
        fight(&mut app).click(Target::Replay);
        app.update();
        let w = app.world_mut();
        let stage = w.resource::<Playing>().0.playback.stage().clone();
        let shown = w.query::<&Staged>().iter(w).count();
        let n = stage.player.hand.len() + stage.player.played.len();
        assert_eq!(shown, n, "only the dealt cards");
        wait(&mut app);
    }
    app.update();
    check(&mut app, "replayed");
    rest(&mut app);
}

/// Manual: the enemy turn waits for "Next"; the other speeds run it alone.
#[test]
fn the_enemy_turn_runs_by_itself_unless_manual() {
    let c = test_content();
    for speed in Speed::ALL {
        let mut app = timed(c, &c.enemies[0].id.clone(), 42, speed);
        for _ in 0..2000 {
            app.update();
        }
        fight(&mut app).click(Target::EndTurn);
        for _ in 0..3000 {
            app.update();
        }
        let f = fight(&mut app);
        let waiting = f.session.bout.busy() && !f.playback.playing();
        assert_eq!(waiting, speed == Speed::Manual, "{speed:?}");
    }
    let f = Fight::new(c.clone(), start(c, &c.enemies[0].id, 1, false), true);
    assert_eq!(f.session.speed, Speed::Slow, "the default");
}

/// A monster in defense lies on its side, on every board the fights reach.
#[test]
fn defense_is_shown_sideways() {
    let c = test_content();
    let (mut lying, mut standing) = (0, 0);
    for enemy in ["thornledger", "burrowers"] {
        let mut app = timed(c, enemy, 1, Speed::Fast);
        for _ in 0..40 {
            wait(&mut app);
            rest(&mut app);
            let w = app.world_mut();
            let mut q = w.query_filtered::<(&Slot, &Face, &Motion), With<Staged>>();
            for (s, face, m) in q.iter(w) {
                let Target::Field(_, zone) = s.target else {
                    continue;
                };
                let down = !face.0.attack_position;
                assert!(!down || matches!(zone, Zone::Monster(_)));
                assert_eq!(m.now.angle.abs() > 1.5, down, "{:?}", face.0);
                lying += usize::from(down);
                standing += usize::from(!down);
            }
            if fight(&mut app).over() {
                break;
            }
            let (_, i) = choice(&mut app);
            fight(&mut app).play(Step::Act(i));
        }
    }
    assert!(lying > 5 && standing > 5, "{lying} {standing}");
}

/// Emerging, it gets up: the same card, animated.
#[test]
fn a_monster_gets_up_when_it_leaves_defense() {
    let c = test_content();
    let mut app = timed(c, "burrowers", 1, Speed::Fast);
    let lying = |f: &Fight| {
        let zones = f.playback.stage().enemy.monsters.iter().flatten();
        zones
            .filter(|m| !m.view.attack_position)
            .map(|m| m.id)
            .next()
    };
    let mut id = None;
    for _ in 0..40 {
        wait(&mut app);
        rest(&mut app);
        id = lying(&fight(&mut app));
        if id.is_some() {
            break;
        }
        let (_, i) = choice(&mut app);
        fight(&mut app).play(Step::Act(i));
    }
    let id = id.expect("a monster in defense");
    let angle = |app: &mut App| {
        let w = app.world_mut();
        let mut q = w.query::<(&Staged, &Motion)>();
        let m = q.iter(w).find(|(s, _)| s.0 == id).expect("still there").1;
        m.now.angle.abs()
    };
    assert!(angle(&mut app) > 1.5);
    let mut f = fight(&mut app);
    let monsters = f.playback.stage_mut().enemy.monsters.iter_mut().flatten();
    for m in monsters.filter(|m| m.id == id) {
        m.view.attack_position = true;
    }
    f.touched();
    for _ in 0..4 {
        app.update();
    }
    let on_the_way = angle(&mut app);
    assert!(on_the_way > 0.0 && on_the_way < 1.5, "{on_the_way}");
    rest(&mut app);
    assert_eq!(angle(&mut app), 0.0);
}

/// Does a card of the player head for the played spot while the chosen action is shown? `act` picks the
/// action, told the kind of each hand card.
fn visits_the_played_spot(act: fn(&PlayerAction, &[Kind]) -> bool) -> bool {
    let c = test_content();
    for seed in 0..200 {
        let mut app = timed(c, &c.enemies[0].id, seed, Speed::Normal);
        wait(&mut app);
        app.update();
        let f = fight(&mut app);
        let shown = &f.playback.stage().player.hand;
        let g = f.game().expect("a fight");
        let hand: Vec<_> = shown
            .iter()
            .filter_map(|c| c.view.card)
            .map(|c| g.card(c).kind)
            .collect();
        let acts = f.game().expect("a fight").legal_actions();
        let Some(i) = acts.iter().position(|a| act(a, &hand)) else {
            continue;
        };
        let spot = crate::layout::preview_card();
        fight(&mut app).play(Step::Act(i));
        let mut visits = false;
        for _ in 0..200 {
            app.update();
            let w = app.world_mut();
            let mut q = w.query::<&Home>();
            visits |= q.iter(w).any(|h| h.rect == spot);
        }
        return visits;
    }
    panic!("no seed offers the action");
}

#[test]
fn a_summoned_monster_skips_the_played_spot() {
    assert!(!visits_the_played_spot(|a, _| matches!(
        a,
        PlayerAction::NormalSummon { tributes, .. } if tributes.is_empty()
    )));
}

/// It activates before it takes its zone: it waits in the hand meanwhile.
#[test]
fn a_continuous_spell_skips_the_played_spot() {
    assert!(!visits_the_played_spot(|a, hand| matches!(
        a,
        PlayerAction::ActivateSpell { hand: i, .. } if hand[*i] != Kind::Spell
    )));
}

/// It has no zone: it is read on the played spot.
#[test]
fn a_normal_spell_is_shown_on_the_played_spot() {
    assert!(visits_the_played_spot(|a, hand| matches!(
        a,
        PlayerAction::ActivateSpell { hand: i, .. } if hand[*i] == Kind::Spell
    )));
}

/// A spell, or the copy of a trap or of an effect at work, stays on the played spot long enough to be read.
#[test]
fn a_card_at_work_stays_on_the_played_spot() {
    let c = test_content();
    let mut shown = 0;
    let mut copies = 0;
    for (n, enemy) in c.enemies.iter().map(|e| e.id.clone()).enumerate() {
        let mut app = timed(c, &enemy, n as u64, Speed::Normal);
        let mut since: Vec<(u32, u32)> = Vec::new();
        let mut frame = 0;
        for _ in 0..40 {
            loop {
                app.update();
                frame += 1;
                let f = fight(&mut app);
                let now = f.playback.stage().on_show();
                copies += u32::from(f.playback.stage().has_copy());
                for &(id, at) in since.iter().filter(|(id, _)| !now.contains(id)) {
                    // 1.2 s is 72 frames; the clock may run a few behind.
                    let frames = frame - at;
                    assert!(
                        frames >= 62,
                        "{enemy}: card {id} left after {frames} frames"
                    );
                }
                since.retain(|(id, _)| now.contains(id));
                for id in now {
                    if !since.iter().any(|&(i, _)| i == id) {
                        since.push((id, frame));
                        shown += 1;
                    }
                }
                let idle = !f.playback.playing() && (f.over() || !f.session.bout.busy());
                if idle {
                    break;
                }
                assert!(frame < 40_000, "the queue never drains");
            }
            if fight(&mut app).over() {
                break;
            }
            let (_, i) = choice(&mut app);
            fight(&mut app).play(Step::Act(i));
        }
    }
    assert!(shown > 10 && copies > 0, "{shown} {copies}");
}
