//! Your decisions while effects resolve: trigger effects ("you can"), deck picks, and the
//! options an enemy effect lets you choose.

use crate::card::{Action, CardId};
use crate::game::{CostPick, Game, How, Paying, PlayerAction, Prompt, Resolution, Target, Who};
use crate::game::{LogEntry, Note};

impl Game {
    /// The answers to the open prompt.
    pub(in crate::game) fn prompt_actions(&self, p: &Prompt) -> Vec<PlayerAction> {
        match p {
            Prompt::Trigger { waiting } => {
                let each = waiting.iter().enumerate();
                let mut out: Vec<PlayerAction> = each
                    .flat_map(|(index, w)| {
                        let options = w.options.iter();
                        options.map(move |&target| PlayerAction::ActivateTrigger { index, target })
                    })
                    .collect();
                if !waiting.iter().any(|w| w.mandatory) {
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
            Prompt::Redeclare { attack } => {
                let d = attack.who.other();
                let mut out: Vec<PlayerAction> = (0..self.rules.zones)
                    .filter(|&z| self.side(d).monsters[z].is_some())
                    .map(|t| PlayerAction::Attack {
                        attacker: attack.zone,
                        target: Some(t),
                    })
                    .collect();
                // A direct attack only when the opponent has no monster, as in the battle phase.
                if out.is_empty() {
                    out.push(PlayerAction::Attack {
                        attacker: attack.zone,
                        target: None,
                    });
                }
                out.push(PlayerAction::Pass);
                out
            }
            Prompt::SummonPosition { .. } => vec![
                PlayerAction::SummonPosition { defense: false },
                PlayerAction::SummonPosition { defense: true },
            ],
        }
    }

    /// Applies an answer to the open prompt (`apply` checked it is legal).
    pub(in crate::game) fn answer_prompt(&mut self, a: &PlayerAction) {
        match (self.queue.prompt.take(), a) {
            (
                Some(Prompt::Trigger { waiting }),
                PlayerAction::ActivateTrigger { index, target },
            ) => self.use_trigger(waiting[*index].card, *index, *target),
            (Some(Prompt::Trigger { .. }), PlayerAction::DeclineTrigger) => self.decline_triggers(),
            (
                Some(Prompt::Pick {
                    action, resolution, ..
                }),
                PlayerAction::Pick { card: picked },
            ) => {
                let aimed = resolution.aimed(Some(Target::Card(*picked)));
                // The picked card's summon may ask its battle position before it resolves.
                if let Some(question) = self.summon_position_question(&aimed, &action) {
                    let mut cont = resolution.clone();
                    cont.target = aimed.target;
                    self.queue.prompt = Some(question.prompt(action.clone(), cont));
                    return;
                }
                self.resolve_action(&aimed, &action);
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
            (Some(Prompt::Redeclare { attack }), PlayerAction::Attack { target, .. }) => {
                // The attack is declared again, at its new target (or directly).
                self.battle(attack.who, attack.zone, *target);
            }
            (Some(Prompt::Redeclare { .. }), PlayerAction::Pass) => {
                // Not redeclared: the monster has spent its attack this turn.
                self.note(LogEntry::NoLongerHappens);
            }
            (
                Some(Prompt::SummonPosition {
                    card,
                    pile,
                    index,
                    resolution,
                }),
                PlayerAction::SummonPosition { defense },
            ) => {
                let w = resolution.who;
                // The pile may have been reordered since (a bot's imagined line): find the card, not the index.
                let i = self
                    .side(w)
                    .pile(pile)
                    .iter()
                    .position(|&x| x == card)
                    .unwrap_or(index);
                let (c, from) = self.take(w, pile, i);
                debug_assert_eq!(c, card);
                let how = if *defense {
                    How::SpecialDefense
                } else {
                    How::Special
                };
                self.summon(w, c, how, from);
                self.resolve_actions(resolution);
            }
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
                    self.add_effect_link(trigger, r, None);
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
