//! The legal actions of the moment.

use crate::card::{Action, CardId, Filter, Kind, Trigger};
use crate::game::{Game, Phase, PlayerAction, Prompt, Resolution, Target, Who, combinations};

impl Game {
    pub fn legal_actions(&self) -> Vec<PlayerAction> {
        if self.outcome.is_some() || self.player_ai.is_some() {
            return Vec::new();
        }
        // Right after a power: its next one, before the questions of the effects it caused (the power's own deck
        // pick, `card: None`, comes first: it is still resolving).
        if self.choosing_power
            && !matches!(
                self.queue.prompt,
                Some(Prompt::Pick {
                    resolution: Resolution { card: None, .. },
                    ..
                })
            )
        {
            return self
                .next_powers()
                .into_iter()
                .map(|slot| PlayerAction::ChoosePower { slot })
                .collect();
        }
        if let Some(p) = &self.queue.prompt {
            return self.prompt_actions(p);
        }
        if self.queue.window.is_some() {
            return self.responses();
        }
        if self.busy() {
            return Vec::new();
        }
        // Ending the turn over the hand limit: discards only, one per card.
        if self.discarding {
            return self.discards();
        }
        // A drawn card that must be summoned: nothing else is offered (`player/forced.rs`).
        let forced = self.forced_summons();
        if !forced.is_empty() {
            return forced;
        }
        let mut out = self.hand_actions();
        out.extend(self.quick_plays());
        out.extend(self.graveyard_actions(None));
        out.extend(self.monster_effect_actions(false));
        out.extend(self.vestige_summons());
        out.extend(self.power_actions());
        // Attacks: no battle phase on the fight's first turn.
        if self.battle_phase_allowed() {
            out.extend(self.attacks());
        }
        // Battle position: once per monster per turn, before the battle phase.
        out.extend(self.position_changes());

        out.push(PlayerAction::EndTurn);
        // No main phase 2: once you attack, only attacks and ending the turn remain.
        if self.phase == Phase::Battle {
            out.retain(|a| matches!(a, PlayerAction::Attack { .. } | PlayerAction::EndTurn));
        }
        out
    }

    /// One discard per distinct hand card.
    fn discards(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let mut seen: Vec<CardId> = Vec::new();
        for (i, &c) in self.board.player.hand.iter().enumerate() {
            if !seen.contains(&c) {
                seen.push(c);
                out.push(PlayerAction::Discard { hand: i });
            }
        }
        out
    }

    /// Summoning, activating or setting the cards of your hand.
    fn hand_actions(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let p = &self.board.player;
        let face_up = |z: usize| p.monsters[z].as_ref().is_some_and(|m| !m.face_down);
        let mut seen: Vec<CardId> = Vec::new();
        for (i, &c) in p.hand.iter().enumerate() {
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            let d = self.card(c);
            match d.kind {
                Kind::Monster => {
                    if p.normal_summoned {
                        continue;
                    }
                    out.extend(self.normal_summons(i));
                }
                Kind::Spell => {
                    let targets = self.spell_targets(c, self.spell_cost_payable(c));
                    out.extend(
                        targets.map(|target| PlayerAction::ActivateSpell { hand: i, target }),
                    );
                }
                Kind::EquipSpell => {
                    if p.free_spell_trap_zone().is_none() {
                        continue;
                    }
                    for z in (0..self.rules.zones).filter(|&z| face_up(z)) {
                        out.push(PlayerAction::ActivateSpell {
                            hand: i,
                            target: Some(Target::OwnMonster(z)),
                        });
                    }
                }
                Kind::ContinuousSpell => {
                    if p.free_spell_trap_zone().is_some() {
                        out.push(PlayerAction::ActivateSpell {
                            hand: i,
                            target: None,
                        });
                    }
                }
                Kind::FieldSpell => out.push(PlayerAction::ActivateSpell {
                    hand: i,
                    target: None,
                }),
                // Using one: `quick_plays`.
                Kind::Trap | Kind::QuickSpell => {
                    if p.free_spell_trap_zone().is_some() {
                        out.push(PlayerAction::SetCard { hand: i });
                    }
                }
                Kind::Cortege | Kind::Effigy | Kind::Accord | Kind::Amalgam => {}
            }
        }
        out
    }

