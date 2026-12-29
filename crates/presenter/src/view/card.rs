//! One card as a front end draws it.

use super::{rarity, rarity_as};
use crate::icon::Icon;
use duel_core::describe::{Hint, hint};
use duel_core::{CardDef, CardId, Game, Kind, Rarity, Who};

/// Frame color family of a card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CardKind {
    Monster,
    Spell,
    Trap,
    /// The Vestiges.
    Extra,
    /// A face-down card the player may not know.
    #[default]
    Hidden,
}

impl CardKind {
    pub fn of(d: &CardDef) -> CardKind {
        match d.kind {
            Kind::Monster => CardKind::Monster,
            Kind::Spell
            | Kind::QuickSpell
            | Kind::ContinuousSpell
            | Kind::FieldSpell
            | Kind::EquipSpell => CardKind::Spell,
            Kind::Trap => CardKind::Trap,
            Kind::Cortege | Kind::Effigy | Kind::Accord | Kind::Amalgam => CardKind::Extra,
        }
    }
}

/// One card as drawn on the board, in the hand or in a pile.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CardView {
    /// `None` for a face-down enemy card: the player may not know what it is.
    pub card: Option<CardId>,
    /// The card's data id (its artwork is named after it); empty for a hidden card.
    pub id: String,
    /// Empty for a hidden card.
    /// How many it stands for, in a list.
    pub copies: usize,
    pub kind: CardKind,
    /// Current stats on the field, printed stats elsewhere; `None` for spells and traps.
    pub atk: Option<i32>,
    pub def: Option<i32>,
    pub attack_position: bool,
    pub face_down: bool,
    pub counters: u32,
    /// What a face-down card tells of itself.
    pub hint: Option<Hint>,
    /// Effigy materials attached.
    pub materials: usize,
    pub cannot_attack: bool,
    /// Its effects are negated for as long as it stays face-up on the field.
    pub negated: bool,
    pub icon: Icon,
    /// The small icon over the corner of `icon`, and the color of `icon` (else its kind's).
    pub mark: Option<Icon>,
    pub tint: Option<[u8; 3]>,
    /// Level stars (main-deck monsters, Accord, Amalgam) or Effigy rank; 0 for the rest.
    pub level: u8,
    pub cortege_rating: u8,
    /// `None` for the enemy's cards and the hidden ones.
    pub rarity: Option<Rarity>,
}

impl CardView {
    pub fn of(g: &Game, c: CardId) -> CardView {
        CardView::of_def(g.card(c), c)
    }

    /// A face-down monster of `who`'s side, with its printed stats. The enemy's hides what it is only if it hid itself
    /// (it burrows): one you saw before it was turned face-down stays readable.
    pub fn turned_down(g: &Game, c: CardId, who: Who, materials: usize) -> CardView {
        let shown = if who == Who::Enemy && g.card(c).burrow.is_some() {
            CardView::hidden(hint(g.card(c)))
        } else {
            CardView::of_side(g, c, who)
        };
        CardView {
            face_down: true,
            attack_position: false,
            materials,
            ..shown
        }
    }

    /// A card of `who`'s side: the enemy's shows no rarity, even a class card it plays.
    pub fn of_side(g: &Game, c: CardId, who: Who) -> CardView {
        CardView {
            rarity: rarity_as(g.card(c), g.card(c).enemy || who == Who::Enemy),
            ..CardView::of(g, c)
        }
    }

    /// A face-down card the player may not know.
    pub fn hidden(hint: Option<Hint>) -> CardView {
        CardView {
            kind: CardKind::Hidden,
            attack_position: true,
            face_down: true,
            hint,
            icon: Icon::Uncertainty,
            ..CardView::default()
        }
    }

