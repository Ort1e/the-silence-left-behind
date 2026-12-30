//! What is chosen before a run or a fight: a new run, a single fight set up by hand, the powers of a run.

use crate::Icon;
use crate::Session;
use crate::scene::portrait;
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

/// One place of the selection screen.
pub struct TravelerView {
    /// The class's place in the data, to choose it; `None` for a closed place.
    pub class: Option<usize>,
    pub portrait: Icon,
    pub tint: [u8; 3],
    /// Empty on a closed place, which tells nothing of the traveler.
    pub title: String,
    pub doctrine: String,
    pub presentation: String,
    pub power: String,
    pub best: String,
    /// How a closed place opens; `None` for an open one, and for one that can't be opened yet.
    pub hint: Option<String>,
}

pub struct NewRunView {
    pub title: String,
    pub travelers: Vec<TravelerView>,
    /// The difficulty level row; none until the chosen traveler has opened one.
    pub levels: Option<LevelsView>,
    /// The warning that the saved run is replaced, if there is one.
    pub replaces: Option<String>,
    pub start: String,
}

impl NewRunView {
    pub fn of(s: &Session) -> NewRunView {
        NewRunView {
            title: s.say(Route::NewRun),
            travelers: travelers(s),
            levels: (s.open_level() > 0).then(|| LevelsView {
                label: s.say(Route::Difficulty),
                open: s.open_level(),
            }),
            replaces: s.saved_run().map(|_| match s.saved_race() {
                true => s.say(Challenge::ReplacesRecorded),
                false => s.say(Route::ReplacesRun),
            }),
            start: s.say(Route::Start),
        }
    }
}

/// The difficulty levels of the chosen traveler: 0 to `open`.
pub struct LevelsView {
    pub label: String,
    pub open: u32,
}

/// Every Doctrine in the order of the class list, open or closed, then the traveler still to come.
fn travelers(s: &Session) -> Vec<TravelerView> {
    let playable = playable(s);
    let (c, lang) = (&s.content, s.lang());
    let mut places: Vec<TravelerView> = c
        .rules
        .doctrines
        .iter()
        .filter_map(|id| c.archetypes.iter().enumerate().find(|(_, a)| a.id == *id))
        .map(|(i, a)| {
            let (portrait, tint) = portrait(&a.id);
            if !playable.iter().any(|p| p.id == a.id) {
                let opens = c.rules.doctrines_after_first_run.contains(&a.id);
                return TravelerView {
                    hint: opens.then(|| s.say(Route::TravelerClosed)),
                    ..TravelerView::closed(portrait)
                };
            }
            let power = a.powers.iter().find(|p| p.basic);
            let power = power.map(|p| s.voice().power(p));
            let best = s.keeper.save.progress.best.get(&a.id);
            let best = best.map(|r| match r.won {
                true => s.say(Route::BestWon),
                false => s.say(Route::BestFloor { floor: r.floors }),
            });
            TravelerView {
                class: Some(i),
                portrait,
                tint,
                title: c.archetype_title(lang, a).unwrap_or_default().to_owned(),
                doctrine: s.voice().archetype(a),
                presentation: c
                    .archetype_presentation(lang, a)
                    .unwrap_or_default()
                    .to_owned(),
                power: power
                    .map_or_else(String::new, |power| s.say(Route::StartingPower { power })),
                best: best.unwrap_or_default(),
                hint: None,
            }
        })
        .collect();
    places.push(TravelerView::closed(portrait("").0));
    places
}

impl TravelerView {
    fn closed(portrait: Icon) -> TravelerView {
        TravelerView {
            class: None,
            portrait,
            tint: [0, 0, 0],
            title: String::new(),
            doctrine: String::new(),
            presentation: String::new(),
            power: String::new(),
            best: String::new(),
            hint: None,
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
    /// The button to the powers' branches; none before a fight, which waits.
    pub branches: Option<String>,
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
                text: match p.cost {
                    Some(n) => s.say(Route::TreeWithCost {
                        text: p.text(s.voice().language()),
                        n,
                    }),
                    None => p.text(s.voice().language()),
                },
                start: (p.on && picked > 1).then(|| (s.say(words), marked)),
            }
        };
        Some(InventoryView {
            title: s.say(Route::Inventory),
            equip: s.say(Route::Equip { max, picked }),
            powers: powers.iter().enumerate().map(power).collect(),
            done: s.say(Route::InventoryDone),
            branches: s.can_leave_for_tree().then(|| s.say(Route::TreeButton)),
        })
    }
}
