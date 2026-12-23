//! The clicks made so far, and what they leave possible.

use super::{Intent, Item, Verb};
use duel_core::{Game, PlayerAction};

/// Starts empty; `pick` takes a source first, then its tributes, materials or target. Built from
/// the legal actions of the moment: make a new one after each action.
#[derive(Debug, Clone)]
pub struct Selection {
    actions: Vec<PlayerAction>,
    intents: Vec<Intent>,
    source: Option<Item>,
    verb: Option<Verb>,
    picks: Vec<Item>,
}

impl Selection {
    pub fn new(g: &Game) -> Selection {
        let actions = g.legal_actions();
        Selection {
            intents: actions.iter().map(|a| Intent::of(g, a)).collect(),
            actions,
            source: None,
            verb: None,
            picks: Vec::new(),
        }
    }

    pub fn source(&self) -> Option<Item> {
        self.source
    }

    pub fn picks(&self) -> &[Item] {
        &self.picks
    }

    /// What can be clicked to start an action.
    pub fn sources(&self) -> Vec<Item> {
        distinct(self.intents.iter().map(|i| i.source))
    }

    /// What the source can do; a front end shows buttons when there are several.
    pub fn verbs(&self) -> Vec<Verb> {
        match self.source {
            Some(_) => distinct(self.left().map(|i| self.intents[i].verb)),
            None => vec![],
        }
    }

    /// What to highlight next: the sources, then the picks that still lead to an action (none
    /// until the verb is chosen).
    pub fn next_picks(&self) -> Vec<Item> {
        if self.source.is_none() {
            return self.sources();
        }
        if self.verbs().len() != 1 {
            return vec![];
        }
        distinct(
            self.left()
                .flat_map(|i| self.intents[i].picks.iter().copied())
                .filter(|p| !self.picks.contains(p)),
        )
    }

    /// Clicks `item`: false if it leads nowhere. A card in a pile answers for the same card as
    /// a target.
    pub fn pick(&mut self, item: Item) -> bool {
        let next = self.next_picks();
        let found = [Some(item), item.card().map(Item::Card)]
            .into_iter()
            .flatten()
            .find(|i| next.contains(i));
        let Some(item) = found else { return false };
        if self.source.is_none() {
            self.source = Some(item);
        } else {
            self.picks.push(item);
        }
        true
    }

    /// Takes back a tribute, material or target.
    pub fn unpick(&mut self, item: Item) {
        let card = item.card().map(Item::Card);
        self.picks.retain(|&p| p != item && Some(p) != card);
    }

    pub fn choose(&mut self, verb: Verb) -> bool {
        let ok = self.verbs().contains(&verb);
        if ok {
            self.verb = Some(verb);
        }
        ok
    }

    pub fn cancel(&mut self) {
        self.source = None;
        self.verb = None;
        self.picks.clear();
    }

    /// Index in `legal_actions()` of the only action left, once a source is picked: play it.
    pub fn complete(&self) -> Option<usize> {
        self.source?;
        let first = self.left().next()?;
        self.left()
            .all(|i| self.actions[i] == self.actions[first])
            .then_some(first)
    }

    /// A summon with tributes or materials picked: the last pick doesn't play it, "Confirm" does,
    /// so a wrong click can still be taken back.
    pub fn holds_back(&self) -> bool {
        !self.picks.is_empty()
            && self
                .left()
                .next()
                .is_some_and(|i| matches!(self.intents[i].verb, Verb::Summon | Verb::SummonDefense))
    }

    /// The action "Confirm" plays: the one that takes exactly these picks, or the held-back summon.
    pub fn confirmable(&self) -> Option<usize> {
        self.can_confirm()
            .or_else(|| self.complete().filter(|_| self.holds_back()))
    }

    /// How many picks the source takes; `None` if that depends on them.
    pub fn needed(&self) -> Option<usize> {
        self.source?;
        let mut sizes = self.left().map(|i| self.intents[i].picks.len());
        let first = sizes.next()?;
        sizes.all(|n| n == first).then_some(first)
    }

    /// The tributes or materials a summon takes when there is no choice: the same picks in every
    /// action left, before any is clicked. Empty otherwise.
    pub fn forced_picks(&self) -> Vec<Item> {
        let summon = |v: Verb| matches!(v, Verb::Summon | Verb::SummonDefense | Verb::Set);
        if self.source.is_none() || !self.picks.is_empty() {
            return vec![];
        }
        let mut left = self.left().map(|i| &self.intents[i]);
        let Some(first) = left.next().filter(|i| summon(i.verb)) else {
            return vec![];
        };
        let same_set =
            |a: &[Item], b: &[Item]| a.len() == b.len() && a.iter().all(|x| b.contains(x));
        let same = left.all(|i| summon(i.verb) && same_set(&i.picks, &first.picks));
        if same { first.picks.clone() } else { vec![] }
    }

    /// Index of the action that takes exactly these picks, when more could follow: "Confirm".
    pub fn can_confirm(&self) -> Option<usize> {
        if self.source.is_none() || self.complete().is_some() || self.verbs().len() != 1 {
            return None;
        }
        self.left()
            .find(|&i| self.intents[i].picks.len() == self.picks.len())
    }

    /// The actions that agree with the clicks so far.
    fn left(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.intents.len()).filter(|&i| {
            let it = &self.intents[i];
            self.source.is_none_or(|s| s == it.source)
                && self.verb.is_none_or(|v| v == it.verb)
                && self.picks.iter().all(|p| it.picks.contains(p))
        })
    }
}

fn distinct<T: PartialEq>(items: impl Iterator<Item = T>) -> Vec<T> {
    let mut out = Vec::new();
    for i in items {
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}
