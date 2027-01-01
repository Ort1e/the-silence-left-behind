//! The clicks of a run: its map and its stops.

use super::super::Fight;
use super::{Act, when};
use crate::target::RunGo;
use presenter::Screen;
use presenter::Stat;
use presenter::nav::Sheet;
use presenter::view::ScreenView;

impl Fight {
    pub(super) fn run_action(&self, go: RunGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let run = ScreenView::of(s);
        let branches = on(Screen::Traveler) && s.pages.tree().is_some();
        match go {
            RunGo::Node(n) => when(on(Screen::Map) && run.nodes.contains(&n), move |f| {
                f.session.pick_node(n);
            }),
            RunGo::Reward(_) | RunGo::Upgrade(_) | RunGo::Found(_) | RunGo::Take => {
                self.offer_action(go)
            }
            RunGo::Inventory => when((on(Screen::Map) || branches) && !self.broken(), |f| {
                f.session.open_inventory();
            }),
            RunGo::Traveler
            | RunGo::Stat(_)
            | RunGo::PlacePoint
            | RunGo::Tree
            | RunGo::TreePower(_)
            | RunGo::TreeBranch(_)
            | RunGo::ChooseBranch
            | RunGo::Piece(_)
            | RunGo::ChangeGear => self.traveler_action(go),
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
            RunGo::Shelf(_)
            | RunGo::Buy
            | RunGo::SellGear
            | RunGo::RemoveForShards
            | RunGo::LeaveShop => self.shop_action(go),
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

    /// The offers: the card reward, the boss's upgrade and gear.
    fn offer_action(&self, go: RunGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let run = ScreenView::of(s);
        match go {
            RunGo::Reward(i) => {
                let room = s.flow.picked().contains(&i) || s.flow.picked().len() < s.reward_picks();
                let offered =
                    on(Screen::Reward) && !self.session.nav.has(Sheet::Deck) && i < run.offered;
                when(offered && room, move |f| f.session.toggle_reward(i))
            }
            RunGo::Upgrade(i) => when(on(Screen::Upgrade) && i < run.offered, move |f| {
                f.session.flow.pick_upgrade(i);
            }),
            RunGo::Take if on(Screen::Upgrade) => {
                when(!s.flow.picked().is_empty(), |f| f.session.take_upgrade())
            }
            RunGo::Found(i) => when(on(Screen::Gear) && i < run.offered, move |f| {
                f.session.pick_shelf(i);
            }),
            RunGo::Take if on(Screen::Gear) => when(true, |f| f.session.take_gear()),
            RunGo::Take => when(
                on(Screen::Reward) && !self.session.nav.has(Sheet::Deck),
                |f| {
                    f.session.take_rewards();
                },
            ),
            _ => None,
        }
    }

    /// The Reminder's shelves, bag and buttons.
    fn shop_action(&self, go: RunGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        match go {
            RunGo::Shelf(i) => {
                let shelves =
                    on(Screen::Shop) && !s.flow.removing() && i < ScreenView::of(s).offered;
                when(shelves, move |f| f.session.pick_shelf(i))
            }
            RunGo::SellGear => when(on(Screen::Shop) && s.can_open_bag(), |f| {
                f.session.toggle_bag();
            }),
            RunGo::Buy => when(on(Screen::Shop) && s.can_buy(), |f| f.session.buy()),
            RunGo::RemoveForShards => when(on(Screen::Shop) && s.can_open_removal(), |f| {
                f.session.open_removal();
            }),
            RunGo::LeaveShop => when(on(Screen::Shop) && !s.flow.removing(), |f| {
                f.session.leave_shop();
            }),
            _ => None,
        }
    }

    /// The map's button to the traveler's page, and what is clicked there.
    fn traveler_action(&self, go: RunGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        // Its pages can be turned where it is only read.
        let shown = on(Screen::Traveler) || self.traveler_over();
        match go {
            RunGo::Traveler => when(on(Screen::Map) && !self.broken(), |f| {
                f.session.open_traveler();
            }),
            RunGo::Stat(i) => {
                let stat = *Stat::ALL.get(i)?;
                when(on(Screen::Traveler) && s.can_raise(stat), move |f| {
                    f.session.pick_stat(stat);
                })
            }
            RunGo::PlacePoint => when(on(Screen::Traveler) && s.stat_pick().is_some(), |f| {
                f.session.place_point();
            }),
            RunGo::Tree if on(Screen::Inventory) && !self.traveler_over() => {
                when(s.can_leave_for_tree(), |f| f.session.leave_for_tree())
            }
            RunGo::Tree => when(shown && s.pages.tree().is_none(), |f| {
                f.session.open_tree();
            }),
            RunGo::TreePower(i) => when(shown && s.pages.tree().is_some(), move |f| {
                f.session.show_tree_power(i);
            }),
            RunGo::TreeBranch(i) => when(on(Screen::Traveler) && s.can_choose(i), move |f| {
                f.session.pick_branch(i);
            }),
            RunGo::ChooseBranch => {
                let picked = s.pages.tree().is_some_and(|t| t.pick.is_some());
                when(on(Screen::Traveler) && picked, |f| {
                    f.session.choose_branch();
                })
            }
            RunGo::Piece(i) => {
                let there = on(Screen::Traveler) && s.piece_at(i).is_some();
                when(there, move |f| f.session.pick_piece(i))
            }
            RunGo::ChangeGear => when(on(Screen::Traveler) && s.can_change_gear(), |f| {
                f.session.change_gear();
            }),
            _ => None,
        }
    }
}
