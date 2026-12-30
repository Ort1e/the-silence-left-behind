//! Triggers: they wait for the chain to end, then start the next one, the turn player's first, each side's in the
//! order it wants.

use super::{Chain, Stage};
use crate::card::{CardId, Trigger};
use crate::game::{Deed, Game, LogEntry, Note, Pending, Prompt, Resolution, Target, Waiting, Who};

impl Game {
    /// `card`'s `trigger` effect of `w` waits for the current chain to end (`zone: None`: it isn't on the field).
    pub(in crate::game) fn queue_trigger(
        &mut self,
        who: Who,
        card: CardId,
        trigger: Trigger,
        zone: Option<usize>,
    ) {
        if self.has_trigger(card, trigger) {
            self.queue.triggers.push(Pending {
                who,
                card,
                trigger,
                zone,
            });
        }
    }

    /// The next chain: what happened since the last one, and the triggers it caused.
    pub(super) fn start_chain(&mut self) {
        let first = self.turn_player();
        self.queue.chain = Some(Chain {
            occasions: std::mem::take(&mut self.queue.occasions),
            waiting: std::mem::take(&mut self.queue.triggers),
            ..Chain::new(Stage::Stacking(first), first.other())
        });
    }

    /// `w` stacks one more trigger, or has none left: the other side's turn to stack, then both answer.
    pub(super) fn stack_next(&mut self, w: Who) {
        let stacked = if self.piloted(w) {
            self.pilot_stacks(w)
        } else {
            self.you_stack()
        };
        if stacked {
            return;
        }
        let turn_player = self.turn_player();
        if let Some(chain) = &mut self.queue.chain {
            chain.stage = if w == turn_player {
                Stage::Stacking(w.other())
            } else {
                Stage::Open
            };
        }
    }

    /// The first trigger of a piloted `w` that does something now, in the order they happened. False if it has none.
    fn pilot_stacks(&mut self, w: Who) -> bool {
        while let Some(p) = self.take_waiting(w, 0) {
            let milled =
                p.trigger == Trigger::WhenMilled && self.side(w).graveyard.contains(&p.card);
            if !(milled || self.there(&p))
                || self.spent(w, p.card)
                || self.trigger_limited(w, p.card, p.trigger)
                || self.only_wasted(w, p.card, p.trigger)
                || !self.effect_payable(w, p.card, p.trigger)
            {
                continue;
            }
            let r = Resolution::new(w, Some(p.card), None, p.zone);
            self.pilot_activates(p.trigger, r, None);
            return true;
        }
        false
    }

    /// Asks which of your triggers comes next; a lone "must" one with a single way to use it is added at once. A
    /// trigger whose card left, or that can't be used now, is dropped. False if none is left.
    fn you_stack(&mut self) -> bool {
        let Some(chain) = &mut self.queue.chain else {
            return false;
        };
        let (mine, theirs) = std::mem::take(&mut chain.waiting)
            .into_iter()
            .partition::<Vec<Pending>, _>(|p| p.who == Who::Player);
        chain.waiting = theirs;
        let waiting: Vec<Waiting> = mine.iter().filter_map(|p| self.usable(p)).collect();
        let kept = waiting.iter().map(|x| Pending {
            who: Who::Player,
            card: x.card,
            trigger: x.trigger,
            zone: x.zone,
        });
        if let Some(chain) = &mut self.queue.chain {
            chain.waiting.extend(kept);
        }
        match waiting.as_slice() {
            [] => return false,
            [only] if only.mandatory && only.options.len() == 1 => {
                let target = only.options[0];
                self.stack_yours(0, target);
            }
            _ => self.queue.prompt = Some(Prompt::Trigger { waiting }),
        }
        true
    }

    /// Your waiting trigger as the prompt offers it, if it can be used now.
    fn usable(&self, p: &Pending) -> Option<Waiting> {
        let limited = || self.trigger_limited(p.who, p.card, p.trigger);
        if !self.there(p) || self.spent(p.who, p.card) || limited() {
            return None;
        }
        let options = self.trigger_options(p.who, p.card, p.trigger);
        let mut effects = self.card(p.card).effects.iter();
        (!options.is_empty()).then(|| Waiting {
            card: p.card,
            trigger: p.trigger,
            zone: p.zone,
            options,
            mandatory: effects.any(|e| e.trigger == p.trigger && e.mandatory),
        })
    }

    /// Whether the trigger's card is still where it waits, face-up. A face-up spell's has no zone: it is on the field.
    fn there(&self, p: &Pending) -> bool {
        let acts = p.zone.is_none_or(|z| {
            let m = self.side(p.who).monsters[z].as_ref();
            m.is_some_and(|m| m.acts())
        });
        (acts && self.still_at(p.who, p.card, p.zone))
            || (p.zone.is_none()
                && self
                    .side(p.who)
                    .face_up_spells()
                    .any(|st| st.card == p.card))
    }

    /// Your waiting trigger `index` goes on the chain, aimed at `target`.
    pub(in crate::game) fn stack_yours(&mut self, index: usize, target: Option<Target>) {
        if let Some(p) = self.take_waiting(Who::Player, index) {
            let r = Resolution::new(Who::Player, Some(p.card), target, p.zone);
            self.activate_with_cost(p.trigger, r);
        }
    }

    /// `ActivateTrigger`: the trigger you picked is used.
    pub(in crate::game) fn use_trigger(&mut self, card: CardId, index: usize, t: Option<Target>) {
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::ActivateEffect,
            card,
        });
        self.stack_yours(index, t);
    }

    /// `DeclineTrigger`: none of the triggers left is used.
    pub(in crate::game) fn decline_triggers(&mut self) {
        while let Some(p) = self.take_waiting(Who::Player, 0) {
            self.note(LogEntry::About {
                card: p.card,
                note: Note::NotUsed,
            });
        }
    }

    /// Takes `w`'s waiting trigger `index` (counted among its own).
    fn take_waiting(&mut self, w: Who, index: usize) -> Option<Pending> {
        let waiting = &mut self.queue.chain.as_mut()?.waiting;
        let at = (0..waiting.len())
            .filter(|&i| waiting[i].who == w)
            .nth(index)?;
        Some(waiting.remove(at))
    }
}
