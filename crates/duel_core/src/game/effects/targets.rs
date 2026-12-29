//! What an effect can be used on: options, targets, deck picks, room on the field.

use crate::card::{Action, CardId, Cost, Effect, Filter, Kind, Trigger, Zones};
use crate::game::{Game, Target, Who};

impl Game {
    /// The ways an activated effect (spell, monster effect, power) can be used now: one entry per
    /// target, `[None]` if it targets nothing, empty if it can't be used (a deck pick with no match).
    /// `source`: the card whose effect it is (a cost can take from the monster itself).
    pub(in crate::game) fn activation_options(
        &self,
        w: Who,
        actions: &[&Action],
        cost: Option<&Cost>,
        source: Option<CardId>,
    ) -> Vec<Option<Target>> {
        if cost.is_some_and(|c| !self.cost_payable(w, c, source))
            || actions.iter().any(|a| {
                !self.has_room(w, a)
                    || self.deck_picks(w, a).is_some_and(|m| m.is_empty())
                    // A wipe picks nothing: it needs a card to destroy.
                    || matches!(a, Action::DestroyAll { zones } if self.zones_held(w.other(), *zones).is_empty())
                    // So does a recycle that draws nothing: a banished card to take back.
                    || matches!(a, Action::ShuffleBanishedIntoDeck { draw: 0, .. } if self.recycle_options(w, a, &[]).is_empty())
            })
        {
            return vec![];
        }
        for a in actions {
            if let Some(t) = self.targets(w, a) {
                return t.into_iter().map(Some).collect();
            }
        }
        vec![None]
    }

