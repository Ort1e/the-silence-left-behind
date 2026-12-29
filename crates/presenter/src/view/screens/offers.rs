//! The cards offered after a fight: the reward, and the upgrades of a boss.

use super::cards::{OfferCard, deck_views};
use super::gear::PieceView;
use super::scene::SceneView;
use crate::scene::moments;
use crate::text::{Challenge, Stop};
use crate::view::CardView;
use crate::{Icon, Session};
use duel_core::run::RunState;

pub struct RewardView {
    pub scene: SceneView,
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
    /// What a beaten elite left.
    pub spoils: Option<Spoils>,
}

/// A beaten elite's piece, or the shards in its place.
pub struct Spoils {
    /// The piece's picture; none for shards.
    pub icon: Option<Icon>,
    pub words: String,
}

impl Spoils {
    fn of(s: &Session) -> Option<Spoils> {
        match s.flow.run()?.gear.spoils.as_ref()? {
            duel_core::run::Spoils::Piece(id) => {
                let piece = PieceView::of(s, s.content.piece(id)?);
                Some(Spoils {
                    icon: Some(piece.icon),
                    words: s.say(Stop::SpoilsPiece { name: piece.name }),
                })
            }
            &duel_core::run::Spoils::Shards(n) => Some(Spoils {
                icon: None,
                words: s.say(Stop::SpoilsShards { n }),
            }),
        }
    }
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
            spoils: Spoils::of(s),
            scene: SceneView::of(s, moments::REWARD),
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
    /// The boss just beaten.
    pub scene: SceneView,
    pub title: String,
    pub line: String,
    pub offer: Vec<OfferCard>,
    /// The main button's words; none while a replay is watched (the card's own tag says it).
    pub take: Option<String>,
}

impl UpgradeView {
    pub fn of(s: &Session) -> Option<UpgradeView> {
        let run = s.flow.run()?;
        let RunState::Upgrade(offer) = &run.state else {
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
        let boss = run.at().and_then(|at| run.map.node(at));
        let boss = boss.map_or("", |n| &n.enemy);
        Some(UpgradeView {
            scene: SceneView::of(s, boss),
            title: s.say(Stop::BossBeaten),
            line: s.say(Stop::UpgradeHint),
            offer: OfferCard::of(s, offer),
            take,
        })
    }
}
