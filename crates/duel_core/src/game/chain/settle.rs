//! The one loop that moves the fight on after a play or a step of the enemy's turn.

use super::Stage;
use crate::game::{Assault, Game, LogEntry, Prompt, Who};

impl Game {
    /// Goes on until you are asked something or nothing waits any more (the queued steps are `run_steps`'s).
    pub(in crate::game) fn settle(&mut self) {
        while self.advance() {}
    }

    /// The first thing that waits, one at a time: the chain, then what starts a new one, then the attack held by its
    /// answers. False when there is nothing left to do without an answer of yours.
    fn advance(&mut self) -> bool {
        let q = &self.queue;
        if self.outcome.is_some() || q.prompt.is_some() || q.window.is_some() {
            return false;
        }
        match q.chain.as_ref().map(|c| c.stage) {
            Some(Stage::Stacking(w)) => self.stack_next(w),
            Some(Stage::Open) => self.ask_next(),
            Some(Stage::Resolving) => self.resolve_next(),
            // The next power is chosen first: the triggers wait for it.
            None if self.choosing_power => return false,
            None if !q.triggers.is_empty() || !q.occasions.is_empty() => self.start_chain(),
            None => return self.resume_attack(),
        }
        true
    }

    /// The declared attack goes on once its answers have resolved. False if there is none.
    fn resume_attack(&mut self) -> bool {
        let Some(held) = self.queue.attack.take() else {
            return false;
        };
        let a = held.attack;
        if !held.negated && self.attack_changed(a.who, a.zone, a.target) {
            return self.redeclare_attack(a);
        }
        self.resolve_battle(a, held.negated, held.protected);
        true
    }

    /// The attack's attacker or target changed while it waited for its answers (a special summon
    /// during the declaration, a response that took the target away): the attack is declared again,
    /// at a new target or directly. The piloted side picks what it beats; you are asked. Not
    /// redeclared, the monster has spent its attack this turn.
    fn redeclare_attack(&mut self, a: Assault) -> bool {
        let can = self.side(a.who).monsters[a.zone]
            .as_ref()
            .is_some_and(|m| m.attack_position && !m.face_down && !m.cannot_attack);
        if !can {
            self.note(LogEntry::NoLongerHappens);
            return true;
        }
        if self.piloted(a.who) {
            match self.pool_target(a.who, a.zone) {
                Some(target) => self.battle(a.who, a.zone, target),
                None => self.note(LogEntry::NoLongerHappens),
            }
            return true;
        }
        self.queue.prompt = Some(Prompt::Redeclare { attack: a });
        false
    }

    /// Whose turn it is.
    pub(in crate::game) fn turn_player(&self) -> Who {
        if self.half_turn.is_multiple_of(2) == self.player_first {
            Who::Player
        } else {
            Who::Enemy
        }
    }
}
