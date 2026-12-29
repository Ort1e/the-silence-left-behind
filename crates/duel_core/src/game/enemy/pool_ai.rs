//! A side played by an enemy's card pools: where it is in them (its turn is in `turn.rs`).
//!
//! The enemy is always piloted this way. In a versus fight (`Game::versus`) the player side
//! is piloted too, by another enemy, and nobody answers prompts or response windows.

use crate::card::CardId;
use crate::content::EnemyDef;
use crate::content::Rotation;
use crate::game::{Fate, LogEntry};
use crate::game::{Game, GameEvent, QueuedStep, Spot, Who};
use std::sync::Arc;

/// The state of a piloted side: its enemy definition and where it is in its pools.
#[derive(Debug, Clone)]
pub struct PoolAi {
    /// Shared by every copy of the fight.
    pub def: Arc<EnemyDef>,
    /// How many turns this side has started (sets which pool it uses).
    pub turns: u32,
    /// Pool the current turn plays from.
    pub(in crate::game) pool: usize,
    /// Cycles of its pools completed (`Rotation::Loop`).
    pub(in crate::game) cycles: u32,
    /// This turn is the first of its pool: its opening card is played.
    pub(in crate::game) opens: bool,
    /// The pool of each turn it has started, in order.
    pub(in crate::game) played_pools: Vec<usize>,
    /// The next turn plays from the following pool (Oath Trial).
    pub(in crate::game) next_pool_early: bool,
    /// Its turn is running (quick effects like Unfinished Spire's work only then).
    pub(in crate::game) active: bool,
    /// Its fixed card has said it activated from its own zone (`zones.rs`), once per fight.
    pub(in crate::game) same_spot_shown: bool,
    /// Cards it searched, played before others: a monster by its summon, else by its spell or trap.
    pub(in crate::game) reserved: Vec<CardId>,
    /// Spells and traps played this turn: an extra one (a draw) is never the same card.
    pub(in crate::game) played: Vec<CardId>,
    /// Spells or traps its next turn plays on top of the one (`DrawOnFirstLoss`).
    pub(in crate::game) extra_plays: u32,
    /// The last pool it may play from (`PlayerSetup::last_pool`); `None` = all.
    pub(crate) last_pool: Option<usize>,
    /// Enemy turns per pool (`PlayerSetup::pool_turns`).
    pub(in crate::game) pool_turns: u32,
    /// Its `acts_at_life` thresholds passed so far: the pools it plays ahead of the turns.
    pub(in crate::game) acts_passed: u32,
    /// What its rank gives (`PlayerSetup::enemy_attack`, `pools_early`).
    pub(in crate::game) rank_attack: i32,
    pub(in crate::game) pools_early: u32,
}

impl PoolAi {
    pub fn new(def: EnemyDef) -> Self {
        PoolAi {
            def: Arc::new(def),
            turns: 0,
            pool: 0,
            cycles: 0,
            opens: false,
            played_pools: Vec::new(),
            next_pool_early: false,
            active: false,
            same_spot_shown: false,
            reserved: Vec::new(),
            played: Vec::new(),
            extra_plays: 0,
            last_pool: None,
            pool_turns: crate::content::DEFAULT_POOL_TURNS,
            acts_passed: 0,
            rank_attack: 0,
            pools_early: 0,
        }
    }

    /// The pool of the next turn to start, and the cycles of its pools completed before it.
    pub fn next_pool(&self) -> (usize, u32) {
        self.pool_at(self.turns + 1)
    }

    /// The pool of its turn `turn`, and the cycles completed before it. An Oath Trial for its next turn and its acts
    /// passed are pools it plays ahead of the turns.
    fn pool_at(&self, turn: u32) -> (usize, u32) {
        let skip = u32::from(self.next_pool_early) + self.acts_passed;
        let turn = turn + self.pools_early;
        let (pool, cycles) = self.def.rotation.at(turn, skip, self.pool_turns);
        (pool.min(self.last_pool.unwrap_or(usize::MAX)), cycles)
    }

    /// Its `acts_at_life` thresholds at or above `life` (of `start` life points) it has not passed yet: one is passed
    /// (true) at most a turn.
    pub(in crate::game) fn pass_act(&mut self, life: i32, start: i32) -> bool {
        let reached = self
            .def
            .acts_at_life
            .iter()
            .filter(|&&pct| i64::from(life) * 100 <= i64::from(pct) * i64::from(start))
            .count() as u32;
        let new = reached > self.acts_passed;
        if new {
            self.acts_passed += 1;
        }
        new
    }

