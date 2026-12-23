//! Your decisions while effects resolve: trigger effects ("you can"), deck picks, and the
//! options an enemy effect lets you choose.

use crate::card::{Action, CardId, Trigger};
use crate::game::{
    CostPick, Decider, Game, Paying, Pending, PlayerAction, Prompt, Resolution, Target, Who,
};
use crate::game::{Deed, LogEntry, Note};

impl Game {
    /// Queues your monster's trigger effect: it is asked for once the current resolution ends.
    pub(in crate::game) fn queue_trigger(&mut self, card: CardId, trigger: Trigger, zone: usize) {
        self.queue_pending(card, trigger, Some(zone));
    }

    /// Queues your trigger effect of a card in `zone`, or (`None`) among your banished cards.
    pub(in crate::game) fn queue_pending(
        &mut self,
        card: CardId,
        trigger: Trigger,
        zone: Option<usize>,
    ) {
        if self.card(card).effects.iter().any(|e| e.trigger == trigger) {
            self.queue.triggers.push_back(Pending {
                card,
                trigger,
                zone,
            });
        }
    }

    /// Once nothing is waiting for an answer, takes the next queued trigger: a "must" one with
    /// a single way to use it resolves, the others open `Prompt::Trigger`. A trigger whose
    /// card left its zone (or the banished cards), or that can't be used now, is dropped.
    pub(in crate::game) fn next_prompt(&mut self) {
        // The next power is chosen first: the triggers wait for it.
        if self.choosing_power {
            return;
        }
        while self.queue.prompt.is_none() && self.outcome.is_none() {
            let Some(p) = self.queue.triggers.pop_front() else {
                return;
            };
            let here = self.still_at(Who::Player, p.card, p.zone);
            if !here || self.spent(Who::Player, p.card) {
                continue;
            }
            let options = self.trigger_options(Who::Player, p.card, p.trigger);
            if options.is_empty() {
                continue;
            }
            let mandatory = self
                .card(p.card)
                .effects
                .iter()
                .any(|e| e.trigger == p.trigger && e.mandatory);
            if mandatory && options.len() == 1 {
                self.activate_with_cost(
                    p.trigger,
                    Resolution::new(Who::Player, Some(p.card), options[0], p.zone),
                );
            } else {
                self.queue.prompt = Some(Prompt::Trigger {
                    card: p.card,
                    trigger: p.trigger,
                    zone: p.zone,
                    options,
                    mandatory,
                });
            }
        }
    }

    /// The answers to the open prompt.
    pub(in crate::game) fn prompt_actions(&self, p: &Prompt) -> Vec<PlayerAction> {
        match p {
            Prompt::Trigger {
                options, mandatory, ..
            } => {
                let mut out: Vec<PlayerAction> = options
                    .iter()
                    .map(|&target| PlayerAction::ActivateTrigger { target })
                    .collect();
                if !mandatory {
                    out.push(PlayerAction::DeclineTrigger);
                }
                out
            }
            Prompt::Pick { options, .. } => options
                .iter()
                .map(|&card| PlayerAction::Pick { card })
                .collect(),
            Prompt::DiscardCost { options, .. } => options
                .iter()
                .map(|&hand| PlayerAction::DiscardCost { hand })
                .collect(),
            Prompt::Choice { options, .. } => (0..options.len())
                .map(|option| PlayerAction::Choose { option })
                .collect(),
            Prompt::Cost { options, .. } => options
                .iter()
                .map(|&pick| PlayerAction::PayCost { pick })
                .collect(),
            Prompt::Recycle { options, .. } => {
                let mut out: Vec<PlayerAction> = options
                    .iter()
                    .map(|&card| PlayerAction::Recycle { card })
                    .collect();
                out.push(PlayerAction::StopRecycling);
                out
            }
        }
    }

