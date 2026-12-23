//! Costs you choose how to pay (docs/design/game-design.md, "Costs"): which graveyard or banished cards,
//! which of your monsters. Asked before the action is performed, then `pay_cost` takes the cards picked.
//! A mill always takes the top of the deck; a discard has its own prompt (`costs.rs`).

use crate::card::{CardId, Cost, Filter, Kind, Trigger};
use crate::game::{CostPick, Game, Paying, Pile, PlayerAction, Prompt, Who};
use crate::game::{LogEntry, Note};

impl Game {
    /// The card whose cost `a` pays, and the cost, when it is one you pick (banish, shuffle back, tribute,
    /// banish from the field).
    pub(in crate::game) fn picked_cost(&self, a: &PlayerAction) -> Option<(CardId, Cost)> {
        let p = &self.board.player;
        let (card, trigger) = match a {
            PlayerAction::ActivateSpell { hand, .. } => {
                let c = p.hand[*hand];
                if self.card(c).kind != Kind::Spell {
                    return None;
                }
                (c, Trigger::OnActivate)
            }
            PlayerAction::GraveyardEffect { graveyard, .. } => {
                (p.graveyard[*graveyard], Trigger::BanishFromGraveyard)
            }
            PlayerAction::MonsterEffect { zone, .. } => {
                let c = p.monsters[*zone].as_ref()?.card;
                let mut effects = self.card(c).effects.iter();
                let e =
                    effects.find(|e| matches!(e.trigger, Trigger::Quick | Trigger::Ignition))?;
                (c, e.trigger)
            }
            PlayerAction::ActivateTrigger { .. } => match &self.queue.prompt {
                Some(Prompt::Trigger { card, trigger, .. }) => (*card, *trigger),
                _ => return None,
            },
            PlayerAction::ActivateTrap { zone, .. } => {
                let c = p.spell_traps[*zone].as_ref()?.card;
                let t = self
                    .queue
                    .window
                    .as_ref()
                    .map_or(Trigger::WhenEnemyMonsterEffect, |w| w.trigger().0);
                (c, t)
            }
            _ => return None,
        };
        let cost = self.effect_cost(card, trigger)?;
        let picked = matches!(
            cost,
            Cost::Banish { .. }
                | Cost::ShuffleBanished { .. }
                | Cost::Tribute { .. }
                | Cost::BanishField { .. }
        );
        picked.then(|| (card, cost.clone()))
    }

    /// The pile a card cost of `a` takes from, as it will be when the cost is paid (a graveyard effect's own
    /// card has gone to the banished pile), without the cards already `picked`.
    fn cost_pile(&self, a: &PlayerAction, cost: &Cost, picked: &[CostPick]) -> Vec<CardId> {
        let p = &self.board.player;
        let banish = matches!(cost, Cost::Banish { .. });
        let mut pile = if banish {
            p.graveyard.clone()
        } else {
            p.banished.clone()
        };
        if let PlayerAction::GraveyardEffect { graveyard, .. } = a {
            let own = p.graveyard[*graveyard];
            if banish {
                remove_one(&mut pile, own);
            } else {
                pile.push(own);
            }
        }
        for pick in picked {
            if let CostPick::Card(c) = pick {
                remove_one(&mut pile, *c);
            }
        }
        pile
    }

    /// What can still pay `cost`, every copy (the zones of monsters, or the matching cards of its pile).
    fn cost_candidates(&self, a: &PlayerAction, cost: &Cost, picked: &[CostPick]) -> Vec<CostPick> {
        let Some(f) = cost.filter() else {
            return vec![];
        };
        match cost {
            Cost::Tribute { .. } | Cost::BanishField { .. } => self
                .cost_monsters(Who::Player, f)
                .into_iter()
                .map(CostPick::Zone)
                .filter(|z| !picked.contains(z))
                .collect(),
            _ => self
                .cost_pile(a, cost, picked)
                .into_iter()
                .filter(|&c| f.matches(self.card(c)))
                .map(CostPick::Card)
                .collect(),
        }
    }

