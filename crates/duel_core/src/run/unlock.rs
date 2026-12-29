//! What wins unlock for good, kept in the save (docs/design/game-design.md, "Saved progress"): the powers of
//! the class's `unlocks` in their order, then the next Doctrine of `rules.doctrines` not playable yet.

use crate::content::Content;
use serde::{Deserialize, Serialize};

/// One thing a win unlocked.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unlock {
    /// A power id of the class: events can give it in a run.
    Power(String),
    /// An archetype id: a Doctrine playable from now on (those of `rules.doctrines_at_start` are playable anyway).
    Doctrine(String),
}

/// What the next win with `archetype` unlocks: its next power, then the next Doctrine after it that is not
/// playable yet; `None` when there is nothing left.
pub fn next_unlock(c: &Content, archetype: &str, unlocked: &[Unlock]) -> Option<Unlock> {
    let a = c.archetype(archetype)?;
    let power = a
        .unlocks
        .iter()
        .find(|id| !unlocked.contains(&Unlock::Power((*id).clone())));
    if let Some(id) = power {
        return Some(Unlock::Power(id.clone()));
    }
    let doctrines = &c.rules.doctrines;
    let at = doctrines.iter().position(|d| d == archetype)?;
    let playable = playable_doctrines(c, unlocked);
    doctrines[at + 1..]
        .iter()
        .find(|d| !playable.contains(d))
        .map(|d| Unlock::Doctrine(d.clone()))
}

/// The Doctrines a save with `unlocked` can play, in the order of `rules.doctrines`: those of
/// `doctrines_at_start`, then the ones a win unlocked.
pub fn playable_doctrines(c: &Content, unlocked: &[Unlock]) -> Vec<String> {
    c.rules
        .doctrines
        .iter()
        .filter(|d| {
            c.rules.doctrines_at_start.contains(d)
                || unlocked.contains(&Unlock::Doctrine((*d).clone()))
        })
        .cloned()
        .collect()
}

/// What the end of a run, won or lost, unlocks: the Doctrines of `doctrines_after_first_run` still locked.
pub fn run_end_unlocks(c: &Content, unlocked: &[Unlock]) -> Vec<Unlock> {
    let playable = playable_doctrines(c, unlocked);
    let locked = c.rules.doctrines_after_first_run.iter();
    locked
        .filter(|d| !playable.contains(d))
        .map(|d| Unlock::Doctrine(d.clone()))
        .collect()
}

/// Everything wins can unlock with `archetype`, in order: a save that has unlocked it all.
pub fn every_unlock(c: &Content, archetype: &str) -> Vec<Unlock> {
    let mut all = Vec::new();
    while let Some(u) = next_unlock(c, archetype, &all) {
        all.push(u);
    }
    all
}

/// The unlocks this content knows, in their order: what a save keeps when the data changed under it.
pub fn known_unlocks(c: &Content, unlocked: &[Unlock]) -> Vec<Unlock> {
    let mut kept: Vec<Unlock> = Vec::new();
    for u in unlocked {
        let known = match u {
            Unlock::Power(id) => c.archetypes.iter().any(|a| a.unlocks.contains(id)),
            Unlock::Doctrine(id) => c.rules.doctrines.contains(id),
        };
        if known && !kept.contains(u) {
            kept.push(u.clone());
        }
    }
    kept
}

/// The powers of `archetype` a save with `unlocked` has: those of `unlocked_at_start`, then those of `unlocks`
/// that `unlocked` holds, in the class's order.
pub fn unlocked_powers(c: &Content, archetype: &str, unlocked: &[Unlock]) -> Vec<String> {
    let Some(a) = c.archetype(archetype) else {
        return Vec::new();
    };
    let won = a
        .unlocks
        .iter()
        .filter(|id| unlocked.contains(&Unlock::Power((*id).clone())));
    a.unlocked_at_start.iter().chain(won).cloned().collect()
}
