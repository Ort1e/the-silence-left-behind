//! Drags: a held card let go over something. Nothing is played before the drop.

use super::play::Step;
use super::{DRAG_START, Drag, Fight};
use crate::target::{Pile, Row, Target};
use presenter::Who;
use presenter::Zone;
use presenter::{Item, Verb};

impl Fight {
    /// The button is down and the pointer moves. Not a drag yet.
    pub fn drag_start(&mut self, from: Target) {
        if self.frozen() || self.session.mirror.watching() {
            return;
        }
        self.picking.set_drag(Drag {
            from,
            live: false,
            picked: false,
        });
    }

    /// `distance` design pixels from the press. A cancelled drag stays cancelled.
    pub fn drag_move(&mut self, distance: f32) {
        let Some(mut d) = self.picking.drag() else {
            return;
        };
        if !d.live && distance >= DRAG_START {
            d.live = true;
            self.touched();
            if self.ready(d.from)
                && let Some(item) = d.from.item(self.session.bout.table())
            {
                self.cancel_selection();
                d.picked = self.pick(d.from, item);
            }
        }
        self.picking.set_drag(d);
    }

    pub fn drop_on(&mut self, t: Target) {
        let Some(d) = self.picking.drag() else {
            return;
        };
        if !d.live || !d.picked || t == d.from {
            return;
        }
        // `drop_held` may have played: then there is nothing left to cancel.
        if !self.drop_held(t) {
            self.cancel_selection();
        }
        // The click of this release comes before the drop; `drag_end` follows.
        self.picking.spend_drag();
        self.touched();
    }

    /// The button is up, dropped on something or not.
    pub fn drag_end(&mut self) {
        let Some(d) = self.picking.take_drag() else {
            return;
        };
        if d.live {
            self.touched();
            if d.picked {
                self.cancel_selection();
            }
        }
    }

    /// What the held card does on `t`. False if it does nothing there.
    pub(super) fn drop_held(&mut self, t: Target) -> bool {
        let Some((source, verbs)) = self.picking.source() else {
            return false;
        };
        let wanted: &[Verb] = match t {
            Target::Field(Who::Enemy, Zone::Monster(_)) => &[Verb::Attack, Verb::Activate],
            Target::Row(Who::Enemy, _) | Target::Life(Who::Enemy) => {
                &[Verb::Attack, Verb::Activate]
            }
            Target::Field(Who::Enemy, _) => &[Verb::Activate],
            Target::Field(Who::Player, Zone::Monster(_))
            | Target::Row(Who::Player, Row::Monsters) => &[Verb::Summon, Verb::Activate],
            Target::Field(Who::Player, Zone::SpellTrap(_))
            | Target::Row(Who::Player, Row::SpellTraps) => &[Verb::Set, Verb::Activate],
            Target::Field(Who::Player, Zone::Field) | Target::Row(Who::Player, Row::Field) => {
                &[Verb::Activate]
            }
            Target::Pile(Pile::Graveyard) => &[Verb::Discard],
            _ => &[],
        };
        // A hand card may be discarded on the rows too.
        let mut found: Vec<Verb> = wanted
            .iter()
            .copied()
            .filter(|v| verbs.contains(v))
            .collect();
        if found.is_empty() && matches!(t, Target::Row(..)) && verbs == [Verb::Discard] {
            found.push(Verb::Discard);
        }
        let Some(&verb) = found.first() else {
            return false;
        };
        if found == [Verb::Set, Verb::Activate] {
            // Both are possible there: the buttons ask.
            return true;
        }
        if verb == Verb::Attack && !matches!(t, Target::Field(..)) {
            return self.attack_directly(source);
        }
        if verbs.len() > 1 && !self.picking.choose(verb) {
            return false;
        }
        // The place says what to do.
        self.picking.set_asking(false);
        let on_card = t
            .item(self.session.bout.table())
            .filter(|i| self.picking.pickable(*i));
        match (on_card, t) {
            (Some(item), _) => {
                let _ = self.pick(t, item);
            }
            // Dropped on one enemy card: that card, or nothing.
            (None, Target::Field(Who::Enemy, _)) => return false,
            _ => {}
        }
        self.finish();
        true
    }

    /// Only if the monster has no target to choose.
    fn attack_directly(&mut self, source: Item) -> bool {
        let found = self
            .intents()
            .iter()
            .position(|i| i.source == source && i.verb == Verb::Attack && i.picks.is_empty());
        if let Some(i) = found {
            self.play(Step::Act(i));
        }
        found.is_some()
    }
}
