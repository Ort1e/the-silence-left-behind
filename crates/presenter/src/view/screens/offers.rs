//! The cards offered after a fight: the reward, and the upgrades of a boss.

use super::cards::{OfferCard, deck_views};
use crate::Session;
use crate::text::{Challenge, Stop};
use crate::view::CardView;
use duel_core::run::RunState;

pub struct RewardView {
    pub title: String,
    /// The line under the title, over the offer.
    pub line: String,
    /// The line under the title, over the deck.
    pub deck_line: String,
    pub offer: Vec<OfferCard>,
    /// The run's deck, shown in place of the offer.
    pub deck: Vec<CardView>,
    /// The main button's words; none while a replay is watched.
    pub take: Option<String>,
}

impl RewardView {
    pub fn of(s: &Session) -> Option<RewardView> {
        let RunState::Reward(offer) = &s.flow.run()?.state else {
            return None;
        };
        let deck = s.run_deck();
        let size: usize = deck.iter().map(|(_, n)| n).sum();
        let nothing = s.mirror.watch_pick_shown() && s.flow.picked().is_empty();
        let line = if nothing {
            s.say(Challenge::BotTakesNothing)
        } else {
            s.say(Stop::TakeUpTo {
                picks: s.reward_picks(),
            })
        };
        Some(RewardView {
            title: s.say(Stop::Victory),
            line,
            deck_line: s.say(Stop::DeckLine { size }),
            offer: OfferCard::of(s, offer),
            deck: deck_views(s, &deck),
            take: (!s.mirror.watching()).then(|| s.say(Stop::take_cards(s.flow.picked().len()))),
        })
    }
}

pub struct UpgradeView {
    pub title: String,
    pub line: String,
    pub offer: Vec<OfferCard>,
    /// The main button's words; none while a replay is watched (the card's own tag says it).
    pub take: Option<String>,
}

impl UpgradeView {
    pub fn of(s: &Session) -> Option<UpgradeView> {
        let RunState::Upgrade(offer) = &s.flow.run()?.state else {
            return None;
        };
        let take = (!s.mirror.watching()).then(|| {
            let picked = s.flow.picked().first().and_then(|&i| offer.get(i));
            match picked {
                Some(&id) => s.say(Stop::Take {
                    name: s.voice().card(id),
                }),
                None => s.say(Stop::PickUpgrade),
            }
        });
        Some(UpgradeView {
            title: s.say(Stop::BossBeaten),
            line: s.say(Stop::UpgradeHint),
            offer: OfferCard::of(s, offer),
            take,
        })
    }
}
