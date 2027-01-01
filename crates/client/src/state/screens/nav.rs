//! The clicks that go from one screen to another, around a run.

use super::super::{Covering, Fight};
use super::{Act, play_quits, when};
use crate::target::{Go, NavGo, Target};
use presenter::nav::{Overlay, Sheet};
use presenter::{BookLocation, Screen, view};

impl Fight {
    #[expect(clippy::too_many_lines, reason = "one match per target, one-line arms")]
    pub(super) fn nav_action(&self, go: NavGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let over = |x: Sheet| s.nav.has(x);
        match go {
            NavGo::Controls => when(over(Sheet::Options) && !self.broken(), |f| {
                f.session.nav.open(Overlay::Help);
            }),
            NavGo::Guide => {
                let at_hand = on(Screen::Menu) || over(Sheet::Options) || on(Screen::Fight);
                let here = at_hand || self.run_menu_at_hand();
                // From the shelf it is a book to open; anywhere else, a question to answer.
                let shelf = self.cover() == Some(Covering::Screen(Screen::Menu));
                when(here && !self.broken(), move |f| match shelf {
                    true => f.session.take_guide(),
                    false => f.session.open_guide(),
                })
            }
            NavGo::GuideAt(id) => {
                let here = on(Screen::Fight) || self.run_menu_over();
                when(here && !self.broken(), move |f| f.session.open_guide_at(id))
            }
            NavGo::GuideSection(_)
            | NavGo::GuideContents
            | NavGo::GuideCover
            | NavGo::ShowMe(_) => self.guide_action(go),
            NavGo::Tutorial => {
                let here = on(Screen::Menu) || over(Sheet::Guide);
                when(here, |f| f.play_tutorial())
            }
            NavGo::PlayTutorial => when(s.tutorial_offered(), |f| f.play_tutorial()),
            NavGo::Back => {
                let from_menu = [
                    Screen::NewRun,
                    Screen::TutorialOffer,
                    Screen::ResetProgress,
                    Screen::Setup,
                    Screen::Collection,
                    Screen::Binder,
                    Screen::Powers,
                    Screen::Notes,
                    Screen::Credits,
                    Screen::ChallengeOver,
                    Screen::Route,
                    Screen::ChallengeRecords,
                    Screen::ResetChallenge,
                ];
                let back = on(Screen::Inventory)
                    || on(Screen::Traveler)
                    || s.demoing()
                    || from_menu.contains(&s.screen)
                    || over(Sheet::Options)
                    || over(Sheet::Help)
                    || over(Sheet::Guide)
                    || s.flow.card_can_go_back();
                when(back, |f| f.back())
            }
            NavGo::Menu => {
                let here = match s.screen {
                    Screen::Map | Screen::RunOver => true,
                    // A run fight goes on to the end of the run.
                    Screen::Fight => {
                        self.over()
                            && !self.playback.playing()
                            && (s.flow.run().is_none() || self.broken())
                    }
                    _ => false,
                };
                when(here, |f| f.session.open_menu())
            }
            NavGo::NewRun => when(on(Screen::Menu), |f| f.session.open_new_run()),
            NavGo::AskReset => {
                let here = over(Sheet::Options) && !s.paused();
                when(here && s.can_reset(), |f| f.session.ask_reset())
            }
            NavGo::Reset => when(on(Screen::ResetProgress) && s.can_reset(), |f| {
                f.session.reset_progress();
            }),
            NavGo::AnalyticsAccept => when(on(Screen::Menu), |f| {
                f.session.accept_analytics();
            }),
            NavGo::AnalyticsDecline => when(on(Screen::Menu), |f| {
                f.session.decline_analytics();
            }),
            NavGo::Options => {
                let fight = on(Screen::Fight) && !self.broken();
                let here = on(Screen::Menu) || on(Screen::Map) || fight || self.run_menu_over();
                when(here, |f| f.session.open_options())
            }
            NavGo::Collection => when(on(Screen::Menu), |f| f.session.open_collection()),
            NavGo::CollectionPage(i) => when(
                on(Screen::Collection) && i < view::page_count(s),
                move |f| f.session.turn_collection(i),
            ),
            NavGo::CollectionContents => when(on(Screen::Collection), |f| {
                f.session.show_collection_contents();
            }),
            NavGo::CollectionCover => when(on(Screen::Collection), |f| {
                f.session.show_collection_cover();
            }),
            NavGo::Binder => when(on(Screen::Menu), |f| f.session.open_binder()),
            NavGo::BinderPage(i) => {
                when(on(Screen::Binder) && i < view::binder_pages(s), move |f| {
                    f.session.turn_binder(i);
                })
            }
            NavGo::BinderContents => when(on(Screen::Binder), |f| {
                f.session.show_binder_contents();
            }),
            NavGo::BinderCover => when(on(Screen::Binder), |f| {
                f.session.show_binder_cover();
            }),
            NavGo::Powers => when(on(Screen::Menu), |f| f.session.open_powers()),
            NavGo::PowersPage(i) => when(
                on(Screen::Powers) && i < view::powers_page_count(s),
                move |f| f.session.turn_powers(i),
            ),
            NavGo::PowersContents => when(on(Screen::Powers), |f| {
                f.session.show_powers_contents();
            }),
            NavGo::PowersCover => when(on(Screen::Powers), |f| {
                f.session.show_powers_cover();
            }),
            NavGo::StartingPiece(i) => {
                when(on(Screen::Binder) && i < s.content.gear.len(), move |f| {
                    f.session.toggle_starting_piece(i);
                })
            }
            NavGo::Entry(i) => {
                let target = Target::Screen(Go::Nav(NavGo::Entry(i)));
                when(true, move |f| {
                    if f.picking.pinned() == Some(target) {
                        f.picking.pin(None);
                    } else {
                        f.picking.pin(Some(target));
                    }
                })
            }
            NavGo::Credits => when(on(Screen::Menu), |f| f.session.open_credits()),
            NavGo::Notes => when(on(Screen::Menu), |f| f.session.open_notes(crate::VERSION)),
            NavGo::Quit => when(on(Screen::Menu) && play_quits(), |f| f.quit = true),
        }
    }

