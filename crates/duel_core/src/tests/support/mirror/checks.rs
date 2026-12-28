//! Events that change nothing: what they are about must be there.

use super::Mirror;
use crate::game::{LinkMark, Place, Spot};
use crate::tests::*;

impl Mirror {
    pub(super) fn check_attack(&mut self, who: Who, zone: usize, target: Option<usize>) {
        let attacker = self.side(who).monsters[zone].as_ref().expect("a monster");
        let card = attacker.card;
        self.declared.push(card);
        let defender = &self.side(who.other()).monsters;
        assert!(
            target.is_none_or(|t| defender[t].is_some()),
            "{who:?} attacks an empty zone {target:?}"
        );
    }

    pub(super) fn check_strike(&mut self, who: Who, zone: usize) {
        let m = self.side(who).monsters[zone].as_ref().expect("a monster");
        let card = m.card;
        assert!(
            self.declared.contains(&card),
            "{who:?} strikes without declaring (zone {zone})"
        );
    }

    pub(super) fn check_marks(&mut self, links: &[LinkMark]) {
        for l in links {
            if let (Some(card), Some(spot)) = (l.card, l.spot) {
                self.check_mark(card, l.who, spot);
            }
        }
    }

    fn check_mark(&mut self, card: CardId, who: Who, spot: Spot) {
        let s = self.side(who);
        let there = match spot {
            Spot::Played => s.played.contains(&card),
            Spot::Graveyard(i) => s.graveyard.get(i) == Some(&card),
            Spot::Banished(i) => s.banished.get(i) == Some(&card),
            Spot::Monster(z) => s.monsters[z].as_ref().is_some_and(|m| m.card == card),
            Spot::SpellTrap(z) => s.spell_traps[z].as_ref().is_some_and(|st| st.card == card),
            Spot::Field => s.field_spell.as_ref().is_some_and(|st| st.card == card),
            Spot::Outside => true,
            other => panic!("a link's card in {other:?}"),
        };
        assert!(there, "{card:?} of {who:?} not in {spot:?}");
    }

    pub(super) fn check_activated(&mut self, card: Option<CardId>, place: Option<Place>) {
        let (Some(card), Some(p)) = (card, place) else {
            assert_eq!((card, place), (None, None), "a power has neither");
            return;
        };
        let s = self.side(p.who);
        let there = match p.spot {
            Spot::Played => s.played.last().copied(),
            Spot::Banished(i) => Some(s.banished[i]),
            Spot::Monster(z) => s.monsters[z].as_ref().map(|m| m.card),
            Spot::SpellTrap(z) => s.spell_traps[z].as_ref().map(|st| st.card),
            Spot::Field => s.field_spell.as_ref().map(|st| st.card),
            Spot::Outside => Some(card),
            other => panic!("activated from {other:?}"),
        };
        assert_eq!(there, Some(card), "activated at {p:?}");
        // An activated trap turns up, and stays there until it resolves.
        if let Spot::SpellTrap(z) = p.spot
            && let Some(st) = self.side(p.who).spell_traps[z].as_mut()
        {
            st.face_down = false;
        }
        self.declared.push(card);
    }
}
