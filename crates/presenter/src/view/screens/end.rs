//! The end of a run.

use super::scene::SceneView;
use crate::Icon;
use crate::Session;
use crate::scene::{moments, portrait};
use crate::text::Route;
use duel_core::run::{RunState, Unlock};

/// A card remembered by the run: its name and its line.
pub struct Revealed {
    pub name: String,
    pub flavor: String,
}

/// The traveler this run's end brings.
pub struct Met {
    pub portrait: Icon,
    pub tint: [u8; 3],
    pub title: String,
}

impl Met {
    fn of(s: &Session, doctrine: &str) -> Option<Met> {
        let a = s.content.archetype(doctrine)?;
        let title = s.content.archetype_title(s.lang(), a)?.to_owned();
        let (portrait, tint) = portrait(doctrine);
        Some(Met {
            portrait,
            tint,
            title,
        })
    }
}

pub struct RunOverView {
    pub scene: SceneView,
    pub won: bool,
    pub title: String,
    /// What it means for the run.
    pub line: String,
    pub unlocked: Vec<String>,
    pub met: Option<Met>,
    /// The line over the cards remembered, if there are any.
    pub remembered: Option<String>,
    pub cards: Vec<Revealed>,
    pub to_menu: String,
}

impl RunOverView {
    pub fn of(s: &Session) -> Option<RunOverView> {
        let won = s.flow.run()?.state == RunState::Won;
        let unlocked = s.flow.unlocked().iter().map(|u| match u {
            Unlock::Power(id) => {
                let power = s.voice().power_of(id);
                s.say(Route::PowerUnlocked { power })
            }
            Unlock::Doctrine(id) => {
                let doctrine = s.voice().archetype_of(id);
                s.say(Route::DoctrineUnlocked { doctrine })
            }
        });
        let unlocked = unlocked.collect();
        let met = s.flow.unlocked().iter().find_map(|u| match u {
            Unlock::Doctrine(id) => Met::of(s, id),
            Unlock::Power(_) => None,
        });
        let card = |&c| Revealed {
            name: s.voice().card(c),
            flavor: s.flavor(c).unwrap_or_default(),
        };
        Some(RunOverView {
            scene: SceneView::of(
                s,
                if won {
                    moments::RUN_WON
                } else {
                    moments::RUN_LOST
                },
            ),
            won,
            title: s.say(if won { Route::RunWon } else { Route::RunLost }),
            line: s.say(if won {
                Route::RunWonLine
            } else {
                Route::RunLostLine
            }),
            unlocked,
            met,
            remembered: (!s.flow.revealed().is_empty()).then(|| s.say(Route::Remembered)),
            cards: s.flow.revealed().iter().map(card).collect(),
            to_menu: s.say(Route::ToMenu),
        })
    }
}
