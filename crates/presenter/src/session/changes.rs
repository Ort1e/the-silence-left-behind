//! What a step of a run changed: the journal and the route tell it.

use duel_core::Content;
use duel_core::run::Run;
use std::collections::BTreeMap;

/// What is told of a run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Was {
    pub(super) path: usize,
    /// Card ids, sorted.
    pub(super) deck: Vec<String>,
    pub(super) relics: Vec<String>,
    pub(super) powers: Vec<String>,
    pub(super) life: i32,
}

impl Was {
    pub(super) fn of(c: &Content, run: &Run) -> Was {
        let mut deck: Vec<String> = run
            .deck(c)
            .iter()
            .map(|&x| c.cards.get(x).id.clone())
            .collect();
        deck.sort();
        Was {
            path: run.path.len(),
            deck,
            relics: run.relics.clone(),
            powers: run.powers.clone(),
            life: run.start_life,
        }
    }
}

/// What `now` has more than `was`, each copy counted.
pub(super) fn more(now: &[String], was: &[String]) -> Vec<String> {
    let mut left: BTreeMap<&str, usize> = BTreeMap::new();
    for id in was {
        *left.entry(id).or_default() += 1;
    }
    let mut out = Vec::new();
    for id in now {
        match left.get_mut(id.as_str()) {
            Some(n) if *n > 0 => *n -= 1,
            _ => out.push(id.clone()),
        }
    }
    out
}
