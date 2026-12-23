//! Scenario drafts (docs/plans/done/rules-spec.md, step 1): random games played to find, for each move of each player
//! card that no scenario plays yet, a real board where it is legal. Each one is written as a scenario that already
//! replays: the board, the move, and an `Expect` of what happened. A person then trims the board, writes the rule,
//! and checks the `Expect` against it: it says what the engine does today, not what the rule says.
//!
//! `cargo test -p duel_core --lib write_drafts -- --ignored` writes them to `target/scenario-drafts/`; with
//! `DRAFT_DEBUG=1` it also says why a candidate did not replay.

use super::{dir, files};
use crate::rng::mix;
use crate::scenario::write::{ron_move, seen, side};
use crate::scenario::{Scenario, ScenarioMove, ScenarioStep, ids, legal, play};
use crate::tests::*;
use std::collections::BTreeSet;
use std::path::Path;

/// Seeds per enemy.
const SEEDS: u64 = 60;
/// Actions per random game.
const STEPS: usize = 400;

/// A move's kind and the card it is about: what a draft is for.
fn key(m: &ScenarioMove) -> (String, String) {
    let kind = format!("{m:?}");
    let kind = kind
        .split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned();
    (
        kind,
        ids(m).first().map(|s| s.to_string()).unwrap_or_default(),
    )
}

/// The keys the scenarios already play.
fn played() -> BTreeSet<(String, String)> {
    let mut paths = Vec::new();
    files(&dir(), &mut paths);
    let mut out = BTreeSet::new();
    for p in paths {
        let text = std::fs::read_to_string(&p).expect("a readable scenario");
        if let Ok(s) = ron::from_str::<Scenario>(&text) {
            for step in &s.steps {
                if let ScenarioStep::Do(m) = step {
                    let mut k = key(m);
                    if let ScenarioMove::Discard(_) = m {
                        k.1 = "any".into();
                    }
                    out.insert(k);
                }
            }
        }
    }
    out
}

/// A board a scenario can place exactly: no equips, counters, attached materials or changed stats.
fn placeable(g: &Game) -> bool {
    [&g.board.player, &g.board.enemy].iter().all(|s| {
        s.monsters.iter().flatten().all(|m| {
            m.materials.is_empty()
                && m.atk_override.is_none()
                && m.def_override.is_none()
                && m.turn_boost == 0
                && m.burn_on_destroy == 0
        }) && s
            .spell_traps
            .iter()
            .flatten()
            .chain(&s.field_spell)
            .all(|st| st.equipped_to.is_none() && st.counters == 0)
            && s.turn_boosts.is_empty()
    })
}

fn draft(g: &Game, enemy: &str, seed: u64, m: &ScenarioMove, expect: &str) -> String {
    let power = g
        .current_power()
        .map(|p| format!("{:?}", p.id))
        .unwrap_or_default();
    let relics: Vec<String> = g.relics.iter().map(|r| format!("{:?}", r.id)).collect();
    format!(
        "// DRAFT from a random game: {enemy}, seed {seed}, your turn {turn}. Trim the board to what the rule needs,\n\
         // write the rule and its doc, and check the Expect against the rule: it is what the engine does today.\n\
         #![enable(implicit_some)]\n\
         (\n    rule: \"TODO\",\n    doc: \"docs/design/game-design.md#TODO\",\n    against: {enemy:?},\n    first: Enemy,\n\
         \x20   powers: [{power}],\n    relics: [{relics}],\n    board: (\n        player: {player},\n        enemy: {foe},\n    ),\n\
         \x20   steps: [\n        Do({mv}),\n{expect}    ],\n)\n",
        turn = g.turn,
        mv = ron_move(m),
        relics = relics.join(", "),
        player = side(g, Who::Player),
        foe = side(g, Who::Enemy),
    )
}