    pub(in crate::game) fn matching(&self, cards: &[CardId], f: &Filter) -> Vec<CardId> {
        let mut out: Vec<CardId> = Vec::new();
        for &c in cards {
            if f.matches(self.card(c)) && !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    /// What `c`'s `t` effects would do now: not those whose life condition isn't met, nor a conditional one
    /// with nothing to aim at.
    pub(in crate::game) fn live_actions(&self, w: Who, c: CardId, t: Trigger) -> Vec<&Action> {
        let effects = self.card(c).effects.iter().filter(|e| e.trigger == t);
        effects
            .filter(|e| self.life_allows(w, e))
            .filter(|e| {
                e.if_life_at_most.is_none()
                    || self.targets(w, &e.action).is_none_or(|x| !x.is_empty())
            })
            .map(|e| &e.action)
            .collect()
    }

    /// True if `e` has no life condition, or `w`'s life meets it.
    pub(in crate::game) fn life_allows(&self, w: Who, e: &Effect) -> bool {
        e.if_life_at_most
            .is_none_or(|n| self.side(w).life_points <= n)
    }

    /// The ways a trigger effect of `c` can be activated now (one entry per target, `[None]` if
    /// it targets nothing, empty if it can't be used).
    pub(in crate::game) fn trigger_options(
        &self,
        w: Who,
        c: CardId,
        t: Trigger,
    ) -> Vec<Option<Target>> {
        let actions = self.live_actions(w, c, t);
        self.activation_options(w, &actions, self.effect_cost(c, t), Some(c))
    }

    /// The filter of an action that takes a card from the deck. Those cards are picked when the
    /// effect resolves, not when it is activated (they aren't targets).
    pub(in crate::game) fn deck_pick_filter(a: &Action) -> Option<&Filter> {
        match a {
            Action::SpecialSummonFromDeck(f)
            | Action::SearchDeck(f)
            | Action::SendFromDeckToGraveyard(f)
            | Action::SetFromDeck(f)
            | Action::SetFromDeckOrGraveyard(f)
            | Action::PickBanishedToHand(f)
            | Action::BanishFromDeck(f)
            | Action::BanishFromOwnGraveyard(f) => Some(f),
            _ => None,
        }
    }

    /// The cards a deck-pick action can take now (distinct ids); `None` for other actions.
    pub(in crate::game) fn deck_picks(&self, w: Who, a: &Action) -> Option<Vec<CardId>> {
        if self.piloted(w) && matches!(a, Action::BanishFromDeck(_)) {
            // It has no deck: it banishes from its pool.
            return None;
        }
        let s = self.side(w);
        let pile = match a {
            Action::BanishFromOwnGraveyard(_) => s.graveyard.clone(),
            Action::PickBanishedToHand(_) => s.banished.clone(),
            Action::SetFromDeckOrGraveyard(_) => [&s.graveyard[..], &s.deck[..]].concat(),
            _ => s.deck.clone(),
        };
        Self::deck_pick_filter(a).map(|f| self.matching(&pile, f))
    }

    /// What a targeted action can pick when it is activated; `None` if it targets nothing
    /// (deck picks are made at resolution, see `deck_picks`).
    pub(in crate::game) fn targets(&self, w: Who, a: &Action) -> Option<Vec<Target>> {
        let s = self.side(w);
        let cards = |pile: &[CardId], f: &Filter| -> Vec<Target> {
            self.matching(pile, f)
                .into_iter()
                .map(Target::Card)
                .collect()
        };
        Some(match a {
            Action::SpecialSummonFromGraveyard(f) => cards(&s.graveyard, f),
            Action::AddBanishedToHand(f) | Action::AttachBanished(f) => cards(&s.banished, f),
            Action::DestroyCards { zones, .. }
            | Action::BanishCards { zones }
            | Action::ReturnToHand { zones } => {
                if w == Who::Enemy {
                    return None;
                }
                self.enemy_targets(*zones)
            }
            Action::FlipFaceDown => self.flip_targets(w),
            Action::OneOf(list) => list
                .iter()
                .filter_map(|a| self.targets(w, a))
                .flatten()
                .collect(),
            Action::CortegeSummonFromGraveyard
            | Action::CortegeSummonFewer
            | Action::CortegeSummonBanished => {
                let mut out: Vec<Target> = Vec::new();
                for &c in &self.board.player.vestiges {
                    let t = Target::Card(c);
                    if self.card(c).kind == Kind::Cortege
                        && !out.contains(&t)
                        && self.graveyard_cortege_materials(c, a).is_some()
                    {
                        out.push(t);
                    }
                }
                out
            }
            _ => return None,
        })
    }

    /// The monsters `FlipFaceDown` can turn, the opponent's first.
    fn flip_targets(&self, w: Who) -> Vec<Target> {
        let zones = |side: Who, target: fn(usize) -> Target| {
            let zones = 0..self.rules.zones;
            zones
                .filter(move |&z| self.can_flip_down(side, z))
                .map(target)
        };
        zones(w.other(), Target::EnemyMonster)
            .chain(zones(w, Target::OwnMonster))
            .collect()
    }

    /// The enemy's cards in `zones`, as targets.
    pub(in crate::game) fn enemy_targets(&self, zones: Zones) -> Vec<Target> {
        let e = &self.board.enemy;
        let mut out = Vec::new();
        if zones != Zones::SpellTrap {
            out.extend(
                (0..self.rules.zones)
                    .filter(|&z| {
                        e.monsters[z]
                            .as_ref()
                            .is_some_and(|m| zones != Zones::FaceDown || m.face_down)
                    })
                    .map(Target::EnemyMonster),
            );
        }
        if matches!(zones, Zones::Any | Zones::SpellTrap | Zones::FaceDown) {
            out.extend(
                (0..self.rules.zones)
                    .filter(|&z| {
                        e.spell_traps[z]
                            .as_ref()
                            .is_some_and(|st| zones != Zones::FaceDown || st.face_down)
                    })
                    .map(Target::EnemySpellTrap),
            );
        }
        if matches!(zones, Zones::Any | Zones::SpellTrap) && e.field_spell.is_some() {
            out.push(Target::EnemyField);
        }
        out
    }

    /// The action needs a free zone and there is one.
    pub(in crate::game) fn has_room(&self, w: Who, a: &Action) -> bool {
        let s = self.side(w);
        match a {
            Action::SpecialSummonFromDeck(_)
            | Action::SpecialSummonFromGraveyard(_)
            | Action::CortegeSummonFromGraveyard
            | Action::CortegeSummonFewer
            | Action::CortegeSummonBanished => s.free_monster_zone().is_some(),
            Action::SetFromDeck(_) | Action::SetFromDeckOrGraveyard(_) => {
                s.free_spell_trap_zone().is_some()
            }
            _ => true,
        }
    }
}
