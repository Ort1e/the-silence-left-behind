//! The clicks of the options screen, and of what is chosen before a run or a single fight.

use super::super::Fight;
use super::{Act, has_fullscreen, when};
use crate::target::{OptionGo, SetupGo};
use presenter::nav::Sheet;
use presenter::{Screen, Settings};

impl Fight {
    pub(super) fn option_action(&self, go: OptionGo) -> Option<Act> {
        let s = &self.session;
        let options = s.nav.has(Sheet::Options);
        let ok = match go {
            OptionGo::Volume(v) | OptionGo::MusicVolume(v) => options && v <= Settings::VOLUME_MAX,
            OptionGo::Fullscreen(_) => options && has_fullscreen(),
            _ => options,
        };
        when(ok, move |f| {
            f.apply_option(go);
            // A choice list picks its value and closes.
            f.session.nav.close(Sheet::OptionsPick);
        })
    }

    /// The setting itself, without its condition: a choice list offers only valid values.
    fn apply_option(&mut self, go: OptionGo) {
        match go {
            OptionGo::Language => self.session.switch_language(),
            OptionGo::Volume(v) => self.session.set_volume(v),
            OptionGo::MusicVolume(v) => self.session.set_music(v),
            OptionGo::Mute => self.toggle_mute(),
            OptionGo::Speed(speed) => self.session.set_speed(speed),
            OptionGo::ShowMirror(on) => self.session.set_show_mirror(on),
            OptionGo::TextSize(size) => self.session.set_text_size(size),
            OptionGo::ReducedMotion(on) => self.session.set_reduced_motion(on),
            OptionGo::Colorblind(on) => self.session.set_colorblind(on),
            OptionGo::Fullscreen(on) => {
                if self.session.settings().fullscreen != on {
                    self.session.toggle_fullscreen();
                }
            }
            OptionGo::Analytics(consent) => self.session.set_analytics(consent),
        }
    }

    pub(super) fn setup_action(&self, go: SetupGo) -> Option<Act> {
        let s = &self.session;
        let on = |x: Screen| s.screen == x;
        let single = on(Screen::Setup);
        match go {
            SetupGo::StartRun => when(self.setting_run() && s.setup.seed().is_some(), |f| {
                f.session.start_run();
            }),
            SetupGo::StartFight => {
                let max = s.content.rules.energy.loadout;
                let powers = (1..=max).contains(&self.powers_on());
                let setup = single && s.setup.seed().is_some();
                let none = setup && s.setup.powers.is_empty();
                let ready = none || powers && (setup || on(Screen::Inventory));
                when(ready, |f| match f.session.screen {
                    Screen::Inventory => f.session.confirm_inventory(),
                    _ => f.session.start_from_setup(),
                })
            }
            SetupGo::RandomSeed => when(self.setting_run() || single, |f| {
                f.session.setup.seed = f.session.draw_seed().to_string();
            }),
            SetupGo::SeedDigit(d) => when(self.seed_open() && d < 10, move |f| f.type_seed(d)),
            SetupGo::SeedErase => when(self.seed_open(), |f| f.erase_seed()),
            SetupGo::Class(i) => {
                let playable = presenter::view::playable(s);
                let class = s.content.archetypes.get(i);
                let can = (self.setting_run() || single)
                    && class.is_some_and(|a| playable.iter().any(|p| p.id == a.id));
                when(can, move |f| {
                    let s = &mut f.session;
                    if let Some(a) = s.content.archetypes.get(i) {
                        s.setup.archetype = a.id.clone();
                        s.setup.load_archetype(&s.content);
                    }
                })
            }
            SetupGo::Level(n) => when(self.setting_run() && n <= s.open_level(), move |f| {
                f.session.pick_level(n);
            }),
            SetupGo::Enemy(i) => when(single && i < s.content.enemies.len(), move |f| {
                let s = &mut f.session;
                if let Some(e) = s.content.enemies.get(i) {
                    s.setup.enemy = e.id.clone();
                }
            }),
            SetupGo::AddCard(i) => when(single && i < s.setup.rewards.len(), move |f| {
                if let Some(r) = f.session.setup.rewards.get_mut(i) {
                    r.1 ^= true;
                }
            }),
            SetupGo::Power(i) => {
                let room = self.powers_on() < s.content.rules.energy.loadout;
                let can = s.power_choices().get(i).is_some_and(|p| p.on || room);
                when(can, move |f| f.session.toggle_power(i))
            }
            SetupGo::StartPower(i) => {
                let can = s.power_choices().get(i).is_some_and(|p| p.on);
                when(can, move |f| f.session.mark_start(i))
            }
        }
    }
}
