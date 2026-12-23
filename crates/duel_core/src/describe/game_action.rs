//! An action in words, and its targets: for the replay and the tests, always English.

use crate::Lang;
use crate::card::{CardId, Cost, Effect, Trigger};
use crate::game::{CostPick, Game, PlayerAction, Prompt, Target, Who, Window};

impl Game {
    pub fn describe(&self, a: &PlayerAction) -> String {
        let p = &self.board.player;
        match a {
            PlayerAction::NormalSummon {
                hand,
                tributes,
                defense,
            } => self.describe_normal_summon(p.hand[*hand], tributes, *defense),
            PlayerAction::ActivateSpell { hand, target } => {
                let c = p.hand[*hand];
                format!(
                    "Activate {}{}{}",
                    self.name(c),
                    self.cost_suffix(c, Trigger::OnActivate),
                    self.target_suffix(target)
                )
            }
            PlayerAction::SetTrap { hand } => format!("Set {}", self.name(p.hand[*hand])),
            PlayerAction::GraveyardEffect { graveyard, choice } => {
                self.describe_graveyard(p.graveyard[*graveyard], choice)
            }
            PlayerAction::CortegeSummon { extra, materials } => {
                self.describe_cortege(p.vestiges[*extra], materials)
            }
            PlayerAction::EffigySummon { extra, materials } => {
                self.describe_effigy(p.vestiges[*extra], materials)
            }
            PlayerAction::MonsterEffect { zone, choice } => {
                self.describe_monster_effect(*zone, choice)
            }
            PlayerAction::UsePower { choice } => format!(
                "Power: {}{}",
                self.current_power()
                    .map_or("?".into(), |pw| self.power_name(pw)),
                self.target_suffix(choice)
            ),
            PlayerAction::ChoosePower { slot } => format!(
                "Next power: {}",
                self.powers
                    .get(*slot)
                    .map_or("?".into(), |pw| self.power_name(pw))
            ),
            PlayerAction::Attack { attacker, target } => self.describe_attack(*attacker, *target),
            PlayerAction::Discard { hand } => {
                format!("Discard {} (hand limit)", self.name(p.hand[*hand]))
            }
            PlayerAction::DiscardCost { hand } => {
                format!("Discard {} (cost)", self.name(p.hand[*hand]))
            }
            PlayerAction::Choose { option } => format!("Choose option {}", option + 1),
            PlayerAction::ChangePosition { zone } => {
                let name = self.name(p.monsters[*zone].as_ref().unwrap().card);
                format!("Change {name} to the other position")
            }
            PlayerAction::EndTurn => "End turn".into(),
            PlayerAction::ActivateTrap { zone, choice } => self.describe_trap(*zone, choice),
            PlayerAction::Pass => "Don't respond".into(),
            PlayerAction::ActivateTrigger { target } => {
                let (n, cost) = match &self.queue.prompt {
                    Some(Prompt::Trigger { card, trigger, .. }) => {
                        (self.name(*card), self.cost_suffix(*card, *trigger))
                    }
                    _ => ("?".into(), String::new()),
                };
                format!("Use {n}'s effect{cost}{}", self.target_suffix(target))
            }
            PlayerAction::DeclineTrigger => "Don't use it".into(),
            PlayerAction::Pick { card } => format!("Take {}", self.name(*card)),
            PlayerAction::PayCost { pick } => {
                let c = match pick {
                    CostPick::Card(c) => Some(*c),
                    CostPick::Zone(z) => p.monsters[*z].as_ref().map(|m| m.card),
                };
                format!("Pay with {}", c.map_or("?".into(), |c| self.name(c)))
            }
            PlayerAction::Recycle { card } => format!("Shuffle {} back", self.name(*card)),
            PlayerAction::StopRecycling => "Shuffle back the ones picked".into(),
        }
    }

    fn describe_normal_summon(&self, card: CardId, tributes: &[usize], defense: bool) -> String {
        let p = &self.board.player;
        let card = self.name(card);
        let tribute = if tributes.is_empty() {
            String::new()
        } else {
            let names: Vec<String> = tributes
                .iter()
                .map(|&z| self.name(p.monsters[z].as_ref().unwrap().card))
                .collect();
            format!(" tributing {}", names.join(" + "))
        };
        let position = if defense { " in defense" } else { "" };
        format!("Normal summon {card}{position}{tribute}")
    }

    fn describe_cortege(&self, card: CardId, materials: &[usize]) -> String {
        let p = &self.board.player;
        let mats: Vec<String> = materials
            .iter()
            .map(|&z| self.name(p.monsters[z].as_ref().unwrap().card))
            .collect();
        format!(
            "Cortege summon {} using {}",
            self.name(card),
            mats.join(" + ")
        )
    }

