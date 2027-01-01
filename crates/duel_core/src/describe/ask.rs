//! What the fight asks the player: the open window and the open prompt, in words.

use crate::card::{Action, CardId, Cost};
use crate::game::{Game, Prompt, Window};
use crate::lang::phrases::{PromptPhrase, WindowPhrase};
use crate::{Content, Lang};

impl Game {
    /// The open window ("Enemy's Toothbearer attacks Sexton").
    pub fn window_text(&self, c: &Content, lang: Lang) -> Option<String> {
        let name = |card: CardId| c.card_name(lang, card).to_owned();
        let phrase = match self.queue.window.as_ref()? {
            Window::Attack { attacker, target } => {
                let card = name(self.board.enemy.monsters[*attacker].as_ref()?.card);
                match target {
                    None => WindowPhrase::AttackDirect { card },
                    Some(t) => WindowPhrase::Attack {
                        card,
                        target: name(self.board.player.monsters[*t].as_ref()?.card),
                    },
                }
            }
            Window::MonsterEffect { card, .. } => WindowPhrase::MonsterEffect { card: name(*card) },
            Window::OwnDestroyed { card } => WindowPhrase::OwnDestroyed { card: name(*card) },
            Window::OpponentSpecialSummoned { card, .. } => {
                WindowPhrase::OpponentSpecialSummoned { card: name(*card) }
            }
            Window::OwnLink { card } => WindowPhrase::OwnLink {
                card: self.asking_name(c, lang, *card),
            },
        };
        Some(c.language(lang).say(phrase))
    }

    /// What the open prompt asks.
    pub fn prompt_text(&self, c: &Content, lang: Lang) -> Option<String> {
        let l = c.language(lang);
        let name = |card: CardId| c.card_name(lang, card).to_owned();
        let phrase = match self.queue.prompt.as_ref()? {
            Prompt::Trigger { waiting } => match waiting.as_slice() {
                [only] => {
                    let card = name(only.card);
                    match self.cost_now(lang, only.card, only.trigger) {
                        _ if only.mandatory => PromptPhrase::ChooseTarget { card },
                        None => PromptPhrase::UseEffect { card },
                        Some(cost) => PromptPhrase::UseEffectCost { card, cost },
                    }
                }
                _ => PromptPhrase::NextEffect,
            },
            Prompt::Pick {
                action, resolution, ..
            } => {
                let card = self.asking_name(c, lang, resolution.card);
                match action {
                    Action::SearchDeck(_) => PromptPhrase::PickToHand { card },
                    Action::SendFromDeckToGraveyard(_) => PromptPhrase::PickToGraveyard { card },
                    Action::SpecialSummonFromDeck(_) => PromptPhrase::PickToSummon { card },
                    Action::SetFromDeck(_) => PromptPhrase::PickToSet { card },
                    Action::SetFromDeckOrGraveyard(_) => PromptPhrase::PickFromEitherToSet { card },
                    _ => PromptPhrase::PickAny { card },
                }
            }
            Prompt::DiscardCost { card, count, .. } => PromptPhrase::DiscardForCost {
                card: name(*card),
                n: *count,
            },
            Prompt::Choice { resolution, .. } => PromptPhrase::ChooseOne {
                card: resolution
                    .card
                    .map_or_else(|| l.say(PromptPhrase::SomePower), name),
            },
            Prompt::Cost {
                card, cost, picked, ..
            } => cost_prompt(name(*card), cost, picked.len()),
            Prompt::Recycle {
                action,
                picked,
                resolution,
                ..
            } => {
                let card = self.asking_name(c, lang, resolution.card);
                let max = match action {
                    Action::ShuffleBanishedIntoDeck { max, .. } => *max,
                    _ => 0,
                };
                PromptPhrase::Recycle {
                    card,
                    n: max.saturating_sub(picked.len() as u8),
                }
            }
            Prompt::Redeclare { attack } => {
                let card = self.board.player.monsters[attack.zone]
                    .as_ref()
                    .map(|m| name(m.card))
                    .unwrap_or_else(|| l.say(PromptPhrase::SomePower));
                PromptPhrase::RedeclareAttack { card }
            }
            Prompt::SummonPosition { card, .. } => {
                PromptPhrase::SummonPosition { card: name(*card) }
            }
        };
        Some(l.say(phrase))
    }

    /// Who a prompt speaks for: its card, else the power in use.
    fn asking_name(&self, c: &Content, lang: Lang, card: Option<CardId>) -> String {
        match (card, self.current_power()) {
            (Some(card), _) => c.card_name(lang, card).to_owned(),
            (None, Some(pw)) => c.power_name(lang, pw).to_owned(),
            (None, None) => c.language(lang).say(PromptPhrase::SomePower),
        }
    }

    /// The answers of an open `Prompt::Choice`, in its order ("Take 800 damage", "Briar Pup comes back").
    pub fn choice_labels(&self, c: &Content, lang: Lang) -> Vec<String> {
        let Some(Prompt::Choice { options, .. }) = &self.queue.prompt else {
            return vec![];
        };
        let l = c.language(lang);
        let label = |(a, pick): &(Action, Option<CardId>)| match (a, pick) {
            (Action::Burn(n), _) => l.say(PromptPhrase::TakeDamage { n: *n }),
            (Action::SpecialSummonFromGraveyard(_), Some(card)) => l.say(PromptPhrase::ComesBack {
                card: c.card_name(lang, *card).to_owned(),
            }),
            _ => crate::describe::capitalize(&crate::describe::option_text(l, a)),
        };
        options.iter().map(label).collect()
    }
}

/// What `card`'s cost still asks for, `picked` cards in.
fn cost_prompt(card: String, cost: &Cost, picked: usize) -> PromptPhrase {
    let left = |count: &u8| count.saturating_sub(picked as u8);
    match cost {
        Cost::Banish { count, .. } => PromptPhrase::BanishForCost {
            card,
            n: left(count),
        },
        Cost::ShuffleBanished { count, .. } => PromptPhrase::ShuffleBackForCost {
            card,
            n: left(count),
        },
        Cost::Tribute { count, .. } => PromptPhrase::TributeForCost {
            card,
            n: left(count),
        },
        Cost::BanishField { count, .. } => PromptPhrase::BanishFieldForCost {
            card,
            n: left(count),
        },
        _ => PromptPhrase::UseEffect { card },
    }
}
