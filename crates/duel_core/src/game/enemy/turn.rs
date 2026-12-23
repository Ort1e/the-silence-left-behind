//! A piloted side's turn, as a queue of steps.

use crate::card::{Action, CardId, CounterSource, Kind, Trigger};
use crate::game::LogEntry;
use crate::game::{Decider, Game, GameEvent, Phase, QueuedStep, Resolution, Spot, Who, Zone};

/// Half-turns after which a versus fight is stopped as unfinished.
const VERSUS_HALF_TURN_LIMIT: u32 = 100;

impl Game {
    /// Both sides are piloted and the fight went on too long.
    fn turn_limit(&self) -> bool {
        self.player_ai.is_some() && self.half_turn >= VERSUS_HALF_TURN_LIMIT
    }

    /// Runs queued steps until a response window opens, the fight ends or the queue is empty.
    /// In stepping mode the front end runs them with `step()` instead.
    pub(in crate::game) fn run_steps(&mut self) {
        if self.stepping {
            return;
        }
        while self.queue.window.is_none()
            && self.queue.prompt.is_none()
            && self.outcome.is_none()
            && !self.turn_limit()
        {
            let Some(s) = self.queue.steps.pop_front() else {
                return;
            };
            self.run_step(s);
        }
    }

    /// Which spells of `list` it would play now: not wasted, payable, not a useless Amalgam summon.
    fn playable_spells(&self, w: Who, list: &[String]) -> Vec<CardId> {
        self.pool_ids(w, list)
            .into_iter()
            .filter(|&c| self.card(c).kind != Kind::Trap)
            .filter(|&c| !self.only_wasted(w, c, Trigger::OnActivate))
            .filter(|&c| self.effect_payable(w, c, Trigger::OnActivate))
            .filter(|&c| !self.useless_amalgam(w, c))
            .collect()
    }

    /// Which traps of `list` it could set now: not spent for the fight, with a zone for them.
    fn settable_traps(&self, w: Who, list: &[String]) -> Vec<CardId> {
        self.pool_ids(w, list)
            .into_iter()
            .filter(|&c| self.card(c).kind == Kind::Trap)
            .filter(|&c| !self.spent(w, c))
            .filter(|&c| self.pool_spell_trap_zone(w, c).is_some())
            .collect()
    }

    /// The turn's spell or trap: the pool's opening card on its first turn, else one among the spells it can play and
    /// the traps it can set, at random.
    fn pool_spell_or_trap(&mut self, w: Who) {
        let ai = self.ai(w);
        let pool = &ai.def.pools[ai.pool];
        let opening: Vec<String> = pool.opening.iter().filter(|_| ai.opens).cloned().collect();
        let (spells, traps) = (pool.spells.clone(), pool.traps.clone());
        let mut cards = self.playable_spells(w, &opening);
        cards.extend(self.settable_traps(w, &opening));
        cards.retain(|c| !self.ai(w).played.contains(c));
        if cards.is_empty() {
            // A searched card comes before the pool's others.
            let held = self.reserved(w, false);
            let ids: Vec<String> = held.iter().map(|&c| self.card(c).id.clone()).collect();
            cards = self.playable_spells(w, &ids);
            cards.extend(self.settable_traps(w, &ids));
        }
        if cards.is_empty() {
            cards = self.playable_spells(w, &spells);
            cards.extend(self.settable_traps(w, &traps));
        }
        cards.retain(|c| !self.ai(w).played.contains(c));
        if let Some(c) = self.rng.pick(&cards) {
            self.ai_mut(w).played.push(c);
            self.unreserve(w, c);
            if self.card(c).kind == Kind::Trap {
                self.pool_set_trap(w, c);
            } else {
                self.pool_play_spell(w, c);
            }
        }
    }

    fn pool_set_trap(&mut self, w: Who, c: CardId) {
        if let Some(z) = self.pool_spell_trap_zone(w, c) {
            self.set_spell_trap(w, z, c, Spot::Outside);
            self.focus = Some((w, Zone::SpellTrap(z)));
            self.note(LogEntry::SetsCard { who: w });
        }
    }

