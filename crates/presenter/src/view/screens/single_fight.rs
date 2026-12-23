//! A single fight set up by hand (dev builds): in English.

use crate::Session;
use duel_core::Lang;

/// A button of the single fight screen, as the detail box says it: title, small line, text.
pub type About = [String; 3];

pub struct SingleFightView {
    pub enemies: Vec<About>,
    /// The most powers a fight takes.
    pub max_powers: usize,
    pub powers: Vec<About>,
    /// The reward cards that can be added to the starter.
    pub cards: Vec<About>,
}

impl SingleFightView {
    pub fn of(s: &Session) -> SingleFightView {
        let content = &s.content;
        let enemies = content.enemies.iter().map(|e| {
            let name = content.enemy_name(Lang::En, e).to_owned();
            [name, format!("{} LP", e.life_points), String::new()]
        });
        let cards = s.setup.rewards.iter();
        let cards = cards.map(|(r, _)| [r.name.clone(), r.line.clone(), r.text.clone()]);
        SingleFightView {
            enemies: enemies.collect(),
            max_powers: content.rules.energy.loadout,
            powers: (0..).map_while(|i| power_about(s, i)).collect(),
            cards: cards.collect(),
        }
    }
}

/// The power `i` of the screen's choice: a single fight's, or a run's inventory.
pub fn power_about(s: &Session, i: usize) -> Option<About> {
    let p = s.power_choices().get(i)?;
    let kind = if p.basic { "Basic power" } else { "Power" };
    let text = p.text(s.content.language(Lang::En));
    Some([p.name.clone(), kind.to_owned(), text])
}
