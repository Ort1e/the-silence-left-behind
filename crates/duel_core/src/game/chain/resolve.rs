//! Resolving the chain, the last link first. A link that asks you something stops here; the next one resolves once it
//! is answered.

use super::{Answered, ChainLink, LinkKind};
use crate::card::{CardId, Trigger};
use crate::game::{Game, GameEvent, LogEntry, Note, Pile, Resolution, Spot, Target, Who, Zone};

impl Game {
    /// Resolves the last link left; with none, the chain is over.
    pub(super) fn resolve_next(&mut self) {
        self.tell_resolving();
        let links = self.queue.chain.as_mut().map(|c| &mut c.links);
        match links.and_then(Vec::pop) {
            Some(link) => self.resolve_link(link),
            // Told empty: the last numbers leave.
            None => {
                self.tell_chain(false);
                self.queue.chain = None;
            }
        }
    }

    fn resolve_link(&mut self, mut link: ChainLink) {
        // Its target left: it does nothing to the monster now in that zone. A pilot aims again; an equip reads it itself.
        let retargets = matches!(link.kind, LinkKind::Placed(_)) || self.piloted(link.who());
        if !retargets && link.aimed != self.target_serial(&link.resolution) {
            link.resolution.target = None;
        }
        let r = &link.resolution;
        let w = r.who;
        let Some(card) = r.card else {
            return self.resolve_power(link.resolution);
        };
        match link.kind {
            LinkKind::Trap(zone) if link.negated => self.discard_trap(w, zone, card),
            LinkKind::Trap(zone) => self.resolve_trap(&link, zone),
            _ if self.source_negated(&link) => self.tell_negated(card, None),
            LinkKind::Negation => {
                if let Some(Answered::Effect(i)) = link.answers {
                    self.negate_link(i, Some(card));
                }
            }
            LinkKind::Placed(zone) => self.resolve_placed(&link, card, zone),
            LinkKind::SetSpell(zone) => {
                if !link.negated {
                    self.resolve_trigger(link.trigger, link.resolution);
                }
                self.discard_trap(w, zone, card);
            }
            LinkKind::FieldSpell => self.resolve_field_spell(&link, card),
            LinkKind::Effect | LinkKind::Power => {
                if !link.negated {
                    // Its monster left or was turned face-down: the effect still resolves, away from the field.
                    let zone = r.zone.filter(|&z| self.up_at(w, card, z));
                    let r = Resolution { zone, ..r.clone() };
                    self.resolve_trigger(link.trigger, r);
                }
                // Your spell was in play until now.
                if link.trigger == Trigger::OnActivate && !self.piloted(w) {
                    self.land(w, card, Spot::Played, Pile::Graveyard);
                }
            }
        }
    }

    /// The link `i` does nothing when its turn comes. `by`: the monster whose effect negates it (`None`: a trap).
    pub(in crate::game) fn negate_link(&mut self, i: usize, by: Option<CardId>) {
        let links = self.queue.chain.as_mut().map(|c| &mut c.links);
        let Some(link) = links.and_then(|l| l.get_mut(i)).filter(|l| !l.negated) else {
            return;
        };
        link.negated = true;
        let Some(card) = link.resolution.card else {
            return;
        };
        self.tell_negated(card, by);
    }

    /// A monster's own effect does nothing while that monster is negated: read as it resolves, so that a monster turned
    /// face-down since is free of it.
    fn source_negated(&self, link: &ChainLink) -> bool {
        let r = &link.resolution;
        let own = matches!(link.kind, LinkKind::Effect | LinkKind::Negation);
        let (Some(z), Some(card)) = (r.zone, r.card) else {
            return false;
        };
        let m = self.side(r.who).monsters[z].as_ref();
        own && !link.negated && m.is_some_and(|m| m.card == card && m.negated)
    }

    fn tell_negated(&mut self, card: CardId, by: Option<CardId>) {
        self.emit(GameEvent::Negated { card, by });
        let (card, note) = match by {
            Some(c) => (c, Note::NegatesActivation),
            None => (card, Note::EffectNegated),
        };
        self.note(LogEntry::About { card, note });
    }

    /// The power acts, then the next one is set or asked for.
    fn resolve_power(&mut self, r: Resolution) {
        self.resolve_actions(r);
        // A different one, asked only when there are two or more to choose from.
        match self.next_powers().as_slice() {
            [] => {}
            &[only] => self.set_power(only),
            _ => self.choosing_power = true,
        }
    }

    /// A field spell is placed once it resolves: a negated one replaces nothing.
    fn resolve_field_spell(&mut self, link: &ChainLink, card: CardId) {
        let w = link.who();
        let from = self.played_from(w);
        if link.negated {
            self.land(w, card, from, Pile::Graveyard);
            return;
        }
        self.focus = Some((w, Zone::Field));
        self.place_field_spell(w, card, from);
        // Enemy only: a field spell can also act once, as it comes into play (The Tragedy's finale).
        if self.piloted(w) {
            let r = Resolution::new(w, Some(card), None, None);
            self.resolve_trigger(Trigger::OnActivate, r);
        }
    }

    /// Where a card of `w` is while it is activated and not on the field.
    fn played_from(&self, w: Who) -> Spot {
        if self.piloted(w) {
            Spot::Outside
        } else {
            Spot::Played
        }
    }

    /// The continuous or equip spell in `zone` comes into force, or leaves if it was negated or has nothing to equip.
    fn resolve_placed(&mut self, link: &ChainLink, card: CardId, zone: usize) {
        let w = link.who();
        let placed = self.side_mut(w).spell_traps[zone].as_mut();
        let Some(st) = placed.filter(|st| st.card == card && st.waiting) else {
            return;
        };
        st.waiting = false;
        let wearer = match link.resolution.target {
            Some(Target::OwnMonster(m)) => Some(m),
            _ => None,
        };
        let there = link.aimed == self.target_serial(&link.resolution);
        let bare = wearer.is_some_and(|m| !there || self.face_down(w, m));
        if link.negated || bare {
            self.remove_spell_trap(w, zone, Pile::Graveyard);
        } else if let Some(m) = wearer {
            self.equip(w, zone, m);
        }
    }

    /// The field spell `card` of `w` is activated.
    pub(in crate::game) fn add_field_link(&mut self, w: Who, card: CardId) {
        let r = Resolution::new(w, Some(card), None, None);
        self.add_link(ChainLink::new(LinkKind::FieldSpell, Trigger::OnActivate, r));
    }

    /// `card` of `w`, just placed in `zone`, waits for its link to resolve. `wearer`: the monster it equips.
    pub(in crate::game) fn add_placed_link(
        &mut self,
        w: Who,
        card: CardId,
        zone: usize,
        wearer: Option<usize>,
    ) {
        if let Some(st) = self.side_mut(w).spell_traps[zone].as_mut() {
            st.waiting = true;
        }
        let r = Resolution::new(w, Some(card), wearer.map(Target::OwnMonster), None);
        self.add_link(ChainLink::new(
            LinkKind::Placed(zone),
            Trigger::OnActivate,
            r,
        ));
    }
}
