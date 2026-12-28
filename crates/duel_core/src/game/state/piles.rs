//! Moving cards between piles, onto the field and off it. Cards move only through here, so every
//! move is recorded (`report/events.rs`).

use crate::card::{CardId, Filter};
use crate::game::{Fate, LogEntry, Note, Shortage};
use crate::game::{FieldMonster, FieldSpellTrap, Game, GameEvent, Side, Spot, Who};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Pile {
    Deck,
    Hand,
    Graveyard,
    Banished,
    Extra,
}

impl Pile {
    fn spot(self, i: usize) -> Spot {
        match self {
            Pile::Deck => Spot::Deck,
            Pile::Hand => Spot::Hand(i),
            Pile::Graveyard => Spot::Graveyard(i),
            Pile::Banished => Spot::Banished(i),
            Pile::Extra => Spot::Extra(i),
        }
    }
}

/// Where a monster goes when it leaves the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::game) enum Exit {
    To(Pile),
    /// Held, to be attached to the Effigy monster being summoned.
    AsMaterial,
    /// Back to the enemy's card pool.
    ToPool,
}

impl Side {
    pub(in crate::game) fn pile(&self, p: Pile) -> &Vec<CardId> {
        match p {
            Pile::Deck => &self.deck,
            Pile::Hand => &self.hand,
            Pile::Graveyard => &self.graveyard,
            Pile::Banished => &self.banished,
            Pile::Extra => &self.vestiges,
        }
    }

    fn pile_mut(&mut self, p: Pile) -> &mut Vec<CardId> {
        match p {
            Pile::Deck => &mut self.deck,
            Pile::Hand => &mut self.hand,
            Pile::Graveyard => &mut self.graveyard,
            Pile::Banished => &mut self.banished,
            Pile::Extra => &mut self.vestiges,
        }
    }
}

impl Game {
    /// Index in the pile of the chosen card if it matches, otherwise of the first match.
    pub(in crate::game) fn find(
        &self,
        w: Who,
        p: Pile,
        f: &Filter,
        choice: Option<CardId>,
    ) -> Option<usize> {
        let pile = self.side(w).pile(p);
        let matches = self.matching(pile, f);
        let pick = choice
            .filter(|c| matches.contains(c))
            .or_else(|| matches.first().copied())?;
        pile.iter().rposition(|&x| x == pick)
    }

    /// Takes a card out of a pile without recording it: the caller puts it somewhere at once, and
    /// gives that the returned spot as `from`.
    pub(in crate::game) fn take(&mut self, w: Who, p: Pile, i: usize) -> (CardId, Spot) {
        (self.side_mut(w).pile_mut(p).remove(i), p.spot(i))
    }

    /// Puts a card that comes from `from` on a pile.
    pub(in crate::game) fn land(&mut self, w: Who, c: CardId, from: Spot, to: Pile) {
        let pile = self.side_mut(w).pile_mut(to);
        pile.push(c);
        let to = to.spot(pile.len() - 1);
        self.emit_move(w, c, from, to);
    }

    pub(in crate::game) fn move_card(&mut self, w: Who, from: Pile, i: usize, to: Pile) -> CardId {
        let (c, spot) = self.take(w, from, i);
        self.land(w, c, spot, to);
        c
    }

    /// Takes a hand card that is being played; `land` or `summon` it from `Spot::Played`.
    pub(in crate::game) fn play_from_hand(&mut self, w: Who, i: usize) -> CardId {
        let (c, spot) = self.take(w, Pile::Hand, i);
        self.emit_move(w, c, spot, Spot::Played);
        c
    }

    pub(in crate::game) fn shuffle_deck(&mut self, w: Who) {
        let mut deck = std::mem::take(&mut self.side_mut(w).deck);
        self.rng.shuffle(&mut deck);
        self.side_mut(w).deck = deck;
        self.emit(GameEvent::Shuffled { who: w });
    }

    /// Puts a spell or trap that comes from `from` in zone `z`.
    pub(in crate::game) fn place_spell_trap(&mut self, w: Who, z: usize, c: CardId, from: Spot) {
        self.fill_spell_zone(w, z, c, false);
        self.emit_move(w, c, from, Spot::SpellTrap(z));
    }

