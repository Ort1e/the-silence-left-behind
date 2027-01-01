//! The binder (docs/design/traveler.md, "The collection"): what one character keeps from run to run, what a run
//! starts with from it, and what a run adds to it.

use super::{NodeKind, Run, RunState};
use crate::content::Content;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The most a piece is tempered.
pub const MAX_TEMPER: u8 = 2;
/// The difficulty level from which a won run tempers what is worn to `MAX_TEMPER`.
const FOIL_LEVEL: u32 = 2;

/// Recorded pieces by id, each with how tempered it is.
pub type Pieces = BTreeMap<String, u8>;

/// Records `id` in `pieces`, keeping the higher tempering. `true` if that changed them.
pub fn record(pieces: &mut Pieces, id: &str, temper: u8) -> bool {
    let temper = temper.min(MAX_TEMPER);
    match pieces.get_mut(id) {
        Some(old) if *old >= temper => false,
        Some(old) => {
            *old = temper;
            true
        }
        None => {
            pieces.insert(id.to_owned(), temper);
            true
        }
    }
}

/// What a save keeps for one character from run to run.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Binder {
    pub pieces: Pieces,
    /// The highest difficulty level open.
    pub level: u32,
    /// The chosen starting loadout: one piece per slot, worn at the start of a run.
    /// Empty: the run offers random pieces instead.
    pub starting: Vec<String>,
}

impl Binder {
    /// Keeps what `run` recorded and the level it opened. `true` if that changed the binder.
    pub fn keep(&mut self, c: &Content, run: &Run) -> bool {
        let mut changed = false;
        for (id, &temper) in run.earned().into_iter().flatten() {
            changed |= record(&mut self.pieces, id, temper);
        }
        if let Some(level) = run.level_opened(c).filter(|&l| l > self.level) {
            self.level = level;
            changed = true;
        }
        changed
    }

    /// What a run at `level` starts with: no level past the highest open.
    pub fn start(&self, level: u32) -> Start {
        Start {
            pieces: self.pieces.clone(),
            level: level.min(self.level),
            starting: self.starting.clone(),
        }
    }

    /// Sets `id` as the starting piece of its slot, replacing the previous one.
    /// Returns the replaced piece, if any.
    pub fn set_starting(&mut self, c: &Content, id: &str) -> Option<String> {
        let slot = c.piece(id)?.slot;
        let old = self
            .starting
            .iter()
            .find(|x| c.piece(x).is_some_and(|g| g.slot == slot))
            .cloned();
        self.starting
            .retain(|x| c.piece(x).is_none_or(|g| g.slot != slot));
        self.starting.push(id.to_owned());
        old
    }

    /// Removes the starting piece of `slot`, if any.
    pub fn clear_starting(&mut self, c: &Content, slot: crate::content::Slot) -> Option<String> {
        let old = self
            .starting
            .iter()
            .find(|x| c.piece(x).is_some_and(|g| g.slot == slot))
            .cloned();
        self.starting
            .retain(|x| c.piece(x).is_none_or(|g| g.slot != slot));
        old
    }
}

/// What a run starts with from a save: its character's binder and the difficulty level chosen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Start {
    pub pieces: Pieces,
    pub level: u32,
    /// The chosen starting loadout, one piece per slot; empty: no starting gear.
    pub starting: Vec<String>,
}

impl Run {
    /// Sets a new run up with `start`: its level, how tempered its pieces are, and the chosen starting loadout.
    /// No random offer: the player chooses exactly what to begin with, in the binder screen.
    pub fn begin_with(&mut self, c: &Content, start: &Start) {
        self.level = start.level.min(c.rules.ranks.levels);
        self.gear.tempered = start.pieces.clone();
        self.gear.starting = start
            .starting
            .iter()
            .filter(|id| c.piece(id).is_some_and(|g| c.finds(&self.archetype, g)))
            .cloned()
            .collect();
        let starting = self.gear.starting.clone();
        for id in &starting {
            self.gain_gear(c, id);
        }
        self.gear.first = self.gear.starting.first().cloned();
    }

    /// The pieces on offer: a boss's.
    pub fn gear_offered(&self) -> Option<&[String]> {
        match &self.state {
            RunState::Gear(offer) => Some(offer),
            _ => None,
        }
    }

    /// Every piece worn is now tempered to `temper` at least, for the binder.
    pub(super) fn temper_worn(&mut self, temper: u8) {
        for id in &self.gear.worn {
            record(&mut self.gear.found, id, temper);
        }
    }

    /// The run is won: what is worn is foil from `FOIL_LEVEL` on.
    pub(super) fn temper_on_win(&mut self) {
        if self.level >= FOIL_LEVEL {
            self.temper_worn(MAX_TEMPER);
        }
    }

    /// The boss of the current node shows its signature piece.
    pub(super) fn see_signature(&mut self, c: &Content) {
        let Some(at) = self.at() else {
            return;
        };
        if self.map.node(at).is_some_and(|n| n.kind == NodeKind::Boss) {
            for id in self.enemy_gear(c, at) {
                record(&mut self.gear.found, &id, 0);
            }
        }
    }

    /// What the run adds to its character's binder; nothing for a cheated run.
    pub fn earned(&self) -> Option<&Pieces> {
        (!self.cheated).then_some(&self.gear.found)
    }

    /// The level a won run opens: the one above its own, up to the last.
    pub fn level_opened(&self, c: &Content) -> Option<u32> {
        let won = self.state == RunState::Won && !self.cheated;
        won.then(|| (self.level + 1).min(c.rules.ranks.levels))
    }
}
