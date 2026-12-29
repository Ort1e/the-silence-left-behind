//! What other crates read of a fight. They change it only through `apply`; the few setters are for test set-ups.

use super::{Game, Outcome, PoolAi, Prompt, Side, Who, Window, Zone};
use crate::card::Registry;
use crate::content::{PowerDef, RelicDef, Rules};
use crate::game::Noted;

impl Game {
    /// Engine numbers from `data/rules.ron` (zones, hand size, life points, fatigue).
    pub fn rules(&self) -> &Rules {
        &self.rules
    }

    pub fn reg(&self) -> &Registry {
        &self.reg
    }

    pub fn player(&self) -> &Side {
        &self.board.player
    }

    pub fn enemy(&self) -> &Side {
        &self.board.enemy
    }

    /// The enemy: its definition and where it is in its pools.
    pub fn enemy_ai(&self) -> &PoolAi {
        &self.enemy_ai
    }

    /// The player's turn number (1 = the player's first turn).
    pub fn turn(&self) -> u32 {
        self.turn
    }

    pub fn player_first(&self) -> bool {
        self.player_first
    }

    /// How many lines the log has; `log()` words them (`describe`).
    pub fn lines_logged(&self) -> usize {
        self.recorder.log.len()
    }

    /// The log as noted, for `describe` to word it.
    pub(crate) fn noted(&self) -> &[Noted] {
        &self.recorder.log
    }

    /// The log, for the planner (which clears it) and the scenario loader (which marks where its board starts).
    pub(crate) fn log_mut(&mut self) -> &mut Vec<Noted> {
        &mut self.recorder.log
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// The open response window, if any.
    pub fn window(&self) -> Option<&Window> {
        self.queue.window.as_ref()
    }

    /// The open player decision (a trigger to use or not, a deck pick), if any.
    pub fn prompt(&self) -> Option<&Prompt> {
        self.queue.prompt.as_ref()
    }

    /// The power loadout.
    pub fn powers(&self) -> &[PowerDef] {
        &self.powers
    }

    /// The energy using `p` takes.
    pub fn power_cost(&self, p: &PowerDef) -> u32 {
        p.cost.unwrap_or(self.rules.energy.power_cost)
    }
    /// The active power's slot in `powers()`.
    pub fn power(&self) -> usize {
        self.power
    }

    /// The run's relics, then the pieces of gear and sets that act in this fight.
    pub fn relics(&self) -> &[RelicDef] {
        &self.board.player.perks.owned
    }

    /// The pieces the enemy wears that act in this fight.
    pub fn enemy_relics(&self) -> &[RelicDef] {
        &self.board.enemy.perks.owned
    }

    /// A power was just used: the player picks the next one before anything else.
    pub fn choosing_power(&self) -> bool {
        self.choosing_power
    }

    /// The turn ended over the hand limit: only discards are legal until the hand is down to it.
    pub fn discarding(&self) -> bool {
        self.discarding
    }

    /// Steps run one `step()` at a time.
    pub fn stepping(&self) -> bool {
        self.stepping
    }

    /// The card the last thing that happened was about, for the screen's highlight.
    pub fn focus(&self) -> Option<(Who, Zone)> {
        self.focus
    }
}

/// Test set-ups (feature `test-support`): a board or an enemy state a fight would take many turns to reach.
#[cfg(any(test, feature = "test-support"))]
impl Game {
    pub fn player_mut(&mut self) -> &mut Side {
        &mut self.board.player
    }

    pub fn enemy_mut(&mut self) -> &mut Side {
        &mut self.board.enemy
    }

    pub fn enemy_ai_mut(&mut self) -> &mut PoolAi {
        &mut self.enemy_ai
    }

    /// Ends the fight at once (a screen test that skips to the reward or the defeat).
    pub fn set_outcome(&mut self, o: Option<Outcome>) {
        self.outcome = o;
    }
}