    /// Sets a spell or trap that comes from `from` face down in zone `z`.
    pub(in crate::game) fn set_spell_trap(&mut self, w: Who, z: usize, c: CardId, from: Spot) {
        self.fill_spell_zone(w, z, c, true);
        self.emit_move_down(w, c, from, Spot::SpellTrap(z));
    }

    fn fill_spell_zone(&mut self, w: Who, z: usize, c: CardId, face_down: bool) {
        self.side_mut(w).spell_traps[z] = Some(FieldSpellTrap {
            card: c,
            face_down,
            set_half_turn: self.half_turn,
            equipped_to: None,
            counters: 0,
            waiting: false,
        });
    }

    /// Equips the spell in zone `s` to the monster in zone `monster`.
    pub(in crate::game) fn equip(&mut self, w: Who, s: usize, monster: usize) {
        if let Some(st) = self.side_mut(w).spell_traps[s].as_mut() {
            st.equipped_to = Some(monster);
            self.emit(GameEvent::Equipped {
                who: w,
                spell_trap: s,
                monster,
            });
        }
    }

    /// Takes the spell or trap in zone `s` off the field.
    pub(in crate::game) fn remove_spell_trap(
        &mut self,
        w: Who,
        s: usize,
        to: Pile,
    ) -> Option<CardId> {
        let c = self.side_mut(w).spell_traps[s].take()?.card;
        self.land(w, c, Spot::SpellTrap(s), to);
        Some(c)
    }

    /// Takes a spell or trap (zone `s`; `None`: the field spell) back to the enemy's card pool.
    pub(in crate::game) fn spell_to_pool(&mut self, w: Who, s: Option<usize>) {
        let side = self.side_mut(w);
        let (taken, from) = match s {
            Some(s) => (side.spell_traps[s].take(), Spot::SpellTrap(s)),
            None => (side.field_spell.take(), Spot::Field),
        };
        if let Some(st) = taken {
            self.emit_move(w, st.card, from, Spot::Outside);
        }
    }

    /// Puts a field spell that comes from `from` in the field zone; the one there goes to the graveyard.
    pub(in crate::game) fn place_field_spell(&mut self, w: Who, c: CardId, from: Spot) {
        if let Some(old) = self.remove_field_spell(w, Pile::Graveyard) {
            self.note(LogEntry::Side {
                who: w,
                fate: Fate::Replaced,
                card: old,
            });
        }
        self.side_mut(w).field_spell = Some(FieldSpellTrap {
            card: c,
            face_down: false,
            set_half_turn: self.half_turn,
            equipped_to: None,
            counters: 0,
            waiting: false,
        });
        self.emit_move(w, c, from, Spot::Field);
    }

    /// Takes the field spell off the field.
    pub(in crate::game) fn remove_field_spell(&mut self, w: Who, to: Pile) -> Option<CardId> {
        let c = self.side_mut(w).field_spell.take()?.card;
        self.land(w, c, Spot::Field, to);
        Some(c)
    }

    pub(in crate::game) fn send_equips_to_graveyard(&mut self, w: Who, zone: usize) {
        for s in 0..self.rules.zones {
            let hit =
                matches!(&self.side(w).spell_traps[s], Some(st) if st.equipped_to == Some(zone));
            if hit {
                self.remove_spell_trap(w, s, Pile::Graveyard);
            }
        }
    }

    /// Takes the monster in `zone` off the field: its equips and Effigy materials go to the
    /// graveyard, then it goes to `exit`.
    pub(in crate::game) fn leave_field(
        &mut self,
        w: Who,
        zone: usize,
        exit: Exit,
    ) -> Option<FieldMonster> {
        let m = self.side_mut(w).monsters[zone].take()?;
        self.send_equips_to_graveyard(w, zone);
        for &c in &m.materials {
            // The ones before it are gone: each is the first in turn.
            let from = Spot::Attached { zone, index: 0 };
            self.land(w, c, from, Pile::Graveyard);
        }
        let from = Spot::Monster(zone);
        match exit {
            Exit::To(p) => self.land(w, m.card, from, p),
            Exit::AsMaterial => self.emit_move(w, m.card, from, Spot::Played),
            Exit::ToPool => self.emit_move(w, m.card, from, Spot::Outside),
        }
        Some(m)
    }