    /// A card outside a fight (the reward screen): printed stats.
    pub fn of_def(d: &CardDef, c: CardId) -> CardView {
        let monster = !matches!(CardKind::of(d), CardKind::Spell | CardKind::Trap);
        CardView {
            card: Some(c),
            id: d.id.clone(),
            copies: 1,
            kind: CardKind::of(d),
            atk: monster.then_some(d.atk),
            def: (monster && d.kind != Kind::Cortege).then_some(d.def),
            attack_position: true,
            face_down: false,
            counters: 0,
            hint: None,
            materials: 0,
            cannot_attack: false,
            negated: false,
            icon: Icon::for_card(d),
            mark: d.look.as_ref().and_then(|l| Icon::from_name(&l.mark)),
            tint: d.look.as_ref().and_then(|l| crate::tint::tint(&l.tint)),
            level: if monster { d.level } else { 0 },
            cortege_rating: d.cortege_rating,
            rarity: rarity(d),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::card::Kind;
    use duel_core::test_support::test_content;

    #[test]
    fn card_kind_of_monster() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let def = c.cards.get(card);
        assert_eq!(CardKind::of(def), CardKind::Monster);
    }

    #[test]
    fn card_kind_of_spell() {
        let c = test_content();
        for def in c.cards.cards.iter() {
            if matches!(
                def.kind,
                Kind::Spell
                    | Kind::QuickSpell
                    | Kind::ContinuousSpell
                    | Kind::FieldSpell
                    | Kind::EquipSpell
            ) {
                assert_eq!(CardKind::of(def), CardKind::Spell);
                return;
            }
        }
        panic!("no spell card found in test content");
    }

    #[test]
    fn card_kind_of_trap() {
        let c = test_content();
        for def in c.cards.cards.iter() {
            if def.kind == Kind::Trap {
                assert_eq!(CardKind::of(def), CardKind::Trap);
                return;
            }
        }
        panic!("no trap card found in test content");
    }

    #[test]
    fn hidden_card_has_correct_defaults() {
        let v = CardView::hidden(None);
        assert_eq!(v.kind, CardKind::Hidden);
        assert!(v.attack_position);
        assert!(v.face_down);
        assert_eq!(v.icon, Icon::Uncertainty);
        assert!(v.card.is_none());
        assert!(v.rarity.is_none());
        assert_eq!(v.copies, 0);
    }

    #[test]
    fn hidden_card_with_hint() {
        let v = CardView::hidden(Some(duel_core::describe::Hint::Attacks));
        assert!(v.hint.is_some());
        assert_eq!(v.kind, CardKind::Hidden);
    }

    #[test]
    fn of_def_monster_has_stats() {
        let c = test_content();
        let card = c.cards.id("sexton");
        let def = c.cards.get(card);
        let v = CardView::of_def(def, card);
        assert_eq!(v.card, Some(card));
        assert_eq!(v.id, def.id);
        assert_eq!(v.copies, 1);
        assert_eq!(v.kind, CardKind::Monster);
        assert!(v.atk.is_some());
        assert!(v.def.is_some());
        assert!(v.attack_position);
        assert!(!v.face_down);
        assert_eq!(v.counters, 0);
        assert!(v.hint.is_none());
        assert_eq!(v.materials, 0);
        assert!(!v.cannot_attack);
    }

    #[test]
    fn of_def_spell_has_no_stats() {
        let c = test_content();
        for def in c.cards.cards.iter() {
            if matches!(def.kind, Kind::Spell) {
                let card = c.cards.id(&def.id);
                let v = CardView::of_def(def, card);
                assert_eq!(v.kind, CardKind::Spell);
                assert!(v.atk.is_none());
                assert!(v.def.is_none());
                assert_eq!(v.level, 0);
                return;
            }
        }
        panic!("no spell card found");
    }

    #[test]
    fn of_def_trap_has_no_stats() {
        let c = test_content();
        for def in c.cards.cards.iter() {
            if def.kind == Kind::Trap {
                let card = c.cards.id(&def.id);
                let v = CardView::of_def(def, card);
                assert_eq!(v.kind, CardKind::Trap);
                assert!(v.atk.is_none());
                assert!(v.def.is_none());
                assert_eq!(v.level, 0);
                return;
            }
        }
        panic!("no trap card found");
    }

    #[test]
    fn of_def_cortege_has_atk_but_no_def() {
        let c = test_content();
        for def in c.cards.cards.iter() {
            if def.kind == Kind::Cortege {
                let card = c.cards.id(&def.id);
                let v = CardView::of_def(def, card);
                assert_eq!(v.kind, CardKind::Extra);
                assert!(v.atk.is_some());
                assert!(v.def.is_none(), "Cortege should not have def");
                return;
            }
        }
    }
}
