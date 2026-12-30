//! The inventory of a run: the powers owned, which ones are equipped. They stay equipped from
//! fight to fight; they can be changed on the map, or before the first move of a fight.

use super::{PowerChoice, Screen, Session};
use duel_core::RunState;
use duel_core::mirror::{Choice, TrailStep};
use duel_core::run::NodeRef;

/// The owned powers to choose from, and the fight to start once they are set.
pub struct Inventory {
    pub powers: Vec<PowerChoice>,
    /// The id of the power marked to start the fights, kept while it is unpicked.
    pub start: Option<String>,
    /// Set when the powers are changed in a fight not yet played: that fight starts again.
    pub then: Option<NodeRef>,
}

impl Session {
    /// Map, or the branches of the powers: opens the inventory.
    pub fn open_inventory(&mut self) {
        self.close_tree();
        self.show_inventory(None);
    }

    fn show_inventory(&mut self, then: Option<NodeRef>) {
        let Some(run) = self.flow.run() else {
            return;
        };
        let mut powers = PowerChoice::all(&self.content, &run.archetype, &run.equipped);
        powers.retain(|p| run.powers.contains(&p.id));
        let class = self.content.archetype(&run.archetype);
        for choice in &mut powers {
            let Some(stat) = run.active_branch(&self.content, &choice.id) else {
                continue;
            };
            let power = class.and_then(|a| a.powers.iter().find(|p| p.id == choice.id));
            if let Some(b) = power.and_then(|p| p.branch(stat)) {
                choice.actions.clone_from(&b.actions);
                choice.cost = b.cost;
            }
        }
        let start = run.starting_power(&self.content);
        let inventory = Inventory {
            powers,
            start,
            then,
        };
        self.pages.set_inventory(Some(inventory));
        self.error = None;
        self.screen = Screen::Inventory;
    }

    /// Inventory, from the map: can its powers' branches be opened? Not before a fight, which waits.
    pub fn can_leave_for_tree(&self) -> bool {
        self.screen == Screen::Inventory && self.pages.inventory().is_some_and(|i| i.then.is_none())
    }

    /// Inventory: leaves it, on the powers' branches.
    pub fn leave_for_tree(&mut self) {
        if !self.can_leave_for_tree() {
            return;
        }
        self.leave_inventory();
        self.open_traveler();
        self.open_tree();
    }

    /// Inventory: equips the chosen powers, then goes back to the map, or starts the fight.
    pub fn confirm_inventory(&mut self) {
        let (Some(run), Some(inv)) = (self.flow.run_in_progress(), self.pages.inventory()) else {
            return;
        };
        let then = inv.then;
        let on = inv.powers.iter().filter(|p| p.on);
        let ids: Vec<String> = on.map(|p| p.id.clone()).collect();
        let start = PowerChoice::starting(&inv.powers, inv.start.as_deref()).map(str::to_owned);
        // Back from a changed fight the run is in `Map` again; nothing changed: nothing traced.
        let changed = run.equipped != ids;
        match run.equip(&self.content, &ids) {
            Ok(()) => {
                // Marked only if it isn't the one the fight would start on anyway.
                let mark =
                    start.filter(|id| run.starting_power(&self.content).as_ref() != Some(id));
                let mark = mark.filter(|id| run.start_on(id).is_ok());
                if changed {
                    self.trace(TrailStep::Do(Choice::Equip(ids)));
                }
                if let Some(id) = mark {
                    self.trace(TrailStep::Do(Choice::StartOn(id)));
                }
                self.pages.set_inventory(None);
                match then {
                    Some(node) => self.enter_fight(node),
                    None => self.screen = Screen::Map,
                }
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Inventory: leaves it. Changes already made stay if they are valid; a fight to change goes on.
    pub fn leave_inventory(&mut self) {
        if self.pages.inventory().is_some_and(|i| i.then.is_some()) {
            self.confirm_inventory();
            if self.screen == Screen::Inventory {
                // Invalid picks: the fight goes on with the powers it had.
                self.error = None;
            }
            return;
        }
        self.confirm_inventory();
        if self.screen == Screen::Inventory {
            self.pages.set_inventory(None);
            self.error = None;
            self.screen = Screen::Map;
        }
    }

    /// Fight: the powers can still be changed, as no move was made.
    pub fn can_change_powers(&self) -> bool {
        let in_run = self.flow.run().is_some_and(|r| r.state == RunState::Fight);
        self.screen == Screen::Fight && in_run && self.bout.unplayed()
    }

    /// Fight: back to the inventory, the run as it was before this fight; confirming starts it again.
    pub fn change_powers(&mut self) {
        if !self.can_change_powers() {
            return;
        }
        let Some((start, node)) = self.bout.take_start() else {
            return;
        };
        self.flow.untrace_node(node);
        self.flow.replace_run(Some(start));
        self.bout.close();
        self.bout.forget_record();
        self.show_inventory(Some(node));
    }

    /// Inventory: the powers to choose from.
    pub fn power_choices(&self) -> &[PowerChoice] {
        match (self.screen, self.pages.inventory()) {
            (Screen::Inventory, Some(i)) => &i.powers,
            (Screen::Setup, _) => &self.setup.powers,
            _ => &[],
        }
    }

    /// Screens with a power choice: the power the fight starts on, by its place in `power_choices`.
    pub fn starting_choice(&self) -> Option<usize> {
        let marked = match (self.screen, self.pages.inventory()) {
            (Screen::Inventory, Some(i)) => i.start.as_deref(),
            _ => self.setup.start.as_deref(),
        };
        let powers = self.power_choices();
        let id = PowerChoice::starting(powers, marked)?;
        powers.iter().position(|p| p.id == id)
    }

    /// Screens with a power choice: marks the picked power `i` to start the fight.
    pub fn mark_start(&mut self, i: usize) {
        let Some(id) = self.power_choices().get(i).filter(|p| p.on) else {
            return;
        };
        let id = id.id.clone();
        match (self.screen, self.pages.inventory_mut()) {
            (Screen::Inventory, Some(inv)) => inv.start = Some(id),
            (Screen::Setup, _) => self.setup.start = Some(id),
            _ => {}
        }
    }

    /// Screens with a power choice: picks or unpicks the power `i`.
    pub fn toggle_power(&mut self, i: usize) {
        let powers = match (self.screen, self.pages.inventory_mut()) {
            (Screen::Inventory, Some(inv)) => &mut inv.powers,
            (Screen::Setup, _) => &mut self.setup.powers,
            _ => return,
        };
        if let Some(p) = powers.get_mut(i) {
            p.on ^= true;
        }
    }
}