    /// Inside the help: its sections, "Show me".
    fn guide_action(&self, go: NavGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Sheet| s.nav.has(x);
        match go {
            NavGo::GuideSection(i) => when(
                on(Sheet::Guide) && i < s.content.help.sections.len(),
                move |f| f.session.pages.show_guide(BookLocation::Page(i)),
            ),
            NavGo::GuideContents => when(on(Sheet::Guide), |f| {
                f.session.pages.show_guide(BookLocation::Contents);
            }),
            NavGo::GuideCover => when(on(Sheet::Guide), |f| {
                f.session.pages.show_guide(BookLocation::Cover);
            }),
            NavGo::ShowMe(i) => when(on(Sheet::Guide) && s.can_show_line(i), move |f| {
                f.session.show_guide_line(i);
                f.new_replay();
                f.opened();
            }),
            _ => None,
        }
    }

    /// Starts the tutorial, from the offer, the menu or the help.
    fn play_tutorial(&mut self) {
        self.session.start_tutorial();
        self.new_replay();
        self.opened();
    }

    /// The tutorial's last move is made and the fight won: on to what comes after.
    pub fn tutorial_tick(&mut self) {
        if self.session.tutorial_finished() && self.over() && !self.playback.playing() {
            self.session.end_tutorial();
            self.end_replay();
            self.opened();
        }
    }

    /// Back: the top overlay closes first; then what it goes back to depends on the screen.
    fn back(&mut self) {
        let s = &mut self.session;
        for sheet in [Sheet::Help, Sheet::Guide, Sheet::Options] {
            if s.nav.close(sheet) {
                return;
            }
        }
        match s.screen {
            Screen::Fight if s.tutorialing() => s.end_tutorial(),
            Screen::Fight if s.demoing() => s.leave_demo(),
            Screen::TutorialOffer => s.decline_tutorial(),
            Screen::Inventory => s.leave_inventory(),
            Screen::Traveler => s.leave_traveler(),
            Screen::Event | Screen::Rest | Screen::Shop => s.card_back(),
            Screen::ResetProgress => s.keep_progress(),
            Screen::Notes => s.close_notes(),
            Screen::ChallengeOver => s.close_record(),
            Screen::Route => s.close_route(),
            Screen::ResetChallenge => s.open_records(),
            _ => s.open_menu(),
        }
    }
}
