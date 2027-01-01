//! Resolving effect actions: `resolve_action` routes each action to its handler.

use crate::card::Action;
use crate::game::{Game, Pile, Resolution, Target};

mod life;
mod monsters;
mod piles;
mod prompts;

impl Game {
    /// Resolves `r.rest` in order. A deck pick of yours with more than one candidate stops
    /// here and opens `Prompt::Pick`, an enemy effect you choose with more than one option
    /// `Prompt::Choice`; answering it goes on with the rest (`prompts.rs`). So does the battle
    /// position of your special summon (`Prompt::SummonPosition`).
    pub(in crate::game) fn resolve_actions(&mut self, mut r: Resolution) {
        let rest = std::mem::take(&mut r.rest);
        let mut i = 0;
        while i < rest.len() {
            let a = rest[i].clone();
            // What waits after this action, for a prompt that stops on it.
            let left = rest[i + 1..].to_vec();
            if let Some(question) = self.question(&r, &a) {
                // An action that stops on a question takes effect through it: noted here, for the docs.
                let reg = &self.reg;
                crate::used::note(
                    "Action",
                    || format!("{a:?}"),
                    || r.card.map(|c| reg.get(c).id.clone()),
                );
                self.queue.prompt = Some(question.prompt(a, r.clone().then(left)));
                return;
            }
            self.resolve_action(&r.clone().then(left), &a);
            i += 1;
        }
    }

    /// Resolves one action of `r`'s effect, aimed at `r.target` (`r.rest` is not looked at). The
    /// handlers are grouped by concern: `piles.rs`, `monsters.rs`, `life.rs`, `prompts.rs`.
    pub(in crate::game) fn resolve_action(&mut self, r: &Resolution, a: &Action) {
        let (w, card, pick, zone) = (r.who, r.card, r.target, r.zone);
        let choice = Target::card(pick);
        let reg = &self.reg;
        crate::used::note(
            "Action",
            || format!("{a:?}"),
            || card.map(|c| reg.get(c).id.clone()),
        );
        // Continuous, replacement and trap actions are read where they apply (`Game::active_effects`).
        if a.is_passive() {
            return;
        }
        if self.piloted(w) && self.resolve_from_pool(w, a) {
            return;
        }
        match a {
            // Piles: deck, graveyard, banished cards, hand.
            Action::Draw(n) => self.draw_for(w, *n),
            Action::SearchDeck(f) => self.search_deck(w, f, choice),
            Action::AddBanishedToHand(f) | Action::PickBanishedToHand(f) => {
                self.add_banished_to_hand(w, f, choice);
            }
            Action::SetFromDeck(f) => self.set_from_deck(w, f, choice),
            Action::SetFromDeckOrGraveyard(f) => self.set_from_deck_or_graveyard(w, f, choice),
            Action::SendFromDeckToGraveyard(f) => self.send_from_deck_to_graveyard(w, f, choice),
            Action::ShuffleBanishedIntoDeck { max, .. } => self.shuffle_banished(w, a, *max),
            Action::BanishFromOpponentGraveyard => self.banish_from_opponent_graveyard(w),
            Action::BanishTopOfDeck(n) => self.banish_top_of_deck(w, *n),
            Action::MillTopOfDeck(n) => self.mill_top_of_deck(w, *n),
            Action::MillSelf(n) => self.mill_self(w, *n, true),
            Action::AmalgamFromGraveyard => self.graveyard_amalgam(w),
            Action::BanishFromDeck(f) => self.banish_from_deck(w, f, choice),
            Action::BanishFromOwnGraveyard(f) => self.banish_from_graveyard(w, f, choice),
            Action::Unearth(n) => self.unearth(w, *n),
            Action::ReturnBanished => self.return_own_banished(w, card),
            Action::Accord => self.pool_accord(w),
            // Monsters: summons, stats, removal.
            Action::SpecialSummonFromDeck(f) => self.summon_from_pile(r, Pile::Deck, f, choice),
            Action::SpecialSummonFromGraveyard(f) => {
                self.summon_from_pile(r, Pile::Graveyard, f, choice);
            }
            Action::CortegeSummonFromGraveyard
            | Action::CortegeSummonFewer
            | Action::CortegeSummonBanished => self.cortege_summon_from_graveyard(choice, a),
            Action::TargetTurnAtk(v) => self.boost_target(w, choice, *v),
            Action::SummonFromPool(f) => self.summon_from_pool(w, f, zone),
            Action::AmalgamSummon => self.pool_amalgam(w),
            Action::SpecialSummonSelf => self.special_summon_self(r, card),
            Action::MustNormalSummon => self.must_normal_summon(w, card),
            Action::AttachBanished(f) => self.attach_banished(w, zone, f, choice),
            Action::SetAtk(v) => self.with_monster_mut(w, zone, |m| m.atk_override = Some(*v)),
            Action::SetDef(v) => self.with_monster_mut(w, zone, |m| m.def_override = Some(*v)),
            Action::BurnOnBattleDestroy(v) => {
                self.with_monster_mut(w, zone, |m| m.burn_on_destroy = *v);
            }
            Action::TurnBoostAtk { filter, amount } => {
                self.side_mut(w).turn_boosts.push((filter.clone(), *amount));
            }
            Action::NextPoolEarly => {
                if self.piloted(w) {
                    self.ai_mut(w).next_pool_early = true;
                }
            }
            Action::DestroyAll { zones } => self.destroy_all(w, *zones),
            Action::DestroyCards { zones, count } => self.destroy_cards(w, pick, *zones, *count),
            Action::BanishCards { zones } => self.banish_cards(w, pick, *zones),
            Action::ReturnToHand { zones } => self.return_cards(w, pick, *zones),
            Action::FlipFaceDown => self.flip_face_down(w, pick),
            Action::DestroySelf => self.destroy_self(w, zone),
            Action::CannotAttackNextTurn => self.hold_strongest(w.other()),
            Action::HalveAttackerAtk => self.halve_attacker(w, pick),
            Action::ReturnAttackerOrHalve(max) => self.return_attacker_or_halve(w, pick, *max),
            Action::HalveOpponentAtk => self.halve_opponent_atk(w),
            // Life.
            Action::Burn(v) => self.damage(w.other(), *v),
            Action::BurnIfOpponentNoMonsters(v) => self.burn_if_no_monsters(w, *v),
            Action::BurnHalfDestroyedAtk => self.damage(w.other(), self.last_destroyed_atk / 2),
            Action::GainLife(v) => self.gain_life(w, *v),
            // Choices between actions.
            Action::OneOf(list) => self.resolve_one_of(r, list),
            Action::OpponentChooses(list) => self.resolve_opponent_chooses(r, list),
            _ => unreachable!("passive actions return above"),
        }
    }
}
