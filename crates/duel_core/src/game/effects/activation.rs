//! One path to activate an effect, for a person and for the pools: pay its cost, get its answer, resolve.

use crate::card::{CardId, Trigger};
use crate::game::{Decider, Game, Pile, Resolution, Spot, Target, Who, Window};
use crate::game::{Deed, LogEntry};

impl Game {
    /// A normal spell of `w` activates from `from` (`Spot::Played` from your hand, `Spot::Outside` from a pool),
    /// pays its cost and resolves.
    pub(in crate::game) fn activate_normal_spell(
        &mut self,
        w: Who,
        c: CardId,
        from: Spot,
        target: Option<Target>,
    ) {
        self.emit_activated(w, c, from);
        self.note(LogEntry::Card {
            who: w,
            deed: Deed::Activate,
            card: c,
        });
        self.activate_with_cost(
            Trigger::OnActivate,
            Resolution::new(w, Some(c), target, None),
        );
    }

    /// Pays the `trigger` effect cost of `r`'s card, then resolves the effect. A discard cost of a person
    /// with a choice to make opens `Prompt::DiscardCost` first.
    pub(in crate::game) fn activate_with_cost(&mut self, trigger: Trigger, r: Resolution) {
        let Some(card) = r.card else { return };
        let w = r.who;
        if let Some(z) = r.zone {
            self.emit_activated(w, card, Spot::Monster(z));
        } else if trigger == Trigger::OnBanished
            && let Some(spot) = self.spot_of(w, card, None)
        {
            self.emit_activated(w, card, spot);
        }
        let d = self.decider(w);
        if self.pay_effect_cost(d, trigger, &r) {
            self.resolve_paid(d, trigger, r);
        }
    }

    /// The cost is paid: the effect gets its answer and resolves. A person's spell can still be negated, and
    /// goes to the graveyard afterwards; a person facing a pilot's effect gets a window to answer it first.
    pub(in crate::game) fn resolve_paid(&mut self, d: Decider, trigger: Trigger, r: Resolution) {
        let Some(card) = r.card else { return };
        let w = r.who;
        match d {
            Decider::Prompt => {
                let spell = trigger == Trigger::OnActivate;
                if !spell || !self.enemy_negates_spell_trap(card, None) {
                    self.resolve_trigger(trigger, r);
                }
                if spell {
                    self.land(w, card, Spot::Played, Pile::Graveyard);
                }
            }
            Decider::Pilot => {
                if !self.person_answers(w, card, trigger, r.zone) {
                    self.resolve_trigger(trigger, r);
                }
            }
        }
    }

    /// A person facing `w`'s effect with a trap for it gets a window to answer it first. True if it opened.
    pub(in crate::game) fn person_answers(
        &mut self,
        w: Who,
        card: CardId,
        trigger: Trigger,
        zone: Option<usize>,
    ) -> bool {
        let win = Window::MonsterEffect {
            card,
            trigger,
            zone,
        };
        let open = !self.piloted(w.other()) && self.has_responses(&win);
        if open {
            self.queue.window = Some(win);
        }
        open
    }
}