    /// Runs one queued step, then asks what it left open and reports the changed stats.
    pub(in crate::game) fn run_step(&mut self, s: QueuedStep) {
        match s {
            QueuedStep::Begin(w) => self.begin_turn(w),
            QueuedStep::Emerge(w, z) => self.emerge_at_turn_start(w, z),
            QueuedStep::Summon(w) => {
                self.enter_phase(w, Phase::Main);
                self.pool_summon(w);
            }
            QueuedStep::ActBegin(w) => self.ai_mut(w).active = true,
            QueuedStep::ActSummon(w) => self.pool_summon(w),
            QueuedStep::ActCard(w) => self.pool_spell_or_trap(w),
            QueuedStep::ActEnd(w) => self.ai_mut(w).active = false,
            QueuedStep::Ability(w) => self.pool_ability(w),
            QueuedStep::Accord(w) => self.pool_accord(w),
            QueuedStep::Cortege(w) => self.pool_cortege(w),
            QueuedStep::Effigy(w) => self.pool_effigy(w),
            QueuedStep::Quick(w) => self.pool_quick(w),
            QueuedStep::SpellOrTrap(w) => self.pool_spell_or_trap(w),
            QueuedStep::Position(w, z) => self.pool_position(w, z),
            QueuedStep::Attack(w, z) => {
                if self.side(w).monsters[z]
                    .as_ref()
                    .is_some_and(|m| self.has_effect(m.card, |a| matches!(a, Action::ExtraAttack)))
                {
                    self.queue.steps.push_front(QueuedStep::ExtraAttack(w, z));
                }
                self.pool_attack(w, z);
            }
            QueuedStep::ExtraAttack(w, z) => {
                if let Some(m) = self.side_mut(w).monsters[z].as_mut()
                    && m.attacked
                    && !m.extra_attack_used
                {
                    m.extra_attack_used = true;
                    m.attacked = false;
                    self.pool_attack(w, z);
                }
            }
            QueuedStep::TagOut(w, z) => {
                // End of turn: every monster that battled tags out.
                if matches!(&self.side(w).monsters[z], Some(m) if m.battled) {
                    self.tag_out(w, z);
                }
            }
            QueuedStep::End(w) => {
                for m in self.side_mut(w).monsters.iter_mut().flatten() {
                    m.attacked = false;
                    m.battled = false;
                    m.extra_attack_used = false;
                    m.cannot_attack = false;
                }
                self.side_mut(w).turn_boosts.clear();
                self.side_mut(w).attack_declared = false;
                self.clear_monster_boosts();
                self.ai_mut(w).active = false;
                self.half_turn += 1;
                if self.piloted(w.other()) {
                    self.queue.steps.push_back(QueuedStep::Begin(w.other()));
                } else {
                    self.start_player_turn();
                }
            }
            QueuedStep::Effect {
                who,
                card,
                trigger,
                zone,
            } => self.effect_step(who, card, trigger, zone),
        }
        self.next_prompt();
        self.sync_stats();
    }

    /// `QueuedStep::Effect`: a monster effect of `who` activates, unless wasted or unpaid, and waits for an answer.
    fn effect_step(&mut self, who: Who, card: CardId, trigger: Trigger, zone: Option<usize>) {
        if self.only_wasted(who, card, trigger) || !self.effect_payable(who, card, trigger) {
            return;
        }
        // Activated and paid before anyone answers it.
        let here = self.spot_of(who, card, zone);
        if let Some(spot) = here.filter(|_| !self.spent(who, card)) {
            self.emit_activated(who, card, spot);
            let r = Resolution::new(who, Some(card), None, zone);
            self.pay_effect_cost(Decider::Pilot, trigger, &r);
        }
        if !self.person_answers(who, card, trigger, zone) {
            self.resolve_pool_effect(who, card, trigger, zone);
        }
    }

    fn begin_turn(&mut self, w: Who) {
        let (life, start) = (self.side(w).life_points, self.ai(w).def.life_points);
        let act = self.ai_mut(w).pass_act(life, start);
        if act {
            self.note(LogEntry::NextAct { who: w });
        }
        let ai = self.ai_mut(w);
        (ai.pool, ai.cycles) = ai.next_pool();
        ai.turns += 1;
        ai.active = true;
        let turns = ai.turns;
        ai.opens = ai.played_pools.last() != Some(&ai.pool);
        ai.played_pools.push(ai.pool);
        ai.next_pool_early = false;
        ai.played.clear();
        if w == Who::Player {
            self.turn = turns;
        }
        self.note(LogEntry::SideTurn {
            who: w,
            turn: turns,
        });
        self.emit(GameEvent::TurnStarted {
            who: w,
            turn: turns,
        });
        if act {
            let act = self.ai(w).acts_passed + 1;
            self.emit(GameEvent::ActBegan { who: w, act });
        }
        self.enter_phase(w, Phase::Start);
        // Once-per-turn effects (Unfinished Spire's quick effect) work again in the piloted side's turn.
        self.board.player.used_once_per_turn.clear();
        self.board.enemy.used_once_per_turn.clear();
        self.board.player.banished_this_turn.clear();
        self.board.enemy.banished_this_turn.clear();
        self.board.player.used_life_triggers.clear();
        self.board.player.summoned_this_turn = false;
        for m in self.side_mut(w).monsters.iter_mut().flatten() {
            m.fresh = false;
            m.position_fixed = false;
            m.cannot_attack = m.cannot_attack_next > 0;
            m.cannot_attack_next = m.cannot_attack_next.saturating_sub(1);
        }
        self.add_counters(w, CounterSource::OwnTurnStart);
        self.turn_start_burns(w);
        self.turn_start_effects(w);
        let zones = self.rules.zones;
        self.queue
            .steps
            .extend((0..zones).map(|z| QueuedStep::Emerge(w, z)));
        for _ in 0..self.ai(w).def.summons_per_turn.max(1) {
            self.queue.steps.push_back(QueuedStep::Summon(w));
        }
        self.queue.steps.extend([
            QueuedStep::Ability(w),
            QueuedStep::Accord(w),
            QueuedStep::Cortege(w),
            QueuedStep::Effigy(w),
            QueuedStep::Quick(w),
            QueuedStep::SpellOrTrap(w),
        ]);
        self.queue
            .steps
            .extend((0..zones).map(|z| QueuedStep::Position(w, z)));
        self.queue
            .steps
            .extend((0..zones).map(|z| QueuedStep::Attack(w, z)));
        if self.ai(w).def.tag_out {
            self.queue
                .steps
                .extend((0..zones).map(|z| QueuedStep::TagOut(w, z)));
        }
        self.queue.steps.push_back(QueuedStep::End(w));
    }
}
