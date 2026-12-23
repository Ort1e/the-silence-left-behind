//! Activating effects of cards already in play: graveyard and monster effects, the power, and the trap that
//! answers a response window.

use crate::card::Trigger;
use crate::game::{
    Assault, Game, GameEvent, Pile, Resolution, Spot, Target, TrapCall, Who, Window,
};
use crate::game::{Deed, LogEntry, Note};

impl Game {
    /// The powers the next one can be after using the current one: the others of the loadout.
    pub(in crate::game) fn next_powers(&self) -> Vec<usize> {
        (0..self.powers.len())
            .filter(|&s| s != self.power)
            .collect()
    }

    pub(super) fn set_power(&mut self, slot: usize) {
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
            self.board.player.used_once_per_turn.push(quick);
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
        self.board.player.used_once_per_turn.push(c);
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
        if e.once_per_turn {
            self.board.player.used_once_per_turn.push(c);
        }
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

    /// `UsePower`: the current power resolves, then the next one is set or asked for.
    pub(super) fn use_power(&mut self, choice: Option<Target>) {
        let pw = self.powers[self.power].clone();
        self.board.player.energy -= self.rules.energy.power_cost;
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
        self.resolve_actions(
            Resolution::new(Who::Player, None, choice, None).then(vec![pw.action]),
        );
        // The next power: a different one. Asked only when there are two or more to choose from.
        match self.next_powers().as_slice() {
            [] => {}
            &[only] => self.set_power(only),
            _ => self.choosing_power = true,
        }
    }

    /// `ActivateTrap`: your set trap answers the open window, then the attack or effect it answered goes on.
    pub(super) fn answer_with_trap(&mut self, zone: usize, choice: Option<Target>) {
        let w = self.queue.window.take();
        let (trigger, target) = w
            .as_ref()
            .map_or((Trigger::WhenEnemyMonsterEffect, None), Window::trigger);
        let card = self.board.player.spell_traps[zone]
            .as_ref()
            .map(|st| st.card);
        let (negated, protected) = if let Some(c) = card
            && self.enemy_negates_spell_trap(c, Some(Spot::SpellTrap(zone)))
        {
            self.remove_spell_trap(Who::Player, zone, Pile::Graveyard);
            (false, false)
        } else {
            self.activate_trap(TrapCall {
                who: Who::Player,
                zone,
                trigger,
                target,
                choice,
            })
        };
        match w {
            Some(Window::Attack { attacker, target }) => {
                let attack = Assault {
                    who: Who::Enemy,
                    zone: attacker,
                    target,
                };
                self.resolve_battle(attack, negated, protected);
            }
            Some(Window::MonsterEffect {
                card,
                trigger,
                zone: mz,
            }) => {
                if negated {
                    self.emit(GameEvent::Negated { card, by: None });
                    self.note(LogEntry::About {
                        card,
                        note: Note::EffectNegated,
                    });
                } else {
                    self.resolve_pool_effect(Who::Enemy, card, trigger, mz);
                }
            }
            Some(Window::OwnDestroyed { .. } | Window::OpponentSpecialSummoned { .. }) | None => {}
        }
    }
}
