//! The clicks of a run: its map and its stops.

use super::super::Fight;
use super::{Act, when};
use crate::target::RunGo;
use presenter::Screen;
use presenter::nav::Sheet;
use presenter::view::ScreenView;

impl Fight {
    pub(super) fn run_action(&self, go: RunGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let run = ScreenView::of(s);
        match go {
            RunGo::Node(n) => when(on(Screen::Map) && run.nodes.contains(&n), move |f| {
                f.session.pick_node(n);
            }),
            RunGo::Reward(i) => {
                let room = s.flow.picked().contains(&i) || s.flow.picked().len() < s.reward_picks();
                let offered = on(Screen::Reward) && !self.nav.has(Sheet::Deck) && i < run.offered;
                when(offered && room, move |f| f.session.toggle_reward(i))
            }
            RunGo::Upgrade(i) => when(on(Screen::Upgrade) && i < run.offered, move |f| {
                f.session.flow.pick_upgrade(i);
            }),
            RunGo::Take if on(Screen::Upgrade) => {
                when(!s.flow.picked().is_empty(), |f| f.session.take_upgrade())
            }
            RunGo::Take => when(on(Screen::Reward) && !self.nav.has(Sheet::Deck), |f| {
                f.session.take_rewards();
            }),
            RunGo::Inventory => when(on(Screen::Map) && !self.broken(), |f| {
                f.session.open_inventory();
            }),
            RunGo::ChangePowers => when(s.can_change_powers() && !self.broken(), |f| {
                f.session.change_powers();
            }),
            RunGo::EventChoice(i) => {
                let open = run.event_choices.get(i) == Some(&true);
                when(open, move |f| f.choose_event(i))
            }
            RunGo::Rest => when(run.resting, |f| {
                f.session.rest();
            }),
            RunGo::Prepare => when(run.can_swap, |f| f.session.prepare()),
            RunGo::PickCard(id) => when(s.card_offers(id), move |f| f.session.pick_card(id)),
            RunGo::TakeCard => when(
                s.flow.card_pick().is_some_and(|id| s.card_offers(id)),
                |f| {
                    f.session.take_card();
                },
            ),
            RunGo::TakeRelic => when(on(Screen::Chest) && run.chest_full, |f| {
                f.session.take_chest_relic()
            }),
            RunGo::SkipRelic => when(on(Screen::Chest) && run.chest_full, |f| {
                f.session.leave_chest()
            }),
            RunGo::Shelf(i) => {
                let shelves = on(Screen::Shop) && !s.flow.removing() && i < run.offered;
                when(shelves, move |f| f.session.pick_shelf(i))
            }
            RunGo::Buy => when(on(Screen::Shop) && s.can_buy(), |f| f.session.buy()),
            RunGo::RemoveForShards => when(on(Screen::Shop) && s.can_open_removal(), |f| {
                f.session.open_removal();
            }),
            RunGo::LeaveShop => when(on(Screen::Shop) && !s.flow.removing(), |f| {
                f.session.leave_shop();
            }),
            RunGo::Leave => {
                let over =
                    on(Screen::Chest) || run.rest_over || on(Screen::Event) && run.event_over;
                when(over, |f| match f.session.screen {
                    Screen::Chest => f.session.leave_chest(),
                    Screen::Event => f.session.leave_event(),
                    _ => f.session.leave_rest(),
                })
            }
            RunGo::Continue => {
                let ended = on(Screen::Fight)
                    && s.flow.run().is_some()
                    && self.over()
                    && !self.playback.playing();
                when(ended, |f| f.session.continue_run())
            }
            RunGo::ContinueRun => when(on(Screen::Menu) && s.saved_run().is_some(), |f| {
                f.session.resume();
            }),
        }
    }
}
