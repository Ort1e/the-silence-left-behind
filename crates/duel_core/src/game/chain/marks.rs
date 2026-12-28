//! What a chain of two links or more tells: each link's number, on screen (`GameEvent::Chain`) and in the log. A chain
//! of one link tells nothing, so that most plays read as they always have.

use super::{ChainLink, LinkKind};
use crate::card::CardId;
use crate::game::{Game, GameEvent, LinkMark, LogEntry, Spot, Who};

impl Game {
    /// Tells the links as they stand, if this chain is numbered. `resolving`: the last one is about to resolve.
    pub(super) fn tell_chain(&mut self, resolving: bool) {
        let Some(chain) = self.queue.chain.as_ref().filter(|c| c.numbered) else {
            return;
        };
        if !self.stepping {
            return;
        }
        let links = chain.links.iter().map(|l| self.link_mark(l)).collect();
        self.emit(GameEvent::Chain { links, resolving });
    }

    /// The last link is about to resolve: it is shown, and its number is logged.
    pub(super) fn tell_resolving(&mut self) {
        let Some(chain) = self.queue.chain.as_ref().filter(|c| c.numbered) else {
            return;
        };
        let Some(link) = chain.links.last() else {
            return;
        };
        let entry = LogEntry::Resolves {
            number: chain.links.len(),
            who: link.who(),
            card: link.resolution.card,
            negated: link.negated,
        };
        self.tell_chain(true);
        self.note(entry);
    }

    fn link_mark(&self, link: &ChainLink) -> LinkMark {
        let who = link.who();
        let card = link.resolution.card;
        LinkMark {
            who,
            card,
            spot: card.map(|c| self.link_spot(who, c, link)),
            negated: link.negated,
        }
    }

    /// Where the link's card is now: its zone while it stays there, else the pile it went to.
    fn link_spot(&self, w: Who, card: CardId, link: &ChainLink) -> Spot {
        let side = self.side(w);
        let spell_at = |z: usize| side.spell_traps[z].as_ref().is_some_and(|s| s.card == card);
        let zone = match link.kind {
            LinkKind::Trap(z) | LinkKind::Placed(z) | LinkKind::SetSpell(z) => {
                spell_at(z).then_some(Spot::SpellTrap(z))
            }
            _ => link
                .resolution
                .zone
                .filter(|&z| self.still_at(w, card, Some(z)))
                .map(Spot::Monster),
        };
        zone.or_else(|| {
            let z = (0..side.spell_traps.len()).find(|&z| spell_at(z));
            z.map(Spot::SpellTrap)
        })
        .or_else(|| {
            let field = side.field_spell.as_ref();
            field.is_some_and(|s| s.card == card).then_some(Spot::Field)
        })
        // A spell you activated is in play until its link has resolved.
        .or_else(|| {
            let played = link.trigger == crate::card::Trigger::OnActivate && !self.piloted(w);
            played.then_some(Spot::Played)
        })
        .or_else(|| {
            let at = side.graveyard.iter().rposition(|&c| c == card);
            at.map(Spot::Graveyard)
        })
        .or_else(|| self.spot_of(w, card, None))
        .unwrap_or(Spot::Outside)
    }
}
