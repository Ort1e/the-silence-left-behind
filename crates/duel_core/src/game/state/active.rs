//! The effects in force on the field: the one place the continuous, replacement and answer actions are read from.

use crate::card::{CardId, Effect};
use crate::game::{FieldMonster, FieldSpellTrap, Game, Who};

/// Where an effect in force comes from.
#[derive(Clone, Copy)]
pub(in crate::game) enum Source<'a> {
    /// A face-up spell or trap: in a spell/trap zone, or the field spell.
    Spell(&'a FieldSpellTrap),
    /// A face-up monster, with its zone.
    Monster(usize, &'a FieldMonster),
}

impl Source<'_> {
    pub(in crate::game) fn card(self) -> CardId {
        match self {
            Source::Spell(st) => st.card,
            Source::Monster(_, m) => m.card,
        }
    }
}

impl Game {
    /// The effects of `w`'s face-up cards: its spells (spell/trap zones, then the field spell), then its monsters in
    /// zone order.
    pub(in crate::game) fn active_effects(
        &self,
        w: Who,
    ) -> impl Iterator<Item = (Source<'_>, &Effect)> {
        let side = self.side(w);
        let in_force = side.face_up_spells().filter(|st| !st.waiting);
        let spells = in_force.map(Source::Spell);
        let monsters = side.monsters.iter().enumerate();
        let monsters = monsters
            .filter_map(|(z, m)| Some(Source::Monster(z, m.as_ref().filter(|m| m.acts())?)));
        spells
            .chain(monsters)
            .flat_map(|s| self.card(s.card()).effects.iter().map(move |e| (s, e)))
    }

    /// What `f` makes of the effects in force for `w`, in `active_effects` order. Each effect `f` keeps is noted as
    /// applied (for the docs) when the iterator reaches it.
    pub(in crate::game) fn in_force<'a, T>(
        &'a self,
        w: Who,
        mut f: impl FnMut(Source<'a>, &'a Effect) -> Option<T> + 'a,
    ) -> impl Iterator<Item = T> + 'a {
        self.active_effects(w).filter_map(move |(s, e)| {
            let kept = f(s, e)?;
            crate::used::applied(&self.reg, s.card(), &e.action);
            Some(kept)
        })
    }
}
