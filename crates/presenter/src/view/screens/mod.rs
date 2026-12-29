//! What each screen shows, its words already said: a front end only places them. One file per area;
//! `ScreenView` is what the rules say of the run, for the clicks.

mod bar;
mod cards;
mod challenge;
mod effects;
mod end;
mod event;
mod gear;
mod tree;
pub use tree::{BranchCard, TreeView};
mod guide;
mod map;
mod menu;
mod offers;
mod scene;
mod setup;
mod shop;
mod single_fight;
mod stats;
mod stops;

pub use bar::RunBarView;
pub use cards::{CardAbout, DeckPick, OfferCard, card_view, deck_views};
pub use challenge::{ChallengeOverView, RecordRow, RecordsView, ResetRecordsView, WatchView};
pub use effects::{EffectCard, EffectRole, EffectRow};
pub use end::{Met, Revealed, RunOverView};
pub use event::{ChoiceOption, EventStopView, OddsView};
pub use gear::{GearOfferView, PieceView, slot_icon, slot_name};
pub use guide::{GuideLine, GuidePage, GuideView};
pub use map::{MapView, NodeAbout, node_about};
pub use menu::{ErrorView, MenuView};
pub use offers::{RewardView, Spoils, UpgradeView};
pub use scene::SceneView;
pub use setup::{ClassSeedView, InventoryPower, InventoryView, NewRunView, TravelerView};
pub use shop::{ShopItem, ShopView};
pub use single_fight::{About, SingleFightView, power_about};
pub use stats::{PieceSlot, StatCard, StatsView};
pub use stops::{ChestView, RelicFound, RestView, StopView};

use crate::Session;
use duel_core::run::{EventStep, NodeRef, RestStep, RunState};

/// Where the run stands, as the rules say it: what a click may do there.
#[derive(Debug, Default)]
pub struct ScreenView {
    /// The nodes the run can go to next.
    pub nodes: Vec<NodeRef>,
    /// Cards offered as a reward or an upgrade, or slots on the Reminder's shelves.
    pub offered: usize,
    /// The choices of the event, while one is to be made: can each be taken?
    pub event_choices: Vec<bool>,
    pub event_over: bool,
    /// How many rolls the event made.
    pub event_rolls: Vec<bool>,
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
            RunState::Gear(offer) => v.offered = offer.len(),
            RunState::Map => v.offered = run.gear_offered().map_or(0, <[String]>::len),
            RunState::Chest(found) => v.chest_full = found.is_some(),
            RunState::Shop(stock) => {
                v.offered = stock.cards.len()
                    + usize::from(stock.relic.is_some())
                    + usize::from(stock.gear.is_some())
                    + run.gear.bag.len();
            }
            RunState::Event(e) => {
                v.event_over = e.step == EventStep::Done;
                v.event_rolls.clone_from(&e.rolls);
                if e.step == EventStep::Choose {
                    let choices = run.event_choices(&s.content).iter();
                    v.event_choices = choices.map(|x| run.shards_missing(x).is_none()).collect();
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
