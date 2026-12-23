//! Where a piloted side puts its spells and traps: the first free zone, except for its fixed card
//! (`fixed_zone` in `enemy.ron`), which always goes in its own zone, kept free for it.

use crate::card::CardId;
use crate::game::{Game, GameEvent, Who};
use crate::game::{LogEntry, Note};

impl Game {
    /// The fixed card of this side and its zone, if its enemy has one.
    fn fixed_zone(&self, w: Who) -> Option<(CardId, usize)> {
        let f = self.ai(w).def.fixed_zone.as_ref()?;
        Some((self.reg.id(&f.card), f.zone))
    }

    /// The zone a piloted side puts `card` in: the fixed card in its zone if it's free, any other
    /// card in a free zone that isn't that one when it can.
    pub(in crate::game) fn pool_spell_trap_zone(&self, w: Who, card: CardId) -> Option<usize> {
        let free = self.side(w).free_spell_trap_zone();
        let Some((fixed, zone)) = self.fixed_zone(w) else {
            return free;
        };
        let open = |z: usize| self.side(w).spell_traps.get(z).is_some_and(Option::is_none);
        if card == fixed && open(zone) {
            return Some(zone);
        }
        (0..self.rules.zones)
            .find(|&z| z != zone && open(z))
            .or(free)
    }

    /// The fixed card activates from its own zone: said once per fight.
    pub(in crate::game) fn same_spot(&mut self, w: Who, zone: usize, card: CardId) {
        if !self.piloted(w)
            || self.ai(w).same_spot_shown
            || self.fixed_zone(w) != Some((card, zone))
        {
            return;
        }
        self.ai_mut(w).same_spot_shown = true;
        self.emit(GameEvent::SameSpot { who: w });
        self.note(LogEntry::About {
            card,
            note: Note::SameSpot,
        });
    }
}
