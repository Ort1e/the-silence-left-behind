//! Applying a player action.

use crate::card::{Action, CardId};
use crate::game::{Game, GameEvent, Paying, Pile, PlayerAction, QueuedStep, Source, Spot, Who};
use crate::game::{LogEntry, Note};

impl Game {
    pub fn apply(&mut self, a: PlayerAction) -> Result<(), String> {
        if !self.legal_actions().contains(&a) {
            return Err(format!("illegal action: {a:?}"));
        }
        self.apply_legal(a);
        Ok(())
    }

    /// `apply` for a copy that plays its own `legal_actions()`: it doesn't list them again.
    pub(crate) fn apply_legal(&mut self, a: PlayerAction) {
        self.perform(a);
        // Your queued triggers are asked for before the game goes on.
        self.next_prompt();
        if self.queue.prompt.is_none() {
            self.close_stale_window();
            if let Some(w) = &self.queue.window
                && !self.has_responses(w)
            {
                self.pass_window();
            }
            self.run_steps();
        }
        self.sync_stats();
    }

    /// The turn ends: this turn's boosts and holds go, the enemy's turn begins.
    fn end_turn(&mut self) {
        // A boost "until the end of this turn" ends here, not at your next turn (Gilded Visor in your main phase
        // doesn't defend in the enemy's turn): the general rule, the same as the enemy's at the end of its turn.
        self.board.player.turn_boosts.clear();
        self.clear_monster_boosts();
        for m in self.board.player.monsters.iter_mut().flatten() {
            m.cannot_attack = false;
        }
        self.half_turn += 1;
        self.queue.steps.push_back(QueuedStep::Begin(Who::Enemy));
    }

    /// `Discard`: a hand card to the graveyard; once down to the hand limit, the turn ends.
    fn discard_from_hand(&mut self, hand: usize) {
        let c = self.move_card(Who::Player, Pile::Hand, hand, Pile::Graveyard);
        self.note(LogEntry::About {
            card: c,
            note: Note::YouDiscard,
        });
        if self.discarding && self.board.player.hand.len() <= self.rules.hand_limit {
            self.discarding = false;
            self.end_turn();
        }
    }

    /// `EndTurn`: the turn ends, or over the hand limit you discard first.
    fn end_turn_or_discard(&mut self) {
        if self.board.player.hand.len() > self.rules.hand_limit {
            // The hand limit is checked at the end of the turn only: discard down to it first.
            self.discarding = true;
            self.note(LogEntry::DiscardDownTo {
                limit: self.rules.hand_limit,
            });
        } else {
            self.end_turn();
        }
    }

    pub(in crate::game) fn perform(&mut self, a: PlayerAction) {
        // A cost you choose how to pay is asked first (`effects/cost_pick.rs`).
        if self.queue.prepaid.is_none()
            && !self.piloted(Who::Player)
            && let Some((card, cost)) = self.picked_cost(&a)
        {
            let before = match a {
                PlayerAction::ActivateTrigger { .. } => self.queue.prompt.take().map(Box::new),
                _ => None,
            };
            self.pick_cost(Paying {
                card,
                cost,
                action: a,
                before,
                picked: Vec::new(),
            });
            return;
        }
        match a {
            PlayerAction::NormalSummon {
                hand,
                tributes,
                defense,
            } => self.normal_summon(hand, tributes, defense),
            PlayerAction::ActivateSpell { hand, target } => self.activate_spell(hand, target),
            PlayerAction::SetTrap { hand } => self.set_trap(hand),
            PlayerAction::GraveyardEffect { graveyard, choice } => {
                self.graveyard_effect(graveyard, choice);
            }
            PlayerAction::CortegeSummon { extra, materials } => {
                self.cortege_summon(extra, materials)
            }
            PlayerAction::EffigySummon { extra, materials } => self.effigy_summon(extra, materials),
            PlayerAction::MonsterEffect { zone, choice } => self.monster_effect(zone, choice),
            PlayerAction::UsePower { choice } => self.use_power(choice),
            PlayerAction::ChoosePower { slot } => {
                self.choosing_power = false;
                self.set_power(slot);
            }
            PlayerAction::Attack { attacker, target } => {
                self.board.player.monsters[attacker]
                    .as_mut()
                    .unwrap()
                    .attacked = true;
                self.battle(attacker, target);
            }
            PlayerAction::ChangePosition { zone } => self.change_position(Who::Player, zone),
            PlayerAction::Discard { hand } => self.discard_from_hand(hand),
            PlayerAction::EndTurn => self.end_turn_or_discard(),
            PlayerAction::ActivateTrap { zone, choice } => self.answer_with_trap(zone, choice),
            PlayerAction::Pass => self.pass_window(),
            PlayerAction::ActivateTrigger { .. }
            | PlayerAction::DeclineTrigger
            | PlayerAction::Pick { .. }
            | PlayerAction::DiscardCost { .. }
            | PlayerAction::Choose { .. }
            | PlayerAction::PayCost { .. }
            | PlayerAction::Recycle { .. }
            | PlayerAction::StopRecycling => self.answer_prompt(&a),
        }
    }

    /// Sovereign of the Ring-like enemy monsters: once per turn, negate your activation of the spell or
    /// trap `activated`. `at`: where it is, if its activation isn't recorded yet.
    pub(in crate::game) fn enemy_negates_spell_trap(
        &mut self,
        activated: CardId,
        at: Option<Spot>,
    ) -> bool {
        let used = &self.board.enemy.used_once_per_turn;
        let found = self
            .active_effects(Who::Enemy)
            .find_map(|(src, e)| match (src, &e.action) {
                (Source::Monster(_, m), Action::NegateSpellTrap) if !used.contains(&m.card) => {
                    Some(m.card)
                }
                _ => None,
            });
        let Some(c) = found else { return false };
        self.board.enemy.used_once_per_turn.push(c);
        crate::used::named(&self.reg, c, "Action", "NegateSpellTrap");
        if let Some(spot) = at {
            self.emit_activated(Who::Player, activated, spot);
        }
        self.emit(GameEvent::Negated {
            card: activated,
            by: Some(c),
        });
        self.note(LogEntry::About {
            card: c,
            note: Note::NegatesActivation,
        });
        true
    }
}