    /// Attaches `c` to the monster in `zone` as its last Effigy material; `false` if there is none.
    pub(in crate::game) fn attach(&mut self, w: Who, zone: usize, c: CardId, from: Spot) -> bool {
        let Some(m) = self.side_mut(w).monsters[zone].as_mut() else {
            return false;
        };
        m.materials.push(c);
        let index = m.materials.len() - 1;
        self.emit_move(w, c, from, Spot::Attached { zone, index });
        true
    }

    /// Sends the last Effigy material of the monster in `zone` to the graveyard.
    pub(in crate::game) fn detach(&mut self, w: Who, zone: usize) -> Option<CardId> {
        let m = self.side_mut(w).monsters[zone].as_mut()?;
        let c = m.materials.pop()?;
        let index = m.materials.len();
        self.land(w, c, Spot::Attached { zone, index }, Pile::Graveyard);
        Some(c)
    }
}

/// Draws, the opening hand's mulligan, mills: cards from the deck.
impl Game {
    pub(in crate::game) fn draw(&mut self, w: Who) {
        match self.side(w).deck.len().checked_sub(1) {
            Some(top) => {
                let c = self.move_card(w, Pile::Deck, top, Pile::Hand);
                if w == Who::Player {
                    self.note(LogEntry::About {
                        card: c,
                        note: Note::Drawn,
                    });
                    self.drawn(c);
                }
            }
            None => self.fatigue(w, Shortage::EmptyDeck),
        }
    }

    /// The opening hand has no monster to summon without tribute: back into the deck, shuffled, drawn again (once).
    pub(in crate::game) fn mulligan(&mut self) {
        let playable = |g: &Self| {
            g.board.player.hand.iter().any(|&c| {
                let d = g.card(c);
                d.kind.is_monster() && !d.curse && g.rules.tributes_for(d.level) == 0
            })
        };
        if !self.rules.mulligan || self.board.player.hand.is_empty() || playable(self) {
            return;
        }
        self.note(LogEntry::Mulligan);
        for _ in 0..self.board.player.hand.len() {
            let _ = self.move_card(Who::Player, Pile::Hand, 0, Pile::Deck);
        }
        self.shuffle_deck(Who::Player);
        for _ in 0..self.rules.opening_hand {
            self.draw(Who::Player);
        }
    }

    pub(in crate::game) fn mill(&mut self, w: Who, n: u8) {
        for _ in 0..n {
            if let Some(top) = self.side(w).deck.len().checked_sub(1) {
                let c = self.move_card(w, Pile::Deck, top, Pile::Graveyard);
                self.note(LogEntry::About {
                    card: c,
                    note: Note::Eroded,
                });
                self.opponent_was_milled(w.other());
            }
        }
    }

    /// Where `card` waits for its effect: its zone, or (`None`) the banished cards.
    pub(in crate::game) fn spot_of(
        &self,
        w: Who,
        card: CardId,
        zone: Option<usize>,
    ) -> Option<Spot> {
        let side = self.side(w);
        match zone {
            Some(z) => {
                matches!(&side.monsters[z], Some(m) if m.card == card).then_some(Spot::Monster(z))
            }
            None => side
                .banished
                .iter()
                .rposition(|&c| c == card)
                .map(Spot::Banished),
        }
    }

    /// True if `card` is still face-up in monster zone `zone`.
    pub(in crate::game) fn up_at(&self, w: Who, card: CardId, zone: usize) -> bool {
        self.still_at(w, card, Some(zone)) && !self.face_down(w, zone)
    }

    /// True if `card` is still where its effect waits (`spot_of`).
    pub(in crate::game) fn still_at(&self, w: Who, card: CardId, zone: Option<usize>) -> bool {
        self.spot_of(w, card, zone).is_some()
    }
}
