use super::*;
use duel_core::rng::Rng;
use duel_core::{Content, Setup};
use std::collections::BTreeSet;

/// Every legal action is reached by clicks, in any pick order, and by nothing but itself.
fn check_reachable(g: &Game, label: &str) -> usize {
    let acts = g.legal_actions();
    let mut confirms = 0;
    for (i, a) in acts.iter().enumerate() {
        let intent = Intent::of(g, a);
        let mut orders = vec![intent.picks.clone()];
        orders.push(intent.picks.iter().rev().copied().collect());
        for order in orders {
            let mut s = Selection::new(g);
            assert!(s.pick(intent.source), "{label}: no source for {a:?}");
            if s.verbs().len() > 1 {
                assert!(s.choose(intent.verb), "{label}: no verb for {a:?}");
            }
            let mut found = s.complete();
            for &p in &order {
                if found.is_some() {
                    break;
                }
                assert!(s.pick(p), "{label}: {p:?} can't be picked for {a:?}");
                found = s.complete();
            }
            let found = found.or_else(|| {
                confirms += 1;
                s.can_confirm()
            });
            let Some(found) = found else {
                panic!("{label}: {a:?} is not reached");
            };
            assert_eq!(&acts[found], a, "{label}: action {i}");
        }
    }
    confirms
}

/// Checked without `Intent::of`: the engine's own words name the verb, and every item is a card
/// that is there.
fn check_meaning(g: &Game, label: &str, seen: &mut BTreeSet<String>) {
    for a in g.legal_actions() {
        let it = Intent::of(g, &a);
        let words = g.describe(&a);
        let verb = match it.verb {
            Verb::Summon => {
                ["Normal summon", "Cortege summon", "Effigy summon"]
                    .iter()
                    .any(|w| words.starts_with(w))
                    || (words.starts_with("Special summon") && words.contains(" in attack"))
            }
            Verb::SummonDefense => {
                (words.starts_with("Normal summon") && words.contains(" in defense"))
                    || (words.starts_with("Special summon") && words.contains(" in defense"))
            }
            Verb::Set => words.starts_with("Set "),
            Verb::Position => words.starts_with("Change "),
            Verb::Discard => words.starts_with("Discard "),
            Verb::Take => words.starts_with("Take "),
            Verb::EndTurn => words == "End turn",
            Verb::Pass => words == "Don't respond",
            Verb::Decline => words == "Don't use it",
            Verb::Attack => words.contains("ttack"),
            Verb::Pick => words.starts_with("Pay with ") || words.starts_with("Shuffle "),
            Verb::Done => words == "Shuffle back the ones picked",
            Verb::Choose | Verb::Activate => {
                !words.starts_with("Set ") && !words.starts_with("Discard ")
            }
        };
        assert!(verb, "{label}: {:?} for {words}", it.verb);
        for item in it.picks.iter().chain([&it.source]) {
            let there = match *item {
                Item::Hand(c) => g.player().hand.contains(&c),
                Item::Graveyard(c) => g.player().graveyard.contains(&c),
                Item::Extra(c) => g.player().vestiges.contains(&c),
                Item::Monster(w, z) => g.side(w).monsters[z].is_some(),
                Item::SpellTrap(w, z) => g.side(w).spell_traps[z].is_some(),
                Item::Field(w) => g.side(w).field_spell.is_some(),
                Item::PowerSlot(s) => s < g.powers().len(),
                Item::Banished(_) | Item::Card(_) | Item::Power | Item::Button(_) => true,
            };
            assert!(there, "{label}: {item:?} isn't there for {words}");
        }
        // A target on the field is on its side, whatever the effect is.
        let target = match &a {
            PlayerAction::ActivateSpell { target, .. }
            | PlayerAction::ActivateTrigger { target, .. } => *target,
            PlayerAction::GraveyardEffect { choice, .. }
            | PlayerAction::MonsterEffect { choice, .. }
            | PlayerAction::UsePower { choice } => *choice,
            _ => None,
        };
        match target {
            Some(Target::OwnMonster(z)) => {
                assert_eq!(it.picks, [Item::Monster(Who::Player, z)], "{label}");
                seen.insert("target own monster".into());
            }
            Some(Target::EnemyMonster(z)) => {
                assert_eq!(it.picks, [Item::Monster(Who::Enemy, z)], "{label}");
                seen.insert("target monster".into());
            }
            Some(Target::EnemySpellTrap(z)) => {
                assert_eq!(it.picks, [Item::SpellTrap(Who::Enemy, z)], "{label}");
                seen.insert("target spell/trap".into());
            }
            Some(Target::EnemyField) => {
                assert_eq!(it.picks, [Item::Field(Who::Enemy)], "{label}");
                seen.insert("target field".into());
            }
            Some(Target::Card(_)) => _ = seen.insert("target card".into()),
            None => {}
        }
        let kind = format!("{a:?}");
        let kind = kind.split([' ', '{']).next().unwrap_or_default();
        seen.insert(kind.into());
        if !it.picks.is_empty() {
            seen.insert(format!("{kind} picks"));
        }
    }
}

