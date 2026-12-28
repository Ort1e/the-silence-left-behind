//! What is chosen before a run or a fight: a new run, a single fight set up by hand, the powers of a run.

use crate::Session;
use crate::text::{Challenge, Route};
use crate::view::playable;

/// The class and seed rows, of a new run and of a single fight.
pub struct ClassSeedView {
    pub class_label: String,
    /// The classes the save can play: their place in the data, and their name.
    pub classes: Vec<(usize, String)>,
    pub seed_label: String,
    /// As typed.
    pub seed: String,
    /// The seed typed is not a number.
    pub bad_seed: bool,
    pub random: String,
    /// The key that erases a digit.
    pub erase: String,
}

impl ClassSeedView {
    pub fn of(s: &Session) -> ClassSeedView {
        let playable = playable(s);
        let classes = s.content.archetypes.iter().enumerate();
        let classes = classes
            .filter(|(_, a)| playable.iter().any(|p| p.id == a.id))
            .map(|(i, a)| (i, s.voice().archetype(a)));
        ClassSeedView {
            class_label: s.say(Route::Class),
            classes: classes.collect(),
            seed_label: s.say(Route::Seed),
            seed: s.setup.seed.clone(),
            bad_seed: s.setup.seed().is_none(),
            random: s.say(Route::RandomSeed),
            erase: s.say(Route::EraseDigit),
        }
    }
}

pub struct NewRunView {
    pub title: String,
    /// The warning that the saved run is replaced, if there is one.
    pub replaces: Option<String>,
    pub start: String,
}

impl NewRunView {
    pub fn of(s: &Session) -> NewRunView {
        NewRunView {
            title: s.say(Route::NewRun),
            replaces: s.saved_run().map(|_| match s.saved_race() {
                true => s.say(Challenge::ReplacesRecorded),
                false => s.say(Route::ReplacesRun),
            }),
            start: s.say(Route::Start),
        }
    }
}

/// A power of a run, to equip or not.
pub struct InventoryPower {
    pub name: String,
    pub text: String,
    /// The words of its start mark, and whether it has it; `None` when there is no choice to make.
    pub start: Option<(String, bool)>,
}

pub struct InventoryView {
    pub title: String,
    /// How many powers can be equipped, and how many are.
    pub equip: String,
    pub powers: Vec<InventoryPower>,
    pub done: String,
}

impl InventoryView {
    /// `None` without a run.
    pub fn of(s: &Session) -> Option<InventoryView> {
        s.flow.run()?;
        let powers = s.power_choices();
        let max = s.content.rules.energy.loadout.min(powers.len());
        let picked = powers.iter().filter(|p| p.on).count();
        let starting = s.starting_choice();
        let power = |(i, p): (usize, &crate::session::PowerChoice)| {
            let marked = starting == Some(i);
            let words = match marked {
                true => Route::Starts,
                false => Route::StartWith,
            };
            InventoryPower {
                name: s.voice().power_of(&p.id),
                text: p.text(s.voice().language()),
                start: (p.on && picked > 1).then(|| (s.say(words), marked)),
            }
        };
        Some(InventoryView {
            title: s.say(Route::Inventory),
            equip: s.say(Route::Equip { max, picked }),
            powers: powers.iter().enumerate().map(power).collect(),
            done: s.say(Route::InventoryDone),
        })
    }
}
