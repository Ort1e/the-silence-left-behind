//! One path to activate an effect, for a person and for the pools: pay its cost, put it on the chain.

use crate::card::{CardId, Trigger};
use crate::game::{Deed, LogEntry};
use crate::game::{Game, Resolution, Spot, Target, Who};

impl Game {
    /// A normal spell of `w` activates from `from` (`Spot::Played` from your hand, `Spot::Outside` from a pool),
    /// and pays its cost.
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

    /// Pays the `trigger` effect cost of `r`'s card, then adds the effect to the chain. A discard cost of a person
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
            self.add_effect_link(trigger, r, None);
        }
    }
}
