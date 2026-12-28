//! One side of the mirror: its cards, taken from one place and put in another.

use crate::game::Spot;
use crate::tests::*;

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Monster {
    pub(super) card: CardId,
    pub(super) face_down: bool,
    pub(super) materials: Vec<CardId>,
    pub(super) atk: i32,
    pub(super) def: i32,
    pub(super) held: bool,
    pub(super) negated: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct SpellTrap {
    pub(super) card: CardId,
    pub(super) face_down: bool,
    pub(super) equipped_to: Option<usize>,
    pub(super) counters: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct MirrorSide {
    /// Sorted: the order of a deck is hidden.
    pub(super) deck: Vec<CardId>,
    pub(super) hand: Vec<CardId>,
    pub(super) graveyard: Vec<CardId>,
    pub(super) banished: Vec<CardId>,
    pub(super) extra: Vec<CardId>,
    pub(super) monsters: Vec<Option<Monster>>,
    pub(super) spell_traps: Vec<Option<SpellTrap>>,
    pub(super) field_spell: Option<SpellTrap>,
    pub(super) played: Vec<CardId>,
    pub(super) life: i32,
    pub(super) fatigue: u32,
}

impl MirrorSide {
    pub(super) fn of(g: &Game, w: Who) -> MirrorSide {
        let s = g.side(w);
        let mut deck = s.deck.clone();
        deck.sort_unstable();
        let monster = |(z, m): (usize, &Option<FieldMonster>)| {
            m.as_ref().map(|m| Monster {
                card: m.card,
                face_down: m.face_down,
                materials: m.materials.clone(),
                // Hidden while face-down.
                atk: if m.face_down {
                    g.card(m.card).atk
                } else {
                    g.atk(w, z)
                },
                def: if m.face_down {
                    g.card(m.card).def
                } else {
                    g.def(w, z)
                },
                held: !m.face_down && (m.cannot_attack || m.cannot_attack_next > 0),
                negated: m.negated,
            })
        };
        let spell_trap = |st: &Option<FieldSpellTrap>| {
            st.as_ref().map(|st| SpellTrap {
                card: st.card,
                face_down: st.face_down,
                equipped_to: st.equipped_to,
                counters: st.counters,
            })
        };
        MirrorSide {
            deck,
            hand: s.hand.clone(),
            graveyard: s.graveyard.clone(),
            banished: s.banished.clone(),
            extra: s.vestiges.clone(),
            monsters: s.monsters.iter().enumerate().map(monster).collect(),
            spell_traps: s.spell_traps.iter().map(spell_trap).collect(),
            field_spell: spell_trap(&s.field_spell),
            played: vec![],
            life: s.life_points,
            fatigue: s.fatigue,
        }
    }

    pub(super) fn take(&mut self, spot: Spot, card: CardId) {
        let taken = match spot {
            Spot::Deck => {
                let i = self.deck.iter().position(|&c| c == card);
                self.deck.remove(i.expect("the card is in the deck"))
            }
            Spot::Played => {
                let i = self.played.iter().position(|&c| c == card);
                self.played.remove(i.expect("the card is being played"))
            }
            Spot::Hand(i) => self.hand.remove(i),
            Spot::Graveyard(i) => self.graveyard.remove(i),
            Spot::Banished(i) => self.banished.remove(i),
            Spot::Extra(i) => self.extra.remove(i),
            Spot::Monster(z) => {
                let m = self.monsters[z].take().expect("a monster");
                assert!(m.materials.is_empty(), "materials leave first");
                m.card
            }
            Spot::SpellTrap(z) => self.spell_traps[z].take().expect("a spell or trap").card,
            Spot::Field => self.field_spell.take().expect("a field spell").card,
            Spot::Attached { zone, index } => {
                let m = self.monsters[zone].as_mut().expect("an Effigy monster");
                m.materials.remove(index)
            }
            Spot::Outside => card,
        };
        assert_eq!(taken, card, "taken from {spot:?}");
    }

    pub(super) fn put(&mut self, spot: Spot, card: CardId, face_down: bool, printed: (i32, i32)) {
        let push = |pile: &mut Vec<CardId>, i: usize| {
            assert_eq!(pile.len(), i, "put at {spot:?}");
            pile.push(card);
        };
        match spot {
            Spot::Deck => {
                self.deck.push(card);
                self.deck.sort_unstable();
            }
            Spot::Played => self.played.push(card),
            Spot::Hand(i) => push(&mut self.hand, i),
            Spot::Graveyard(i) => push(&mut self.graveyard, i),
            Spot::Banished(i) => push(&mut self.banished, i),
            Spot::Extra(i) => push(&mut self.extra, i),
            Spot::Monster(z) => {
                let before = self.monsters[z].replace(Monster {
                    card,
                    face_down,
                    materials: vec![],
                    atk: printed.0,
                    def: printed.1,
                    held: false,
                    negated: false,
                });
                assert_eq!(before, None, "put at {spot:?}");
            }
            Spot::SpellTrap(_) | Spot::Field => {
                let slot = match spot {
                    Spot::SpellTrap(z) => &mut self.spell_traps[z],
                    _ => &mut self.field_spell,
                };
                let before = slot.replace(SpellTrap {
                    card,
                    face_down,
                    equipped_to: None,
                    counters: 0,
                });
                assert_eq!(before, None, "put at {spot:?}");
            }
            Spot::Attached { zone, index } => {
                let m = self.monsters[zone].as_mut().expect("an Effigy monster");
                push(&mut m.materials, index);
            }
            Spot::Outside => {}
        }
    }
}