/// The draft for `m` on `g`, if it replays: placed again from scratch, the move is still legal there.
fn replayed(c: &Content, g: &Game, enemy: &str, seed: u64, m: &ScenarioMove) -> Option<String> {
    let bare = draft(g, enemy, seed, m, "");
    let s: Scenario = match ron::from_str(&bare) {
        Ok(s) => s,
        Err(e) => {
            if std::env::var("DRAFT_DEBUG").is_ok() {
                eprintln!("PARSE {e}\n{bare}");
            }
            return None;
        }
    };
    let after = match play(c, &s) {
        Ok(g) => g,
        Err(e) => {
            if std::env::var("DRAFT_DEBUG").is_ok() {
                eprintln!("PLAY {:?}: {e}", key(m));
            }
            return None;
        }
    };
    let expect = format!(
        "        Expect((window: {}, prompt: {}, player: {}, enemy: {})),\n",
        after.queue.window.is_some(),
        after.queue.prompt.is_some(),
        seen(&after, Who::Player),
        seen(&after, Who::Enemy),
    );
    let full = draft(g, enemy, seed, m, &expect);
    let s: Scenario = ron::from_str(&full).ok()?;
    play(c, &s).ok().map(|_| full)
}

/// Player cards a run can add to the starter, sorted (generic staples and the class's cards, no drafts).
fn rewards(c: &Content) -> Vec<String> {
    let mut out: Vec<String> = c
        .card_source
        .iter()
        .filter(|(_, src)| *src == "archetypes/dirgewrought" || *src == "generic")
        .map(|(&id, _)| c.cards.get(id))
        .filter(|d| !d.draft)
        .map(|d| d.id.clone())
        .collect();
    out.sort();
    out
}

/// How many reward cards each random game adds to its starter, in turn from the list.
const ADDED: usize = 6;

#[test]
#[ignore = "writes target/scenario-drafts/; run by hand"]
fn write_drafts() {
    let c = test_content();
    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/scenario-drafts");
    let _ = std::fs::remove_dir_all(&out);
    std::fs::create_dir_all(&out).unwrap();
    let mut done = played();
    let mut written = 0;
    let rewards = rewards(c);
    for enemy in c.enemies.iter().map(|e| e.id.clone()) {
        for seed in 1..=SEEDS {
            let start = (seed as usize * ADDED) % rewards.len().max(1);
            let setup = Setup {
                add: (0..ADDED)
                    .map(|i| rewards[(start + i) % rewards.len()].clone())
                    .collect(),
                ..Setup::default()
            };
            let Ok(mut g) = fight_with(c, "dirgewrought", &enemy, seed, &setup) else {
                continue;
            };
            let mut rng = Rng::new(mix(seed ^ 0x5EED));
            for _ in 0..STEPS {
                if g.outcome.is_some() {
                    break;
                }
                let acts = legal(&g);
                let calm =
                    g.queue.prompt.is_none() && g.queue.window.is_none() && !g.choosing_power;
                if calm && g.phase() == crate::game::Phase::Main && placeable(&g) {
                    for (m, _) in &acts {
                        let mut k = key(m);
                        // Discarding down to the hand limit is one rule, whatever the card.
                        if let ScenarioMove::Discard(_) = m {
                            k.1 = "any".into();
                        }
                        // A power is about itself, not its target.
                        if let (ScenarioMove::Power { .. }, Some(p)) = (m, g.current_power()) {
                            k.1 = p.id.clone();
                        }
                        if done.contains(&k) || k.1.is_empty() {
                            continue;
                        }
                        if let Some(text) = replayed(c, &g, &enemy, seed, m) {
                            let file = out.join(format!("{}_{}.ron", k.0.to_lowercase(), k.1));
                            std::fs::write(file, text).unwrap();
                            written += 1;
                            done.insert(k);
                        }
                    }
                }
                let (_, a) = &acts[rng.below(acts.len())];
                g.apply(a.clone()).unwrap();
            }
        }
    }
    println!("{written} drafts in {}", out.display());
}
