//! The event stream tells everything: a mirror of the fight built only from events stays equal
//! to the engine. A card moved without an event (or with a wrong index) fails it.

use super::*;
use crate::bot;
use crate::run::reward::reward_pool;
use std::collections::BTreeSet;

use super::support::mirror::Mirror;

/// The name of an event (or of a spot), without its values.
fn name(x: &impl std::fmt::Debug) -> String {
    let s = format!("{x:?}");
    s.split(['(', ' ', '{']).next().unwrap_or_default().into()
}

/// A fight to play: `random` takes random legal actions instead of the bot's.
#[derive(Clone, Copy)]
struct Fight<'a> {
    enemy: &'a str,
    seed: u64,
    setup: &'a Setup,
    random: bool,
}

/// Plays a stepping fight, the mirror checked after every `apply` and `step`.
/// Adds what was seen to `seen`.
fn play(c: &Content, fight: Fight, seen: &mut BTreeSet<String>) {
    let Fight {
        enemy,
        seed,
        setup,
        random,
    } = fight;
    let mut g = fight_with(c, "dirgewrought", enemy, seed, setup).unwrap();
    let mut mirror = Mirror::start(c, &g, setup);
    let mut rng = Rng::new(seed + 1000);
    for n in 0..5000 {
        for e in g.take_events() {
            mirror.read(&g, &e);
            seen.insert(name(&e));
            if let GameEvent::Moved { from, to, .. } = &e {
                seen.insert(format!("{}>{}", name(&from.spot), name(&to.spot)));
            }
        }
        mirror.assert_same(&g, &format!("{enemy} seed {seed} update {n}"));
        assert!(g.take_events().is_empty());
        if g.outcome.is_some() {
            return;
        }
        if g.busy() {
            g.step();
            continue;
        }
        let acts = g.legal_actions();
        let a = if random {
            acts[rng.below(acts.len())].clone()
        } else {
            bot::choose(&g, &acts)
        };
        g.apply(a).unwrap();
    }
    panic!("{enemy} seed {seed}: never ends");
}

/// The starter, then decks with every reward card, staple, event card and relic: two power loadouts, and as many
/// Vestiges rewards as fit, each taken in turn.
fn setups(c: &Content) -> Vec<Setup> {
    let a = c.archetype("dirgewrought").unwrap();
    let stepping = Setup {
        stepping: true,
        ..Setup::default()
    };
    let ids = |extra: bool| -> Vec<String> {
        reward_pool(c, "dirgewrought", 0)
            .into_iter()
            .filter(|&id| c.cards.get(id).kind.is_vestige() == extra)
            .map(|id| c.cards.get(id).id.clone())
            .collect()
    };
    let (mut main, extras) = (ids(false), ids(true));
    let generic = c.cards_from(content::GENERIC).into_iter();
    main.extend(generic.map(|id| c.cards.get(id).id.clone()));
    let room = c.rules.deck.vestiges_max - c.expand(&a.starter.extra).len();
    let powers: Vec<String> = a.powers.iter().map(|p| p.id.clone()).collect();
    let size = c.rules.energy.loadout;
    let relics: Vec<String> = a
        .relics
        .iter()
        .filter(|r| !r.draft)
        .chain(&c.relics)
        .map(|r| r.id.clone())
        .collect();
    let mut out = vec![stepping.clone()];
    for loadout in [&powers[..size], &powers[powers.len() - size..]] {
        for i in 0..extras.len().div_ceil(room).max(1) {
            let mut add = main.clone();
            add.extend(extras.iter().cycle().skip(i * room).take(room).cloned());
            out.push(Setup {
                add,
                powers: loadout.to_vec(),
                relics: relics.clone(),
                player_life: Some(7600),
                ..stepping.clone()
            });
        }
    }
    out
}

#[test]
fn events_rebuild_the_fight() {
    let c = test_content();
    let mut seen = BTreeSet::new();
    for enemy in [
        "ringborn",
        "gleaners",
        "thornledger",
        "burrowers",
        "symbiotes",
        "mire",
        "lychgate",
        "verdant_verdict",
    ] {
        for setup in setups(c) {
            for seed in 1..=30 {
                let fight = Fight {
                    enemy,
                    seed,
                    setup: &setup,
                    random: false,
                };
                play(c, fight, &mut seen);
                let random = Fight {
                    random: true,
                    ..fight
                };
                play(c, random, &mut seen);
            }
        }
    }
    // Every kind of event happened: the test can't pass by recording nothing.
    for kind in [
        "Moved",
        "TurnedUp",
        "Shuffled",
        "Equipped",
        "Attack",
        "Activated",
        "Negated",
        "LifeChanged",
        "Fatigue",
        "Counters",
        "StatsChanged",
        "Energy",
        "PowerChanged",
        "TurnStarted",
        "Logged",
        "Ended",
    ] {
        assert!(seen.contains(kind), "no {kind} event");
    }
    // Only monsters going back to the enemy's pool leave the fight (a summon with no room
    // would lose its card).
    let lost: Vec<_> = seen.iter().filter(|s| s.ends_with(">Outside")).collect();
    assert_eq!(lost, ["Monster>Outside"]);
}

#[test]
fn nothing_is_recorded_without_stepping() {
    let mut g = starter(1, true);
    bot::play_out(&mut g, &mut bot::Greedy, bot::MAX_STEPS, |g, _| {
        assert!(g.take_events().is_empty());
    });
    assert!(g.outcome.is_some(), "never ends");
}
