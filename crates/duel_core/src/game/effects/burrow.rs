//! Face-down monsters (docs/design/game-design.md, "Enemy design"): set, then emerging or turned up.

use crate::card::{CardId, CounterSource, Emerge, Trigger};
use crate::game::{Fate, LogEntry, Public};
use crate::game::{FieldMonster, Game, GameEvent, Spot, Who, Zone};

impl Game {
    /// Puts `c` face-down in defense position in the empty `zone`. It isn't a summon: nothing answers it.
    pub(in crate::game) fn set_monster(&mut self, w: Who, zone: usize, c: CardId, from: Spot) {
        let mut m = FieldMonster::new(c, false);
        m.face_down = true;
        m.serial = self.next_serial();
        m.set_half_turn = self.half_turn;
        self.side_mut(w).monsters[zone] = Some(m);
        self.emit_move_down(w, c, from, Spot::Monster(zone));
        self.focus = Some((w, Zone::Monster(zone)));
        self.note(LogEntry::SetsMonster { who: w });
    }

    /// True if the monster in `zone` is face-down.
    pub(crate) fn face_down(&self, w: Who, zone: usize) -> bool {
        matches!(&self.side(w).monsters[zone], Some(m) if m.face_down)
    }

    /// What makes the face-down monster in `zone` emerge; `None` if it isn't one.
    fn burrow(&self, w: Who, zone: usize) -> Option<Emerge> {
        let m = self.side(w).monsters[zone].as_ref()?;
        self.card(m.card).burrow.filter(|_| m.face_down)
    }

    /// The monster's name, if the opponent of `w` can read it.
    pub(crate) fn public_name(&self, w: Who, zone: usize) -> Public {
        match &self.side(w).monsters[zone] {
            Some(m) if m.face_down => Public::FaceDown,
            Some(m) => Public::Card(m.card),
            None => Public::EmptyZone,
        }
    }

    fn turn_up(&mut self, w: Who, zone: usize, attack_position: bool) -> Option<CardId> {
        let m = self.side_mut(w).monsters[zone].as_mut()?;
        m.face_down = false;
        m.attack_position = attack_position;
        let card = m.card;
        self.focus = Some((w, Zone::Monster(zone)));
        self.told_printed(w, zone, card);
        self.emit(GameEvent::TurnedUp {
            who: w,
            zone,
            card,
            attack_position,
        });
        Some(card)
    }

    /// The face-down monster in `zone` emerges: face-up in attack position, then its effect (`pool_trigger`).
    pub(in crate::game) fn emerge(&mut self, w: Who, zone: usize) {
        if !self.face_down(w, zone) {
            return;
        }
        let Some(card) = self.turn_up(w, zone, true) else {
            return;
        };
        self.note(LogEntry::Side {
            who: w,
            fate: Fate::Emerges,
            card,
        });
        self.add_counters(w, CounterSource::Emerge);
        self.pool_trigger(w, card, Trigger::OnEmerge, zone);
    }

    /// The face-down monster in `zone` is attacked: it emerges, or only turns up (no effect, still in defense).
    pub(in crate::game) fn face_down_attacked(&mut self, w: Who, zone: usize) {
        if self.burrow(w, zone) == Some(Emerge::Attacked) {
            self.emerge(w, zone);
        } else if let Some(card) = self.turn_up(w, zone, false) {
            self.note(LogEntry::Side {
                who: w,
                fate: Fate::TurnsUp,
                card,
            });
        }
    }

    /// Start of `w`'s turn.
    pub(in crate::game) fn emerge_at_turn_start(&mut self, w: Who, zone: usize) {
        if self.burrow(w, zone) == Some(Emerge::TurnStart) {
            self.emerge(w, zone);
        }
    }

    /// A monster of `w` was destroyed: the first one waiting for that emerges.
    pub(in crate::game) fn emerge_after_destruction(&mut self, w: Who) {
        let waiting =
            (0..self.rules.zones).find(|&z| self.burrow(w, z) == Some(Emerge::AllyDestroyed));
        if let Some(z) = waiting
            && self.outcome.is_none()
        {
            self.emerge(w, z);
        }
    }

    /// The first `count` face-down monsters of `w` emerge.
    pub(in crate::game) fn unearth(&mut self, w: Who, count: u8) {
        let mut hidden: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| self.face_down(w, z))
            .collect();
        hidden.truncate(usize::from(count));
        for z in hidden {
            self.emerge(w, z);
        }
    }
}