    fn describe_effigy(&self, card: CardId, materials: &[usize]) -> String {
        let mats: Vec<String> = self
            .zone_cards(materials)
            .iter()
            .map(|&c| self.name(c))
            .collect();
        format!(
            "Effigy summon {} with {}",
            self.name(card),
            mats.join(" + ")
        )
    }

    fn describe_graveyard(&self, c: CardId, choice: &Option<Target>) -> String {
        let what = match choice {
            Some(t) => format!("target {}", self.target_name(t)),
            None => self
                .card(c)
                .effects
                .iter()
                .find(|e| e.trigger == Trigger::BanishFromGraveyard)
                .map_or(String::new(), |e| {
                    crate::describe::action_text(self.reg.languages.get(Lang::En), &e.action)
                        .trim_end_matches('.')
                        .to_string()
                }),
        };
        format!("Banish {} from graveyard -> {what}", self.name(c))
    }

    fn describe_monster_effect(&self, zone: usize, choice: &Option<Target>) -> String {
        let c = self.board.player.monsters[zone]
            .as_ref()
            .map_or(0, |m| m.card);
        let effects = &self.card(c).effects;
        let own = |e: &&Effect| matches!(e.trigger, Trigger::Quick | Trigger::Ignition);
        let cost = effects
            .iter()
            .find(own)
            .map_or(String::new(), |e| self.cost_suffix(c, e.trigger));
        format!(
            "Use {}'s effect{cost}{}",
            self.name(c),
            self.target_suffix(choice)
        )
    }

    fn describe_attack(&self, attacker: usize, target: Option<usize>) -> String {
        let p = &self.board.player;
        let a = self.name(p.monsters[attacker].as_ref().unwrap().card);
        match target {
            None => format!(
                "Attack directly with {a} ({} ATK)",
                self.atk(Who::Player, attacker)
            ),
            Some(t) => {
                let t = self.public_words(self.public_name(Who::Enemy, t));
                format!("Attack {t} with {a}")
            }
        }
    }

    fn describe_trap(&self, zone: usize, choice: &Option<Target>) -> String {
        let c = self.board.player.spell_traps[zone]
            .as_ref()
            .map_or(0, |st| st.card);
        match &self.queue.window {
            Some(Window::MonsterEffect { card, .. }) => format!(
                "Activate {} (negate {}'s effect)",
                self.name(c),
                self.name(*card)
            ),
            _ => format!("Activate {}{}", self.name(c), self.target_suffix(choice)),
        }
    }

    /// " (mill 2)": `cost_now` in the log; empty without one.
    fn cost_suffix(&self, c: CardId, t: Trigger) -> String {
        let cost = self.cost_now(Lang::En, c, t);
        cost.map_or(String::new(), |cost| format!(" ({cost})"))
    }

    /// "mill 2": the cost of `c`'s effect with this trigger, as it would be paid now.
    pub(crate) fn cost_now(&self, lang: Lang, c: CardId, t: Trigger) -> Option<String> {
        let cost = match self.effect_cost(c, t).cloned() {
            Some(Cost::Mill { count }) => match self.mill_amount(Who::Player, count) {
                0 => None,
                count => Some(Cost::Mill { count }),
            },
            Some(Cost::Life(n)) => match self.life_cost(Who::Player, n) {
                0 => None,
                n => Some(Cost::Life(n)),
            },
            cost => cost,
        };
        let l = self.reg.languages.get(lang);
        cost.map(|c| crate::describe::cost_text(l, &c))
    }

    /// What a target is, in words: "enemy's Ringborn Toothbearer", "a face-down card".
    pub(crate) fn target_name(&self, t: &Target) -> String {
        match *t {
            Target::Card(c) => self.name(c),
            Target::OwnMonster(z) => self.board.player.monsters[z]
                .as_ref()
                .map_or("an empty zone".into(), |m| self.name(m.card)),
            Target::EnemyMonster(z) if self.face_down(Who::Enemy, z) => {
                format!("enemy's face-down monster (zone {})", z + 1)
            }
            Target::EnemyMonster(z) => self.board.enemy.monsters[z]
                .as_ref()
                .map_or("an empty zone".into(), |m| {
                    format!("enemy's {}", self.name(m.card))
                }),
            Target::EnemyField => match &self.board.enemy.field_spell {
                Some(st) => format!("enemy's {}", self.name(st.card)),
                None => "an empty zone".into(),
            },
            Target::EnemySpellTrap(z) => match &self.board.enemy.spell_traps[z] {
                Some(st) if st.face_down => format!("enemy's face-down card (zone {})", z + 1),
                Some(st) => format!("enemy's {}", self.name(st.card)),
                None => "an empty zone".into(),
            },
        }
    }

    pub(crate) fn target_suffix(&self, t: &Option<Target>) -> String {
        t.map_or(String::new(), |t| format!(" -> {}", self.target_name(&t)))
    }
}
