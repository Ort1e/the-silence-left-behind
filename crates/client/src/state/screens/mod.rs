//! The other screens: the fight is frozen meanwhile. What a click there does, one `Session` call, and
//! whether it can be made: `act.rs`, then one file per area.

mod act;
mod nav;
mod over;
mod run;
mod setup;

pub(crate) use act::{Act, when};

use super::Fight;
use crate::target::{ChallengeGo, NavGo, OptionGo, OverGo, Route, RunGo, SetupGo};
use crate::target::{Go, Key};
use presenter::nav::Sheet;
use presenter::{Screen, Session};

/// A page in a browser can't close itself.
pub fn play_quits() -> bool {
    !cfg!(target_arch = "wasm32")
}

/// A browser may refuse it: the option is hidden then.
pub fn has_fullscreen() -> bool {
    #[cfg(target_arch = "wasm32")]
    return crate::screens::options::web::available();
    #[cfg(not(target_arch = "wasm32"))]
    true
}

impl Fight {
    /// The screen to draw over the board, if it isn't the fight.
    pub fn screen(&self) -> Option<Screen> {
        (self.session.screen != Screen::Fight).then_some(self.session.screen)
    }

    /// No fight, no screen: only the error to show.
    pub fn broken(&self) -> bool {
        self.session.screen == Screen::Fight && self.session.bout.game().is_none()
    }

    /// Chosen already: drawn as such.
    pub fn chosen(&self, go: Go) -> bool {
        let s = &self.session;
        match go {
            Go::Run(RunGo::Reward(i)) | Go::Run(RunGo::Upgrade(i)) => s.flow.picked().contains(&i),
            Go::Run(RunGo::PickCard(id)) => s.flow.card_pick() == Some(id),
            Go::Run(RunGo::Shelf(i)) | Go::Run(RunGo::Found(i)) => s.flow.picked().contains(&i),
            Go::Setup(SetupGo::Class(i)) => s
                .content
                .archetypes
                .get(i)
                .is_some_and(|a| a.id == s.setup.archetype),
            Go::Setup(SetupGo::Level(n)) => s.level() == n,
            Go::Setup(SetupGo::Enemy(i)) => s
                .content
                .enemies
                .get(i)
                .is_some_and(|e| e.id == s.setup.enemy),
            Go::Setup(SetupGo::AddCard(i)) => s.setup.rewards.get(i).is_some_and(|(_, on)| *on),
            Go::Setup(SetupGo::Power(i)) => s.power_choices().get(i).is_some_and(|p| p.on),
            Go::Setup(SetupGo::StartPower(i)) => s.starting_choice() == Some(i),
            Go::Route(r) => self.route_chosen(r),
            Go::Set(OptionGo::Volume(v)) => v > 0 && v <= s.settings().volume,
            Go::Set(OptionGo::MusicVolume(v)) => v > 0 && v <= s.settings().music,
            Go::Nav(NavGo::CollectionPage(i)) => {
                s.screen == Screen::Collection && s.pages.collection_page() == i
            }
            Go::Nav(NavGo::BinderPage(i)) => {
                s.screen == Screen::Binder && s.pages.binder_page() == i
            }
            Go::Nav(NavGo::GuideSection(i)) => {
                s.screen == Screen::Guide && s.pages.guide().section == i
            }
            Go::Set(OptionGo::Mute) => self.muted(),
            Go::Set(OptionGo::ShowMirror(on)) => s.shows_mirror() == on,
            Go::Set(OptionGo::Speed(speed)) => s.settings().speed == speed,
            Go::Set(OptionGo::TextSize(size)) => s.settings().text_size == size,
            Go::Set(OptionGo::ReducedMotion(on)) => s.settings().reduced_motion == on,
            Go::Set(OptionGo::Colorblind(on)) => s.settings().colorblind == on,
            Go::Set(OptionGo::Fullscreen(on)) => s.settings().fullscreen == on,
            Go::Set(OptionGo::Analytics(consent)) => s.settings().analytics == consent,
            _ => false,
        }
    }