    /// Cortege and Effigy summons.
    fn vestige_summons(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let p = &self.board.player;
        let zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| p.monsters[z].as_ref().is_some_and(|m| !m.face_down))
            .collect();
        let mut seen: Vec<CardId> = Vec::new();
        for (i, &c) in p.vestiges.iter().enumerate() {
            let d = self.card(c);
            if seen.contains(&c) {
                continue;
            }
            seen.push(c);
            let Some(mat) = &d.materials else { continue };
            for k in 1..=zones.len() {
                for combo in combinations(&zones, k) {
                    let cards = self.zone_cards(Who::Player, &combo);
                    match d.kind {
                        Kind::Cortege if self.cortege_materials_ok(&cards, mat) => {
                            out.push(PlayerAction::CortegeSummon {
                                extra: i,
                                materials: combo,
                            });
                        }
                        Kind::Effigy if self.effigy_materials_ok(&cards, mat) => {
                            out.push(PlayerAction::EffigySummon {
                                extra: i,
                                materials: combo,
                            });
                        }
                        _ => {}
                    }
                }
            }
        }
        out
    }

    /// The archetype power.
    fn power_actions(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        if let Some(pw) = self.current_power()
            && self.board.player.energy >= self.power_cost(pw)
        {
            let first: Vec<&Action> = pw.actions.first().into_iter().collect();
            for choice in self.activation_options(Who::Player, &first, None, None) {
                out.push(PlayerAction::UsePower { choice });
            }
        }
        out
    }

    /// Your monsters' attacks.
    fn attacks(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let p = &self.board.player;
        let enemy_zones: Vec<usize> = (0..self.rules.zones)
            .filter(|&z| self.board.enemy.monsters[z].is_some())
            .collect();
        for (z, slot) in p.monsters.iter().enumerate() {
            if slot.is_some() && self.may_attack(Who::Player, z) {
                if enemy_zones.is_empty() {
                    out.push(PlayerAction::Attack {
                        attacker: z,
                        target: None,
                    });
                }
                for &t in &enemy_zones {
                    out.push(PlayerAction::Attack {
                        attacker: z,
                        target: Some(t),
                    });
                }
            }
        }
        out
    }

    /// Battle position changes.
    fn position_changes(&self) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        for z in 0..self.rules.zones {
            if self.can_change_position(Who::Player, z) {
                out.push(PlayerAction::ChangePosition { zone: z });
            }
        }
        out
    }

    /// Graveyard effects you can use now; `only`: just the cards matching this filter.
    pub(in crate::game) fn graveyard_actions(&self, only: Option<&Filter>) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let p = &self.board.player;
        let mut seen: Vec<CardId> = Vec::new();
        for (i, &c) in p.graveyard.iter().enumerate() {
            if seen.contains(&c)
                || self.limit_reached(Who::Player, c, |e| {
                    e.trigger == Trigger::BanishFromGraveyard
                })
                || self.spent(Who::Player, c)
                || only.is_some_and(|f| !f.matches(self.card(c)))
            {
                continue;
            }
            seen.push(c);
            for e in &self.card(c).effects {
                if e.trigger != Trigger::BanishFromGraveyard
                    || e.cost
                        .as_ref()
                        .is_some_and(|x| !self.cost_payable(Who::Player, x, None))
                {
                    continue;
                }
                // A deck pick is made at resolution: one action. A target: one action each.
                let targets: Vec<Option<Target>> = match &e.action {
                    // The banished card itself can't be the one revived.
                    Action::SpecialSummonFromGraveyard(f) if p.free_monster_zone().is_some() => {
                        let mut rest = p.graveyard.clone();
                        rest.remove(i);
                        self.matching(&rest, f)
                            .into_iter()
                            .map(|x| Some(Target::Card(x)))
                            .collect()
                    }
                    Action::SpecialSummonFromGraveyard(_) => vec![],
                    a => self.activation_options(Who::Player, &[a], None, None),
                };
                for t in targets {
                    out.push(PlayerAction::GraveyardEffect {
                        graveyard: i,
                        choice: t,
                    });
                }
            }
        }
        out
    }

    /// Ignition and quick effects of your monsters (`quick_only`: in a response window).
    pub(in crate::game) fn monster_effect_actions(&self, quick_only: bool) -> Vec<PlayerAction> {
        let mut out = Vec::new();
        let p = &self.board.player;
        for (z, m) in p.monsters.iter().enumerate().take(self.rules.zones) {
            let Some(m) = m.as_ref().filter(|m| m.acts()) else {
                continue;
            };
            let d = self.card(m.card);
            let Some(e) = d.effects.iter().find(|e| {
                e.trigger == Trigger::Quick || (!quick_only && e.trigger == Trigger::Ignition)
            }) else {
                continue;
            };
            if self.limit_reached(Who::Player, m.card, |x| x.trigger == e.trigger)
                || self.spent(Who::Player, m.card)
            {
                continue;
            }
            let actions: Vec<&Action> = d
                .effects
                .iter()
                .filter(|x| x.trigger == e.trigger)
                .map(|x| &x.action)
                .collect();
            for choice in
                self.activation_options(Who::Player, &actions, e.cost.as_ref(), Some(m.card))
            {
                out.push(PlayerAction::MonsterEffect { zone: z, choice });
            }
        }
        out
    }
}