    /// The card a side that doesn't choose would pay with next (`pay_cost`'s own pick): what the bot prefers.
    pub(in crate::game) fn usual_cost_pick(
        &self,
        a: &PlayerAction,
        cost: &Cost,
        picked: &[CostPick],
    ) -> Option<CostPick> {
        let f = cost.filter()?;
        match cost {
            Cost::Tribute { .. } | Cost::BanishField { .. } => {
                let zones = self.cost_candidates(a, cost, picked);
                let acts = zones.iter().copied().find(|z| {
                    let CostPick::Zone(z) = *z else { return false };
                    let m = self.board.player.monsters[z].as_ref();
                    matches!(cost, Cost::BanishField { .. })
                        && m.is_some_and(|m| self.banish_acts(Who::Player, m.card, Some(z)))
                });
                acts.or(zones.first().copied())
            }
            _ => {
                let pile = self.cost_pile(a, cost, picked);
                let i = self.cost_pick(&pile, f)?;
                Some(CostPick::Card(pile[i]))
            }
        }
    }

    /// The answer to the open `Prompt::Cost` that a side that doesn't choose would give.
    pub(crate) fn usual_cost_answer(&self) -> Option<CostPick> {
        match &self.queue.prompt {
            Some(Prompt::Cost {
                cost,
                action,
                picked,
                ..
            }) => self.usual_cost_pick(action, cost, picked),
            _ => None,
        }
    }

    /// Picks `a`'s cost while there is no choice (one kind of card left, or exactly enough), opens
    /// `Prompt::Cost` at the first choice, then performs `a` with the cards picked.
    pub(in crate::game) fn pick_cost(&mut self, paying: Paying) {
        let Paying {
            card,
            cost,
            action: a,
            before,
            mut picked,
        } = paying;
        let count = usize::from(cost_count(&cost));
        while picked.len() < count {
            let candidates = self.cost_candidates(&a, &cost, &picked);
            let mut options: Vec<CostPick> = Vec::new();
            for c in &candidates {
                if !options.contains(c) {
                    options.push(*c);
                }
            }
            if candidates.len() > count - picked.len() && options.len() > 1 {
                if picked.is_empty() {
                    self.note(LogEntry::About {
                        card,
                        note: Note::YouChooseCost,
                    });
                }
                self.queue.prompt = Some(Prompt::Cost {
                    card,
                    cost,
                    action: Box::new(a),
                    before,
                    picked,
                    options,
                });
                return;
            }
            match self.usual_cost_pick(&a, &cost, &picked) {
                Some(p) => picked.push(p),
                None => break,
            }
        }
        self.queue.prompt = before.map(|b| *b);
        self.queue.prepaid = Some(picked.into());
        self.perform(a);
        self.queue.prepaid = None;
    }

    /// The next card you picked for the cost being paid, if `w` is you and picked one.
    pub(in crate::game) fn next_paid(&mut self, w: Who) -> Option<CostPick> {
        if w != Who::Player {
            return None;
        }
        self.queue.prepaid.as_mut()?.pop_front()
    }

    /// Index in `pile` of the next card of a cost: the one you picked, else `cost_pick`'s.
    pub(in crate::game) fn paid_index(&mut self, w: Who, pile: Pile, f: &Filter) -> Option<usize> {
        let cards = match pile {
            Pile::Graveyard => &self.side(w).graveyard,
            _ => &self.side(w).banished,
        };
        let usual = self.cost_pick(cards, f);
        match self.next_paid(w) {
            Some(CostPick::Card(c)) => {
                let cards = match pile {
                    Pile::Graveyard => &self.side(w).graveyard,
                    _ => &self.side(w).banished,
                };
                cards.iter().position(|&x| x == c).or(usual)
            }
            _ => usual,
        }
    }
}

fn cost_count(c: &Cost) -> u8 {
    match c {
        Cost::Banish { count, .. }
        | Cost::ShuffleBanished { count, .. }
        | Cost::Discard { count, .. }
        | Cost::Tribute { count, .. }
        | Cost::BanishField { count, .. }
        | Cost::Mill { count }
        | Cost::Detach { count } => *count,
        Cost::Life(_) => 0,
    }
}

fn remove_one(pile: &mut Vec<CardId>, c: CardId) {
    if let Some(i) = pile.iter().position(|&x| x == c) {
        pile.remove(i);
    }
}
