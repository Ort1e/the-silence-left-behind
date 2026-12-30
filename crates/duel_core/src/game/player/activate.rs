//! Activating effects of cards already in play: graveyard and monster effects, the power, and the trap that
//! answers.

use crate::card::{Action, Trigger};
use crate::game::{ChainLink, Game, GameEvent, LinkKind, Pile, Resolution, Spot, Target, Who};
use crate::game::{Deed, LogEntry, Note};

impl Game {
    /// The powers the next one can be after using the current one: the others of the loadout.
    pub(in crate::game) fn next_powers(&self) -> Vec<usize> {
        (0..self.powers.len())
            .filter(|&s| s != self.power)
            .collect()
    }

    pub(in crate::game) fn set_power(&mut self, slot: usize) {
        self.power = slot;
        self.emit(GameEvent::PowerChanged { slot });
        self.note(LogEntry::NextPower {
            power: self.powers[slot].id.clone(),
        });
    }

    /// `GraveyardEffect`: the card is banished from the graveyard and its effect activated.
    pub(super) fn graveyard_effect(&mut self, graveyard: usize, choice: Option<Target>) {
        if self.queue.window.is_some()
            && let Some((quick, _)) = self.quick_graveyard()
        {
            self.mark_used(Who::Player, quick, |e| {
                matches!(e.action, Action::QuickGraveyardEffects(_))
            });
            crate::used::named(&self.reg, quick, "Action", "QuickGraveyardEffects");
            self.note(LogEntry::About {
                card: quick,
                note: Note::UsedInEnemyTurn,
            });
        }
        let c = self.move_card(Who::Player, Pile::Graveyard, graveyard, Pile::Banished);
        let spot = Spot::Banished(self.board.player.banished.len() - 1);
        self.emit_activated(Who::Player, c, spot);
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::BanishFromGraveyard { as_material: false },
            card: c,
        });
        // Its own banishing counts too: an effect when banished waits for this one to resolve. Logged after
        // the `Activated` event, so not `banish_graveyard_card`.
        self.graveyard_banished(Who::Player, &[c]);
        self.mark_used(Who::Player, c, |e| {
            e.trigger == Trigger::BanishFromGraveyard
        });
        self.activate_with_cost(
            Trigger::BanishFromGraveyard,
            Resolution::new(Who::Player, Some(c), choice, None),
        );
    }

    /// `MonsterEffect`: the ignition or quick effect of your monster in `zone`.
    pub(super) fn monster_effect(&mut self, zone: usize, choice: Option<Target>) {
        let c = self.board.player.monsters[zone].as_ref().unwrap().card;
        let e = self
            .card(c)
            .effects
            .iter()
            .find(|e| matches!(e.trigger, Trigger::Quick | Trigger::Ignition))
            .cloned()
            .unwrap();
        self.mark_used(Who::Player, c, |x| {
            x.trigger == e.trigger && x.once_per_turn
        });
        self.note(LogEntry::Card {
            who: Who::Player,
            deed: Deed::ActivateEffect,
            card: c,
        });
        self.activate_with_cost(
            e.trigger,
            Resolution::new(Who::Player, Some(c), choice, Some(zone)),
        );
    }

    /// `UsePower`: the current power goes on the chain.
    pub(super) fn use_power(&mut self, choice: Option<Target>) {
        let pw = self.powers[self.power].clone();
        self.board.player.energy -= self.power_cost(&pw);
        self.emit(GameEvent::Activated {
            who: Who::Player,
            card: None,
            place: None,
        });
        self.emit(GameEvent::Energy {
            to: self.board.player.energy,
        });
        self.note(LogEntry::UsesPower {
            power: pw.id.clone(),
        });
        let r = Resolution::new(Who::Player, None, choice, None).then(pw.actions);
        // A power has no trigger of its own: `Ignition` says when it is used.
        self.add_link(ChainLink::new(LinkKind::Power, Trigger::Ignition, r));
        self.gear_on_power();
    }

    /// `ActivateSet`: your set trap answers what you are asked about, or your set quick-play spell is used.
    pub(super) fn activate_set(&mut self, zone: usize, choice: Option<Target>) {
        if let Some(card) = self.ready_quick_spell(zone) {
            return self.activate_set_spell(zone, card, choice);
        }
        if let Some(o) = self.trap_opening(Who::Player, zone) {
            self.activate_trap(Who::Player, zone, o, choice);
        }
    }
}
