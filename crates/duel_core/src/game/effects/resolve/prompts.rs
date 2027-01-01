//! Actions that ask you first (a deck pick, the banished cards to shuffle back, the enemy's options), and
//! the choices between actions.

use crate::card::ALL;
use crate::card::{Action, CardId};
use crate::game::effects::recycle::distinct;
use crate::game::{Game, Pile, Prompt, Resolution, Target};

/// The question an action asks you before it resolves, with its options.
pub(in crate::game) enum Question {
    /// `Prompt::Pick`: the deck (or pile) card it takes.
    Pick(Vec<CardId>),
    /// `Prompt::Recycle`: the banished cards it shuffles back, one at a time.
    Recycle(Vec<CardId>),
    /// `Prompt::Choice`: the enemy's option you choose.
    Choice(Vec<(Action, Option<CardId>)>),
    /// `Prompt::SummonPosition`: your special summon's battle position; the card waits in its pile.
    SummonPosition {
        card: CardId,
        pile: Pile,
        index: usize,
    },
}

impl Question {
    /// The prompt asking it, for `action` of `resolution` (its actions left: the rest).
    pub(in crate::game) fn prompt(self, action: Action, resolution: Resolution) -> Prompt {
        match self {
            Self::Pick(options) => Prompt::Pick {
                action,
                resolution,
                options,
            },
            Self::Recycle(options) => Prompt::Recycle {
                action,
                picked: Vec::new(),
                resolution,
                options: distinct(options),
            },
            Self::Choice(options) => Prompt::Choice {
                options,
                resolution,
            },
            Self::SummonPosition { card, pile, index } => Prompt::SummonPosition {
                card,
                pile,
                index,
                resolution,
            },
        }
    }
}

impl Game {
    /// What `r`'s action `a` asks you before it resolves: a deck pick of yours with more than one candidate,
    /// banished cards of yours to shuffle back up to a `max`, an enemy option you choose among several, your
    /// special summon's battle position.
    pub(super) fn question(&self, r: &Resolution, a: &Action) -> Option<Question> {
        let w = r.who;
        if !self.piloted(w)
            && self.has_room(w, a)
            && let Some(options) = self.deck_picks(w, a)
            && options.len() > 1
        {
            return Some(Question::Pick(options));
        }
        if let Action::ShuffleBanishedIntoDeck { max, .. } = a
            && *max < ALL
            && !self.piloted(w)
        {
            let options = self.recycle_options(w, a, &[]);
            if !options.is_empty() {
                return Some(Question::Recycle(options));
            }
        }
        if let Action::OpponentChooses(list) = a
            && !self.piloted(w.other())
        {
            let options = self.choice_options(w, list);
            if options.len() > 1 {
                return Some(Question::Choice(options));
            }
        }
        self.summon_position_question(r, a)
    }

    /// Your special summon `a` resolving in `r`: the card it summons and the pile it waits in, when you
    /// choose its battle position. `None` for the other sides' summons and the cards with a fixed position.
    pub(in crate::game) fn summon_position_question(
        &self,
        r: &Resolution,
        a: &Action,
    ) -> Option<Question> {
        let w = r.who;
        if self.piloted(w) || self.side(w).free_monster_zone().is_none() {
            return None;
        }
        let found = match a {
            Action::SpecialSummonFromDeck(f) => self
                .find(w, Pile::Deck, f, Target::card(r.target))
                .map(|i| (self.side(w).pile(Pile::Deck)[i], Pile::Deck, i)),
            Action::SpecialSummonFromGraveyard(f) => self
                .find(w, Pile::Graveyard, f, Target::card(r.target))
                .map(|i| (self.side(w).pile(Pile::Graveyard)[i], Pile::Graveyard, i)),
            // `SpecialSummonSelf` summons in attack position: asked mid-resolution (a drawn curse),
            // the question would hold the effect that drew it.
            _ => None,
        }?;
        let (card, pile, index) = found;
        self.position_chosen(w, card)
            .then_some(Question::SummonPosition { card, pile, index })
    }

    /// `OneOf`: the first action aimed at `r.target`, else the first with something to aim at.
    pub(super) fn resolve_one_of(&mut self, r: &Resolution, list: &[Action]) {
        let (w, pick) = (r.who, r.target);
        let sub = list
            .iter()
            .find(|x| pick.is_some_and(|p| self.targets(w, x).is_some_and(|t| t.contains(&p))))
            .or_else(|| {
                list.iter()
                    .find(|x| self.targets(w, x).is_none_or(|t| !t.is_empty()))
            })
            .cloned();
        if let Some(sub) = sub {
            self.resolve_action(r, &sub);
        }
    }
}