    /// Keys of the other screens.
    pub(super) fn screen_key(&mut self, k: Key) {
        // Looking at the board: the keys only come back from it.
        if self.nav.has(Sheet::Board) {
            match k {
                Key::Cancel | Key::Enter => self.go(Go::Over(OverGo::Board)),
                Key::Mute => self.toggle_mute(),
                _ => {}
            }
            return self.touched();
        }
        match (k, self.session.screen) {
            (Key::Mute, _) => self.toggle_mute(),
            (Key::Deck, _) => self.go(Go::Over(OverGo::Deck)),
            (Key::Traveler, _) => self.go(Go::Over(OverGo::Traveler)),
            (Key::Log, _) => self.go(Go::Over(OverGo::Log)),
            (
                Key::Older | Key::Newer,
                Screen::Collection
                | Screen::Binder
                | Screen::Notes
                | Screen::Guide
                | Screen::ChallengeRecords
                | Screen::Route,
            ) => {
                self.turn_page(k);
            }
            // Taking nothing is a click: a key too many must not skip the reward.
            (Key::Enter, Screen::Reward | Screen::Upgrade)
                if !self.session.flow.picked().is_empty() =>
            {
                self.go(Go::Run(RunGo::Take));
            }
            (Key::Enter, Screen::Gear) if !self.session.flow.picked().is_empty() => {
                self.go(Go::Run(RunGo::Take));
            }
            (Key::Enter, Screen::Traveler) if self.can(Go::Run(RunGo::ChangeGear)) => {
                self.go(Go::Run(RunGo::ChangeGear))
            }
            (Key::Cancel, Screen::Reward) if self.nav.has(Sheet::Deck) => {
                self.go(Go::Over(OverGo::Deck))
            }
            (Key::Enter, _) if self.can(Go::Run(RunGo::TakeCard)) => {
                self.go(Go::Run(RunGo::TakeCard))
            }
            (Key::Enter, Screen::Shop) if self.can(Go::Run(RunGo::Buy)) => {
                self.go(Go::Run(RunGo::Buy))
            }
            (Key::Enter, Screen::Traveler) if self.can(Go::Run(RunGo::ChooseBranch)) => {
                self.go(Go::Run(RunGo::ChooseBranch))
            }
            (Key::Enter, Screen::Traveler) if self.can(Go::Run(RunGo::PlacePoint)) => {
                self.go(Go::Run(RunGo::PlacePoint))
            }
            (Key::Enter, Screen::Inventory) => self.go(Go::Setup(SetupGo::StartFight)),
            (Key::Cancel, _) if self.can(Go::Nav(NavGo::Back)) => self.go(Go::Nav(NavGo::Back)),
            // Nothing to go back to: the run menu.
            (Key::Cancel, _) if self.can(Go::Over(OverGo::RunMenu)) => {
                self.go(Go::Over(OverGo::RunMenu))
            }
            (Key::Enter, Screen::Notes | Screen::Credits) => self.go(Go::Nav(NavGo::Back)),
            (Key::Enter, Screen::Chest) if self.can(Go::Run(RunGo::TakeRelic)) => {
                self.go(Go::Run(RunGo::TakeRelic))
            }
            (Key::Enter, Screen::Chest | Screen::Rest | Screen::Event) => {
                self.go(Go::Run(RunGo::Leave))
            }
            (Key::Enter, Screen::RunOver) => self.go(Go::Nav(NavGo::Menu)),
            (Key::Enter, Screen::ChallengeOver) => self.go(Go::Nav(NavGo::Back)),
            (Key::Enter, Screen::Menu) if self.can(Go::Run(RunGo::ContinueRun)) => {
                self.go(Go::Run(RunGo::ContinueRun))
            }
            (Key::Enter, Screen::Menu) => self.go(Go::Nav(NavGo::NewRun)),
            (Key::Enter, Screen::NewRun) => self.go(Go::Setup(SetupGo::StartRun)),
            (Key::Enter, Screen::Setup) => self.go(Go::Setup(SetupGo::StartFight)),
            (Key::Digit(n), _) if self.seed_open() => self.type_seed(n),
            (Key::Erase, _) if self.seed_open() => self.erase_seed(),
            _ => return,
        }
        self.touched();
    }

    /// The collection's, the records' page before, or after, if there is one.
    fn turn_page(&mut self, k: Key) {
        let s = &self.session;
        let (page, go): (usize, fn(usize) -> Go) = match s.screen {
            // The notes are one page, scrolled.
            Screen::Notes => return,
            Screen::ChallengeRecords => (s.pages.records_page(), |p| {
                Go::Challenge(ChallengeGo::RecordsPage(p))
            }),
            Screen::Route => {
                let leg = s.mirror.route().map_or(0, |r| r.leg);
                (leg, |i| Go::Route(Route::Biome(i)))
            }
            Screen::Binder => (s.pages.binder_page(), |p| Go::Nav(NavGo::BinderPage(p))),
            _ => (s.pages.collection_page(), |p| {
                Go::Nav(NavGo::CollectionPage(p))
            }),
        };
        let page = match k {
            Key::Older => page.checked_sub(1),
            _ => Some(page + 1),
        };
        if let Some(p) = page {
            self.go(go(p));
        }
    }

    pub fn powers_on(&self) -> usize {
        let powers = self.session.power_choices();
        powers.iter().filter(|p| p.on).count()
    }

    pub fn error(&self) -> Option<&String> {
        let s: &Session = &self.session;
        match s.screen {
            Screen::NewRun | Screen::Setup => s.setup.error.as_ref(),
            _ => s.error.as_ref(),
        }
    }
}