    /// Applies an answer to the open prompt (`apply` checked it is legal).
    pub(in crate::game) fn answer_prompt(&mut self, a: &PlayerAction) {
        match (self.queue.prompt.take(), a) {
            (
                Some(Prompt::Trigger {
                    card,
                    trigger,
                    zone,
                    ..
                }),
                PlayerAction::ActivateTrigger { target },
            ) => {
                let r = Resolution::new(Who::Player, Some(card), *target, zone);
                self.answer_trigger(trigger, card, r);
            }
            (Some(Prompt::Trigger { card, .. }), PlayerAction::DeclineTrigger) => {
                self.note(LogEntry::About {
                    card,
                    note: Note::NotUsed,
                });
            }
            (
                Some(Prompt::Pick {
                    action, resolution, ..
                }),
                PlayerAction::Pick { card: picked },
            ) => {
                self.resolve_action(&resolution.aimed(Some(Target::Card(*picked))), &action);
                self.resolve_actions(resolution);
            }
            (
                Some(Prompt::Choice {
                    options,
                    resolution,
                }),
                PlayerAction::Choose { option },
            ) => {
                // Only the enemy's effects ask you (`resolution.who` is the enemy).
                let (a, pick) = &options[*option];
                self.resolve_chosen(&resolution, a, *pick);
                self.resolve_actions(resolution);
            }
            (
                Some(Prompt::Recycle {
                    action,
                    picked,
                    resolution,
                    ..
                }),
                PlayerAction::Recycle { .. } | PlayerAction::StopRecycling,
            ) => self.answer_recycle(a, action, picked, resolution),
            (p, a) => self.answer_cost_prompt(p, a),
        }
    }

    /// The answers that pick what pays a cost; any other leaves `prompt` open.
    fn answer_cost_prompt(&mut self, prompt: Option<Prompt>, a: &PlayerAction) {
        match (prompt, a) {
            (
                Some(Prompt::DiscardCost {
                    card,
                    trigger,
                    zone,
                    target,
                    count,
                    filter,
                    ..
                }),
                PlayerAction::DiscardCost { hand },
            ) => {
                self.discard(Who::Player, self.board.player.hand[*hand]);
                let r = Resolution::new(Who::Player, Some(card), target, zone);
                if self.discard_cost(trigger, &r, count - 1, filter) {
                    self.resolve_paid(Decider::Prompt, trigger, r);
                }
            }
            (
                Some(Prompt::Cost {
                    card,
                    cost,
                    action,
                    before,
                    picked,
                    ..
                }),
                PlayerAction::PayCost { pick },
            ) => {
                let paying = Paying {
                    card,
                    cost,
                    action: *action,
                    before,
                    picked,
                };
                self.answer_cost(paying, *pick);
            }
            (p, _) => self.queue.prompt = p,
        }
    }

    /// `ActivateTrigger`: `card`'s trigger effect is used.
    fn answer_trigger(&mut self, trigger: Trigger, card: CardId, r: Resolution) {
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::ActivateEffect,
            card,
        });
        self.activate_with_cost(trigger, r);
    }

    /// `PayCost`: one more card (or zone) picked to pay `action`'s cost.
    fn answer_cost(&mut self, mut paying: Paying, pick: CostPick) {
        let c = match pick {
            CostPick::Card(c) => Some(c),
            CostPick::Zone(z) => self.board.player.monsters[z].as_ref().map(|m| m.card),
        };
        if let Some(c) = c {
            self.note(LogEntry::About {
                card: c,
                note: Note::Picked,
            });
        }
        paying.picked.push(pick);
        self.pick_cost(paying);
    }

    /// `Recycle` (one more banished card) or `StopRecycling`.
    fn answer_recycle(
        &mut self,
        a: &PlayerAction,
        action: Action,
        picked: Vec<CardId>,
        resolution: Resolution,
    ) {
        let more = match a {
            PlayerAction::Recycle { card } => Some(*card),
            _ => None,
        };
        if let Some(c) = more {
            self.note(LogEntry::About {
                card: c,
                note: Note::Picked,
            });
        }
        self.recycle(action, picked, more, resolution);
    }
}
