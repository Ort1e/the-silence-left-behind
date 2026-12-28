//! Quick-play spells: from your hand in your turn, in answer too; set, in either turn from the next one on.

use crate::card::{CardId, Kind, Trigger};
use crate::game::{Deed, LogEntry};
use crate::game::{Game, PlayerAction, Resolution, Spot, Target, Who};

impl Game {
    /// The quick-play spells you can use now: the set ones, and in your turn those of your hand.
    pub(in crate::game) fn quick_plays(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        if self.turn_player() == Who::Player {
            let mut seen: Vec<CardId> = Vec::new();
            for (hand, &c) in self.board.player.hand.iter().enumerate() {
                if self.card(c).kind == Kind::QuickSpell && !seen.contains(&c) {
                    seen.push(c);
                    let targets = self.spell_targets(c, self.spell_cost_payable(c));
                    out.extend(targets.map(|target| PlayerAction::ActivateSpell { hand, target }));
                }
            }
        }
        for zone in 0..self.rules.zones {
            if let Some(c) = self.ready_quick_spell(zone) {
                let cost = self.effect_cost(c, Trigger::OnActivate);
                let payable = cost.is_none_or(|x| self.cost_payable(Who::Player, x, None));
                let targets = self.spell_targets(c, payable);
                out.extend(targets.map(|choice| PlayerAction::ActivateSet { zone, choice }));
            }
        }
        out
    }

    /// The ways your spell `c` can be used now, one per target.
    pub(super) fn spell_targets(
        &self,
        c: CardId,
        payable: bool,
    ) -> impl Iterator<Item = Option<Target>> + use<> {
        let usable = payable && !self.spent(Who::Player, c);
        let targets = usable.then(|| {
            let actions = self.live_actions(Who::Player, c, Trigger::OnActivate);
            self.activation_options(Who::Player, &actions, None, None)
        });
        targets.unwrap_or_default().into_iter()
    }

    /// Your quick-play spell set in `zone`, if it can be used: never the turn it was set.
    pub(crate) fn ready_quick_spell(&self, zone: usize) -> Option<CardId> {
        let st = self.board.player.spell_traps[zone].as_ref()?;
        let ready = st.face_down && st.set_half_turn != self.half_turn;
        (ready && self.card(st.card).kind == Kind::QuickSpell).then_some(st.card)
    }

    /// Your quick-play spell set in `zone` is turned up and goes on the chain.
    pub(super) fn activate_set_spell(&mut self, zone: usize, card: CardId, choice: Option<Target>) {
        if let Some(st) = self.board.player.spell_traps[zone].as_mut() {
            st.face_down = false;
        }
        self.emit_activated(Who::Player, card, Spot::SpellTrap(zone));
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::Activate,
            card,
        });
        self.activate_with_cost(
            Trigger::OnActivate,
            Resolution::new(Who::Player, Some(card), choice, None),
        );
    }
}
