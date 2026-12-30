//! Adding a link: its cost is paid, its target chosen.

use super::{Answered, Chain, ChainLink, LinkKind, Stage};
use crate::card::{CardId, Kind, Trigger};
use crate::game::{Decider, Game, Resolution, Target, Who};

impl Game {
    /// How many links the chain has, if one is open.
    pub fn links(&self) -> Option<usize> {
        self.queue.chain.as_ref().map(|c| c.links.len())
    }

    /// Adds a paid effect to the chain, or starts one with it. The other side is asked first.
    pub(in crate::game) fn add_link(&mut self, mut link: ChainLink) {
        let w = link.who();
        link.aimed = self.target_serial(&link.resolution);
        let answered = self.queue.window.take();
        debug_assert!(answered.is_none() || w == Who::Player);
        // The activation of a spell: not the later effect of one in play.
        let spell = link.resolution.card.filter(|&c| {
            let activation = link.kind != LinkKind::Effect || link.trigger == Trigger::OnActivate;
            activation && self.card(c).kind.is_spell()
        });
        let chain = self
            .queue
            .chain
            .get_or_insert_with(|| Chain::new(Stage::Open, w));
        chain.links.push(link);
        chain.priority = w.other();
        chain.passes = 0;
        chain.numbered |= chain.links.len() > 1;
        self.tell_chain(false);
        if let Some(card) = spell {
            self.gear_on_spell(w, card);
        }
    }

    /// The `serial` of the monster `r` targets, if it targets one.
    pub(super) fn target_serial(&self, r: &Resolution) -> Option<u32> {
        let m = match r.target? {
            Target::OwnMonster(z) => &self.side(r.who).monsters[z],
            Target::EnemyMonster(z) => &self.side(r.who.other()).monsters[z],
            _ => return None,
        };
        m.as_ref().map(|m| m.serial)
    }

    /// Adds the `trigger` effects of `r`'s card, their cost paid.
    pub(in crate::game) fn add_effect_link(
        &mut self,
        trigger: Trigger,
        r: Resolution,
        answers: Option<Answered>,
    ) {
        let Some(card) = r.card else { return };
        let mut effects = self.card(card).effects.iter();
        if effects.any(|e| e.trigger == trigger && e.once_per_fight) {
            self.side_mut(r.who).used_once_per_fight.push(card);
        }
        self.mark_used(r.who, card, |e| e.trigger == trigger && e.once_per_turn);
        let set = self.turned_up_spell(r.who, card);
        let kind = set.map_or(LinkKind::Effect, LinkKind::SetSpell);
        self.add_link(ChainLink {
            answers,
            ..ChainLink::new(kind, trigger, r)
        });
    }

    /// The zone of `w`'s set quick-play spell `card` just turned face up: no link is its yet.
    fn turned_up_spell(&self, w: Who, card: CardId) -> Option<usize> {
        if self.card(card).kind != Kind::QuickSpell {
            return None;
        }
        let links = self.queue.chain.iter().flat_map(|c| &c.links);
        let linked: Vec<LinkKind> = links.filter(|l| l.who() == w).map(|l| l.kind).collect();
        let mut zones = self.side(w).spell_traps.iter().enumerate();
        zones.find_map(|(z, st)| {
            let up = st
                .as_ref()
                .is_some_and(|st| st.card == card && !st.face_down);
            (up && !linked.contains(&LinkKind::SetSpell(z))).then_some(z)
        })
    }

    /// A piloted side activates `card`'s `trigger` effect: its cost is paid, then it is on the chain.
    pub(in crate::game) fn pilot_activates(
        &mut self,
        trigger: Trigger,
        r: Resolution,
        answers: Option<Answered>,
    ) {
        let Some(card) = r.card else { return };
        if let Some(spot) = self.spot_of(r.who, card, r.zone) {
            self.emit_activated(r.who, card, spot);
        }
        self.pay_effect_cost(Decider::Pilot, trigger, &r);
        self.add_effect_link(trigger, r, answers);
    }

    /// The link an answer was added against.
    pub(in crate::game) fn answered_link(&self, answers: Option<Answered>) -> Option<&ChainLink> {
        match answers {
            Some(Answered::Effect(i)) => self.queue.chain.as_ref()?.links.get(i),
            _ => None,
        }
    }

    /// The card of `w`'s that can negate the activation of the last link, a spell or a trap of the other side
    /// (`NegateSpellTrap`, once per turn), and the link it answers.
    pub(in crate::game) fn negation(&self, w: Who) -> Option<(CardId, usize, Answered)> {
        use crate::card::Action;
        use crate::game::Source;
        let chain = self.queue.chain.as_ref()?;
        let (i, link) = chain.links.iter().enumerate().next_back()?;
        let spell_trap = match link.kind {
            LinkKind::Trap(_)
            | LinkKind::Placed(_)
            | LinkKind::SetSpell(_)
            | LinkKind::FieldSpell => true,
            LinkKind::Effect => link.trigger == Trigger::OnActivate,
            LinkKind::Power | LinkKind::Negation => false,
        };
        if !spell_trap || link.negated || link.who() == w {
            return None;
        }
        self.active_effects(w)
            .find_map(|(src, e)| match (src, &e.action) {
                (Source::Monster(z, m), Action::NegateSpellTrap)
                    if !self.limit_reached(w, m.card, |x| {
                        matches!(x.action, Action::NegateSpellTrap)
                    }) =>
                {
                    Some((m.card, z, Answered::Effect(i)))
                }
                _ => None,
            })
    }
}
