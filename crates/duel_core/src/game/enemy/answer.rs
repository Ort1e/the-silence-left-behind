//! What a piloted side adds to the chain when it has priority. It answers each thing once with a trap and once with a
//! Quick effect, and never its own links.

use crate::card::{Action, CardId, Trigger};
use crate::game::{Answered, ChainLink, Game, LinkKind, Opening, Resolution, Who, Zone};

impl Game {
    /// `w` adds one answer, if it has a useful one. False: it passes.
    pub(in crate::game) fn pilot_answers(&mut self, w: Who) -> bool {
        if self.negate_activation(w) {
            return true;
        }
        let openings = self.openings(w);
        openings.iter().any(|&o| self.answer_with_set_trap(w, o))
            || openings.iter().any(|&o| self.answer_with_quick(w, o))
    }

    /// Sovereign of the Ring-like monsters: once per turn, negate the activation of a spell or trap.
    fn negate_activation(&mut self, w: Who) -> bool {
        let Some((card, zone, answers)) = self.negation(w) else {
            return false;
        };
        self.mark_used(w, card, |e| matches!(e.action, Action::NegateSpellTrap));
        crate::used::named(&self.reg, card, "Action", "NegateSpellTrap");
        self.focus = Some((w, Zone::Monster(zone)));
        let r = Resolution::new(w, Some(card), None, Some(zone));
        self.add_link(ChainLink {
            answers: Some(answers),
            ..ChainLink::new(LinkKind::Negation, Trigger::Continuous, r)
        });
        true
    }

    /// Its first set trap that answers `o`, unless one already does.
    fn answer_with_set_trap(&mut self, w: Who, o: Opening) -> bool {
        if self.trap_answering(w, o.answers).is_some() {
            return false;
        }
        let zones = 0..self.rules.zones;
        let usable = zones.into_iter().find(|&z| {
            let trap = self.side(w).spell_traps[z].as_ref().map(|st| st.card);
            self.trap_usable(w, z, o.trigger, o.target)
                && trap.is_some_and(|c| !self.only_wasted(w, c, o.trigger))
        });
        let Some(zone) = usable else { return false };
        self.activate_trap(w, zone, o, None);
        true
    }

    /// Its first Quick effect answers an attack, a monster effect or a special summon, aimed at that monster, unless one
    /// already does or its trap stops it.
    fn answer_with_quick(&mut self, w: Who, o: Opening) -> bool {
        let about = match o.trigger {
            Trigger::WhenEnemyAttacks => self.attacking.map(|(_, z)| z),
            Trigger::WhenEnemyMonsterEffect | Trigger::WhenOpponentSpecialSummons => o.target,
            _ => return false,
        };
        let stops = |c: CardId| {
            self.card(c).effects.iter().any(|e| {
                matches!(
                    e.action,
                    Action::NegateAttack
                        | Action::ReflectAttack
                        | Action::DestroyAttacker
                        | Action::NegateEffect
                )
            })
        };
        if self.quick_answering(w, o.answers)
            || self.trap_answering(w, o.answers).is_some_and(stops)
        {
            return false;
        }
        self.use_quick(w, about, Some(o.answers))
    }

    /// `w`'s links that answer `what`.
    fn answers_to(&self, w: Who, what: Answered) -> impl Iterator<Item = &ChainLink> {
        let links = self.queue.chain.iter().flat_map(|c| &c.links);
        links.filter(move |l| l.who() == w && l.answers == Some(what))
    }

    fn trap_answering(&self, w: Who, what: Answered) -> Option<CardId> {
        self.answers_to(w, what)
            .find(|l| matches!(l.kind, LinkKind::Trap(_)))?
            .resolution
            .card
    }

    fn quick_answering(&self, w: Who, what: Answered) -> bool {
        self.answers_to(w, what).any(|l| l.kind == LinkKind::Effect)
    }
}
