//! What each screen shows, its words already said: a front end only places them. One file per area;
//! `ScreenView` is what the rules say of the run, for the clicks.

mod bar;
mod cards;
mod challenge;
mod end;
mod guide;
mod map;
mod menu;
mod offers;
mod setup;
mod shop;
mod single_fight;
mod stops;

pub use bar::RunBarView;
pub use cards::{CardAbout, DeckPick, OfferCard, card_view, deck_views};
pub use challenge::{ChallengeOverView, RecordRow, RecordsView, ResetRecordsView, WatchView};
pub use end::{Revealed, RunOverView};
pub use guide::{GuideLine, GuidePage, GuideView};
pub use map::{MapView, NodeAbout, enemy_name, node_about};
pub use menu::{ErrorView, MenuView};
pub use offers::{RewardView, UpgradeView};
pub use setup::{ClassSeedView, InventoryPower, InventoryView, NewRunView};
pub use shop::{ShopItem, ShopView};
pub use single_fight::{About, SingleFightView, power_about};
pub use stops::{ChestView, ChoiceOption, EventStopView, RelicFound, RestView, StopView};

use crate::Session;
use duel_core::run::{EventStep, NodeRef, RestStep, RunState};

/// Where the run stands, as the rules say it: what a click may do there.
#[derive(Debug, Default)]
pub struct ScreenView {
    /// The nodes the run can go to next.
    pub nodes: Vec<NodeRef>,
    /// Cards offered as a reward or an upgrade, or slots on the Reminder's shelves.
    pub offered: usize,
    /// The choices of the event, while one is to be made.
    pub event_choices: usize,
    pub event_over: bool,
    /// The rest site waits for rest or swap.
    pub resting: bool,
    pub rest_over: bool,
    /// The deck has a card a rest site can swap.
    pub can_swap: bool,
    /// A relic is left in the chest.
    pub chest_full: bool,
    /// A fight of the run is on.
    pub run_fight: bool,
    /// The life a run starts each fight with.
    pub start_life: Option<i32>,
}

impl ScreenView {
    pub fn of(s: &Session) -> ScreenView {
        let Some(run) = &s.flow.run() else {
            return ScreenView::default();
        };
        let mut v = ScreenView {
            nodes: run.choices(),
            start_life: Some(run.start_life),
            run_fight: run.state == RunState::Fight,
            ..ScreenView::default()
        };
        match &run.state {
            RunState::Reward(offer) | RunState::Upgrade(offer) => v.offered = offer.len(),
            RunState::Chest(found) => v.chest_full = found.is_some(),
            RunState::Shop(stock) => {
                v.offered = stock.cards.len() + usize::from(stock.relic.is_some());
            }
            RunState::Event(e) => {
                v.event_over = e.step == EventStep::Done;
                if e.step == EventStep::Choose {
                    v.event_choices = run.event(&s.content).map_or(0, |e| e.choices.len());
                }
            }
            RunState::Rest(step) => {
                v.resting = *step == RestStep::Choose;
                v.rest_over = matches!(step, RestStep::Done(_));
                v.can_swap = v.resting && run.swappable(&s.content).into_iter().next().is_some();
            }
            _ => {}
        }
        v
    }
}
