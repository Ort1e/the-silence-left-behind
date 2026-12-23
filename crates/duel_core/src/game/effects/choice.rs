//! The opponent chooses what an effect does (`Action::OpponentChooses`): a person is asked
//! (`Prompt::Choice`), a piloted side picks by a fixed rule.

use crate::card::{Action, CardId};
use crate::game::LogEntry;
use crate::game::{Game, Pile, Resolution, Target, Who};

impl Game {
    /// The options of `w`'s effect that do something, each with the card it takes (the
    /// caster's usual pick), so the question can name it.
    pub(in crate::game) fn choice_options(
        &self,
        w: Who,
        list: &[Action],
    ) -> Vec<(Action, Option<CardId>)> {
        list.iter()
            .filter(|a| !self.wasted(w, a))
            .map(|a| (a.clone(), self.choice_pick(w, a)))
            .collect()
    }

    fn choice_pick(&self, w: Who, a: &Action) -> Option<CardId> {
        let (pile, f) = match a {
            Action::SpecialSummonFromGraveyard(f) => (Pile::Graveyard, f),
            Action::SpecialSummonFromDeck(f) | Action::SearchDeck(f) => (Pile::Deck, f),
            _ => return None,
        };
        let i = self.find(w, pile, f, None)?;
        Some(self.side(w).pile(pile)[i])
    }

    /// What a piloted chooser takes: the burn while its life stays above twice the damage,
    /// else the first other option.
    pub(crate) fn piloted_choice(
        &self,
        chooser: Who,
        options: &[(Action, Option<CardId>)],
    ) -> usize {
        let life = self.side(chooser).life_points;
        let burn = |a: &Action| matches!(a, Action::Burn(_));
        options
            .iter()
            .position(|(a, _)| matches!(a, Action::Burn(n) if life > 2 * n))
            .or_else(|| options.iter().position(|(a, _)| !burn(a)))
            .unwrap_or(0)
    }

    /// `OpponentChooses` reached without a question (a piloted chooser, or one option left).
    pub(in crate::game) fn resolve_opponent_chooses(&mut self, r: &Resolution, list: &[Action]) {
        let w = r.who;
        let options = self.choice_options(w, list);
        if options.is_empty() {
            return;
        }
        let i = match options.len() {
            1 => 0,
            _ => self.piloted_choice(w.other(), &options),
        };
        let (a, pick) = options[i].clone();
        self.resolve_chosen(r, &a, pick);
    }

    /// The chosen option, resolved by the caster (`r.who`) with its pick.
    pub(in crate::game) fn resolve_chosen(
        &mut self,
        r: &Resolution,
        a: &Action,
        pick: Option<CardId>,
    ) {
        self.note(LogEntry::Chose {
            caster: r.who,
            option: Box::new(a.clone()),
            pick,
        });
        let pick = pick.map(Target::Card).or(r.target);
        self.resolve_action(&r.aimed(pick), a);
    }
}