    /// Its life fell to `life` in the player's turn: its last act starts now (true) if it plays its acts at once
    /// (`last_act_at_once`) and only that act is left. One act at most, so an attack that crosses several of its
    /// percents brings the next act at its next turn, the last one at once after it.
    pub(in crate::game) fn pass_last_act(&mut self, life: i32, start: i32) -> bool {
        let last = self.def.acts_at_life.len() as u32;
        if !self.def.last_act_at_once || last == 0 || self.active || self.acts_passed + 1 != last {
            return false;
        }
        if !self.pass_act(life, start) {
            return false;
        }
        let (pool, cycles) = self.next_pool_now();
        self.pool = pool;
        self.cycles = cycles;
        self.opens = self.played_pools.last() != Some(&pool);
        self.played_pools.push(pool);
        self.played.clear();
        true
    }

    /// The pool of the turn it is in (or the last one it played), with the acts passed so far.
    fn next_pool_now(&self) -> (usize, u32) {
        self.pool_at(self.turns.max(1))
    }

    /// Enemy turns each pool lasts (its biome's `pool_turns`).
    pub fn pool_turns(&self) -> u32 {
        self.pool_turns
    }

    /// Cycles of its pools completed by the current (or last) turn.
    pub fn cycles(&self) -> u32 {
        self.cycles
    }

    /// Pool the current (or last) turn plays from, 0 = the first (dev tools).
    pub fn pool(&self) -> usize {
        self.pool
    }

    /// The definition to change, in this fight only (tests and rule scenarios).
    pub(crate) fn def_mut(&mut self) -> &mut EnemyDef {
        Arc::make_mut(&mut self.def)
    }
}

impl Game {
    /// The enemy lost life in the player's turn: its last act may start now, before the player acts again.
    pub(in crate::game) fn start_last_act_now(&mut self) {
        let (life, start) = (
            self.board.enemy.life_points,
            self.ai(Who::Enemy).def.life_points,
        );
        if life <= 0 || !self.ai_mut(Who::Enemy).pass_last_act(life, start) {
            return;
        }
        self.note(LogEntry::LastActNow);
        let act = self.ai(Who::Enemy).acts_passed + 1;
        self.emit(GameEvent::ActBegan {
            who: Who::Enemy,
            act,
        });
        let summons = self.ai(Who::Enemy).def.summons_per_turn.max(1);
        let mut act = vec![QueuedStep::ActBegin(Who::Enemy)];
        act.extend((0..summons).map(|_| QueuedStep::ActSummon(Who::Enemy)));
        act.extend([
            QueuedStep::ActCard(Who::Enemy),
            QueuedStep::ActEnd(Who::Enemy),
        ]);
        for s in act.into_iter().rev() {
            self.queue.steps.push_front(s);
        }
    }

    /// The ATK the monsters of `w` gain from the cycles of its pools.
    pub(in crate::game) fn cycle_boost(&self, w: Who) -> i32 {
        if !self.piloted(w) {
            return 0;
        }
        let ai = self.ai(w);
        match ai.def.rotation {
            Rotation::Once => 0,
            Rotation::Loop { atk } => atk * ai.cycles as i32,
        }
    }

    /// True if the pools play this side (the enemy always, the player side in a versus fight).
    pub(in crate::game) fn piloted(&self, w: Who) -> bool {
        w == Who::Enemy || self.player_ai.is_some()
    }

    /// The enemy's turn is running: the player can only answer.
    pub(crate) fn enemy_turn(&self) -> bool {
        self.enemy_ai.active
    }

    pub fn ai(&self, w: Who) -> &PoolAi {
        match w {
            Who::Enemy => &self.enemy_ai,
            Who::Player => self.player_ai.as_ref().expect("player side is not piloted"),
        }
    }

    pub(in crate::game) fn ai_mut(&mut self, w: Who) -> &mut PoolAi {
        match w {
            Who::Enemy => &mut self.enemy_ai,
            Who::Player => self.player_ai.as_mut().expect("player side is not piloted"),
        }
    }

    /// The fight starts with this side's field spell in play, if its enemy has one (`start_field`).
    pub(in crate::game) fn place_start_field(&mut self, w: Who) {
        let Some(id) = &self.ai(w).def.start_field else {
            return;
        };
        let c = self.reg.id(id);
        self.place_field_spell(w, c, Spot::Outside);
        self.note(LogEntry::Side {
            who: w,
            fate: Fate::AlreadyInPlay,
            card: c,
        });
    }

    /// Cards of a pool list that `w` doesn't already have on the field.
    pub(in crate::game) fn pool_ids(&self, w: Who, list: &[String]) -> Vec<CardId> {
        list.iter()
            .map(|id| self.reg.id(id))
            .filter(|&c| !self.side(w).on_field(c))
            .collect()
    }
}