/// A card clicked in its pile answers for the same card as a target or a deck pick.
fn check_pile_clicks(g: &Game, seen: &mut BTreeSet<String>) {
    for a in g.legal_actions() {
        let it = Intent::of(g, &a);
        let Some(Item::Card(c)) = it.picks.first().copied() else {
            continue;
        };
        for click in [Item::Graveyard(c), Item::Banished(c), Item::Extra(c)] {
            let mut s = Selection::new(g);
            assert!(s.pick(it.source));
            if s.verbs().len() > 1 {
                assert!(s.choose(it.verb));
            }
            if s.complete().is_some() {
                continue;
            }
            assert!(s.pick(click), "{click:?} isn't a target");
            assert_eq!(s.picks(), [Item::Card(c)]);
            s.unpick(click);
            assert!(s.picks().is_empty());
            seen.insert("pile click".into());
        }
    }
}

/// Every copy of a hand card that can be played is a source.
fn check_copies(g: &Game) {
    let s = Selection::new(g);
    for a in g.legal_actions() {
        if let Item::Hand(c) = Intent::of(g, &a).source {
            for &copy in g.player().hand.iter().filter(|&&x| x == c) {
                assert!(s.sources().contains(&Item::Hand(copy)));
            }
        }
    }
}

/// Turns on every reward card that fits: the main deck ones, and the Vestiges ones up to its limit.
pub(crate) fn every_reward_that_fits(
    c: &Content,
    rewards: &mut [(crate::view::AddCardView, bool)],
) {
    let starter = c
        .archetype("dirgewrought")
        .map_or(0, |a| c.expand(&a.starter.extra).len());
    let room = c.rules.deck.vestiges_max.saturating_sub(starter);
    let mut extra = 0;
    for (r, on) in rewards {
        let vestiges = c.cards.get(c.cards.id(&r.id)).kind.is_vestige();
        extra += usize::from(vestiges);
        *on = !vestiges || extra <= room;
    }
}

/// Reward cards, staples, event cards and powers in: more kinds of actions than the starter.
fn rich_setup(c: &Content) -> Setup {
    let mut state = crate::session::SetupState::new(c, 0);
    every_reward_that_fits(c, &mut state.rewards);
    for p in &mut state.powers {
        p.on = ["finale", "interlude", "cadenza"].contains(&p.id.as_str());
    }
    let mut setup = state.to_setup();
    let generic = c.cards_from(duel_core::content::GENERIC).into_iter();
    setup
        .add
        .extend(generic.map(|id| c.cards.get(id).id.clone()));
    setup
}

/// A fight to play: `random` takes random legal actions instead of the bot's.
#[derive(Clone, Copy)]
struct Fight<'a> {
    enemy: &'a str,
    seed: u64,
    setup: &'a Setup,
    random: bool,
}

