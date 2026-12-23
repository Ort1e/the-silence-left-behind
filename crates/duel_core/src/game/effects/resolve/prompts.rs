//! Actions that ask you first (a deck pick, the banished cards to shuffle back, the enemy's options), and
//! the choices between actions.

use crate::card::ALL;
use crate::card::{Action, CardId};
use crate::game::effects::recycle::distinct;
use crate::game::{Game, Prompt, Resolution, Who};

/// The question an action asks you before it resolves, with its options.
pub(super) enum Question {
    /// `Prompt::Pick`: the deck (or pile) card it takes.
    Pick(Vec<CardId>),
    /// `Prompt::Recycle`: the banished cards it shuffles back, one at a time.
    Recycle(Vec<CardId>),
    /// `Prompt::Choice`: the enemy's option you choose.
    Choice(Vec<(Action, Option<CardId>)>),
}

impl Question {
    /// The prompt asking it, for `action` of `resolution` (its actions left: the rest).
    pub(super) fn prompt(self, action: Action, resolution: Resolution) -> Prompt {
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
        }
    }
}

impl Game {
    /// What `w`'s action `a` asks you before it resolves: a deck pick of yours with more than one candidate,
    /// banished cards of yours to shuffle back up to a `max`, an enemy option you choose among several.
    pub(super) fn question(&self, w: Who, a: &Action) -> Option<Question> {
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
        None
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
