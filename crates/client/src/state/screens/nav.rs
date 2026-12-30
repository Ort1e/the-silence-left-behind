//! The clicks that go from one screen to another, around a run.

use super::super::Fight;
use super::{Act, play_quits, when};
use crate::target::NavGo;
use presenter::{Screen, view};

impl Fight {
    #[expect(clippy::too_many_lines, reason = "one match per target, one-line arms")]
    pub(super) fn nav_action(&self, go: NavGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        match go {
            NavGo::Controls => when(on(Screen::Options) && !self.broken(), |f| {
                f.session.screen = Screen::Help;
            }),
            NavGo::Guide => {
                let at_hand = on(Screen::Menu) || on(Screen::Options) || on(Screen::Fight);
                let here = at_hand || self.run_menu_at_hand();
                when(here && !self.broken(), |f| f.session.open_guide())
            }
            NavGo::GuideAt(id) => {
                let here = on(Screen::Fight) || self.run_menu_over();
                when(here && !self.broken(), move |f| f.session.open_guide_at(id))
            }
            NavGo::GuideSection(_) | NavGo::ShowMe(_) => self.guide_action(go),
            NavGo::Tutorial => {
                let here = on(Screen::Menu) || on(Screen::Guide);
                when(here, |f| f.play_tutorial())
            }
            NavGo::PlayTutorial => when(s.tutorial_offered(), |f| f.play_tutorial()),
            NavGo::Back => {
                let from_menu = [
                    Screen::NewRun,
                    Screen::TutorialOffer,
                    Screen::ResetProgress,
                    Screen::Setup,
                    Screen::Options,
                    Screen::Collection,
                    Screen::Binder,
                    Screen::Notes,
                    Screen::Credits,
                    Screen::Help,
                    Screen::Guide,
                    Screen::ChallengeOver,
                    Screen::Route,
                    Screen::ChallengeRecords,
                    Screen::ResetChallenge,
                ];
                let back = on(Screen::Inventory)
                    || on(Screen::Traveler)
                    || s.demoing()
                    || from_menu.contains(&s.screen)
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
                let here = on(Screen::Options) && !s.paused();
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
            NavGo::Binder => when(on(Screen::Menu), |f| f.session.open_binder()),
            NavGo::BinderPage(i) => {
                when(on(Screen::Binder) && i < view::binder_pages(s), move |f| {
                    f.session.turn_binder(i);
                })
            }
            NavGo::Entry(_) => None,
            NavGo::Credits => when(on(Screen::Menu), |f| f.session.open_credits()),
            NavGo::Notes => when(on(Screen::Menu), |f| f.session.open_notes(crate::VERSION)),
            NavGo::Quit => when(on(Screen::Menu) && play_quits(), |f| f.quit = true),
        }
    }

    /// Inside the help: its sections, "Show me".
    fn guide_action(&self, go: NavGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        match go {
            NavGo::GuideSection(i) => when(
                on(Screen::Guide) && i < s.content.help.sections.len(),
                move |f| f.session.pages.show_guide_section(i),
            ),
            NavGo::ShowMe(i) => when(on(Screen::Guide) && s.can_show_line(i), move |f| {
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

    /// Back: what it goes back to depends on the screen.
    fn back(&mut self) {
        let s = &mut self.session;
        match s.screen {
            Screen::Fight if s.tutorialing() => s.end_tutorial(),
            Screen::Fight if s.demoing() => s.leave_demo(),
            Screen::TutorialOffer => s.decline_tutorial(),
            Screen::Inventory => s.leave_inventory(),
            Screen::Traveler => s.leave_traveler(),
            Screen::Event | Screen::Rest | Screen::Shop => s.card_back(),
            Screen::Help => s.screen = Screen::Options,
            Screen::ResetProgress => s.keep_progress(),
            Screen::Guide => s.close_guide(),
            Screen::Options => s.close_options(),
            Screen::Notes => s.close_notes(),
            Screen::ChallengeOver => s.close_record(),
            Screen::Route => s.close_route(),
            Screen::ResetChallenge => s.open_records(),
            _ => s.open_menu(),
        }
    }
}
