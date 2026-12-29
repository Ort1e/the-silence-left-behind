//! The Power tree of the traveler's page: the owned powers, then the shown one's root and branches.

use super::gear::stat_name;
use crate::Session;
use crate::text::Route;
use duel_core::describe::{actions_text, capitalize};
use duel_core::run::{Run, Stat};

/// The root of a power, or one of its branches.
pub struct BranchCard {
    pub title: String,
    pub cost: String,
    pub text: String,
    /// What it waits for, or that it is in use, and whether that is the latter.
    pub state: Option<(String, bool)>,
    /// It can be picked now.
    pub open: bool,
    pub picked: bool,
}

pub struct TreeView {
    /// The run's powers by name, the one shown marked.
    pub tabs: Vec<(String, bool)>,
    /// The root, then the branches: the places of `Session::pick_branch`.
    pub cards: Vec<BranchCard>,
    /// The words of the confirm button, once a place is picked.
    pub choose: Option<String>,
}

impl TreeView {
    pub(super) fn of(s: &Session, run: &Run) -> Option<TreeView> {
        let page = s.pages.tree()?;
        let a = s.content.archetype(&run.archetype)?;
        let owned = |id: &String| a.powers.iter().find(|p| &p.id == id);
        let tabs = run.powers.iter().enumerate().filter_map(|(i, id)| {
            let p = owned(id)?;
            Some((s.voice().power(p), i == page.power))
        });
        let power = owned(run.powers.get(page.power)?)?;
        let chosen = run.branches.get(&power.id).copied();
        let active = run.active_branch(&s.content, &power.id);
        let root = (None, &power.actions, power.cost);
        let branches = power
            .branches
            .iter()
            .map(|b| (Some(b.stat), &b.actions, b.cost));
        let cards = std::iter::once(root).chain(branches).enumerate();
        let cards = cards.map(|(slot, (stat, actions, cost))| BranchCard {
            title: title(s, stat),
            cost: s.say(Route::TreeCost {
                n: cost.unwrap_or(s.content.rules.energy.power_cost),
            }),
            text: capitalize(&actions_text(s.voice().language(), actions)),
            state: state(s, run, stat, (chosen, active)),
            open: s.can_choose(slot),
            picked: page.pick == Some(slot),
        });
        let cards: Vec<BranchCard> = cards.collect();
        let choose = cards.iter().find(|c| c.picked).map(|c| {
            let title = c.title.clone();
            s.say(Route::TreeChoose { title })
        });
        Some(TreeView {
            tabs: tabs.collect(),
            cards,
            choose,
        })
    }
}

fn title(s: &Session, stat: Option<Stat>) -> String {
    match stat {
        None => s.say(Route::TreeRoot),
        Some(stat) => s.say(Route::TreeBranch {
            stat: stat_name(s, stat),
        }),
    }
}

/// `chosen` and `active`: the branch the power has, and the one it plays.
fn state(
    s: &Session,
    run: &Run,
    stat: Option<Stat>,
    (chosen, active): (Option<Stat>, Option<Stat>),
) -> Option<(String, bool)> {
    if stat == active {
        return Some((s.say(Route::TreeActive), true));
    }
    let stat = stat?;
    if run.steps_reached(&s.content, stat) > 0 {
        return None;
    }
    let (at, name) = (run.steps(&s.content).0, stat_name(s, stat));
    let line = match chosen == Some(stat) {
        true => Route::TreeWaiting { at, stat: name },
        false => Route::TreeNeeds { at, stat: name },
    };
    Some((s.say(line), false))
}