fn play(c: &Content, fight: Fight, seen: &mut BTreeSet<String>) {
    let Fight {
        enemy,
        seed,
        setup,
        random,
    } = fight;
    let label = format!("{enemy} seed {seed} random {random}");
    let mut g = duel_core::fight_with(c, "dirgewrought", enemy, seed, setup).expect("fight starts");
    let mut rng = Rng::new(seed + 1000);
    for _ in 0..5000 {
        if g.outcome().is_some() {
            return;
        }
        if g.busy() {
            g.step();
            continue;
        }
        if check_reachable(&g, &label) > 0 {
            seen.insert("confirm".into());
        }
        check_meaning(&g, &label, seen);
        check_pile_clicks(&g, seen);
        check_copies(&g);
        let acts = g.legal_actions();
        let a = if random {
            acts[rng.below(acts.len())].clone()
        } else {
            duel_core::choose(&g, &acts)
        };
        g.apply(a).expect("legal action");
    }
    panic!("{label}: never ends");
}

#[test]
fn every_legal_action_is_reachable() {
    let c = Content::load_default().expect("data/ loads");
    let rich = rich_setup(&c);
    let plain = Setup {
        stepping: true,
        ..Setup::default()
    };
    let mut seen = BTreeSet::new();
    for e in &c.enemies {
        for seed in 0..12 {
            for setup in [&plain, &rich] {
                for random in [false, true] {
                    let fight = Fight {
                        enemy: &e.id,
                        seed,
                        setup,
                        random,
                    };
                    play(&c, fight, &mut seen);
                }
            }
        }
    }
    println!("{seen:?}");
    for kind in [
        "NormalSummon",
        "NormalSummon picks",
        "ActivateSpell",
        "SetCard",
        "GraveyardEffect",
        "CortegeSummon picks",
        "EffigySummon picks",
        "MonsterEffect",
        "UsePower",
        "ChoosePower",
        "Attack picks",
        "Discard",
        "DiscardCost",
        "ActivateSet",
        "Pass",
        "ActivateTrigger",
        "DeclineTrigger",
        "Pick",
        "PayCost",
        "Recycle",
        "StopRecycling",
        "EndTurn",
        "target monster",
        "target own monster",
        "target spell/trap",
        "target card",
        "pile click",
        "confirm",
    ] {
        assert!(seen.contains(kind), "no fight has: {kind}");
    }
}

/// A source with several verbs waits for one, and cancelling starts over.
#[test]
fn a_selection_narrows_and_cancels() {
    let c = Content::load_default().expect("data/ loads");
    let g = duel_core::fight(&c, "dirgewrought", "ringborn", 3, Some(true)).expect("fight starts");
    let mut s = Selection::new(&g);
    assert!(s.complete().is_none() && s.can_confirm().is_none());
    assert!(s.next_picks().contains(&Item::Button(Button::EndTurn)));
    assert!(!s.pick(Item::Monster(Who::Enemy, 0)), "not a source");
    assert!(s.pick(Item::Button(Button::EndTurn)));
    let i = s.complete().expect("one action");
    assert_eq!(g.legal_actions()[i], PlayerAction::EndTurn);
    s.cancel();
    assert!(s.source().is_none() && s.complete().is_none());
}

/// A tribute summon with no choice (one monster, one tribute) names its tribute; with a choice, none.
#[test]
fn forced_picks_name_the_only_tributes() {
    let c = Content::load_default().expect("data/ loads");
    let start = |monsters: &str| {
        let text = format!(
            r#"#![enable(implicit_some)]
(rule: "t", doc: "d", board: (player: (hand: ["hollow_plate"], monsters: {monsters})), steps: [])"#
        );
        let duel_core::scenario::Any::Fight(s) =
            duel_core::scenario::Any::read(&text).expect("reads")
        else {
            panic!("a fight");
        };
        duel_core::scenario::start(&c, &s).expect("starts")
    };
    for (monsters, forced) in [(r#"["knight"]"#, 1), (r#"["knight", "lyre_wraith"]"#, 0)] {
        let g = start(monsters);
        let mut s = Selection::new(&g);
        assert!(s.forced_picks().is_empty(), "no source yet");
        let hand = s.sources()[0];
        assert!(s.pick(hand));
        assert_eq!(s.forced_picks().len(), forced, "{monsters}");
        assert_eq!(s.needed(), Some(1));
    }
}
