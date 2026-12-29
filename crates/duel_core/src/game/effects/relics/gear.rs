//! What pieces of gear and their sets answer in a fight (docs/design/traveler.md, "Gear"). Either side can wear a
//! piece, so every hook is told the side.

use super::start::Sending;
use crate::card::{CardId, Filter};
use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Spot, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// Whether `w` has anything that answers the fight as it goes.
    fn answers(&self, w: Who) -> bool {
        let perks = &self.side(w).perks;
        perks.live && !perks.owned.is_empty()
    }

    fn gear_note(&mut self, w: Who, relic: String, did: RelicDid) {
        self.note(LogEntry::Relic { who: w, relic, did });
    }

    /// `w`'s `card` moved: `BurnOnFirstBanish`, `BoostOnFirstGraveyardLeave`, `HealOnBanishedReturn`.
    pub(in crate::game) fn gear_on_move(&mut self, w: Who, card: CardId, from: Spot, to: Spot) {
        if !self.answers(w) {
            return;
        }
        if matches!(to, Spot::Banished(_)) {
            let burn = self.use_relic(w, |e| match e {
                RelicEffect::BurnOnFirstBanish { amount } => Some(*amount),
                _ => None,
            });
            if let Some((relic, amount)) = burn {
                self.gear_note(w, relic, RelicDid::Burns(amount));
                self.damage(w.other(), amount);
            }
        }
        let left_graveyard =
            matches!(from, Spot::Graveyard(_)) && !matches!(to, Spot::Graveyard(_));
        if left_graveyard && self.card(card).kind.is_monster() {
            self.rally(w);
        }
        if matches!(from, Spot::Banished(_)) && matches!(to, Spot::Monster(_) | Spot::Hand(_)) {
            self.heal_on_return(w, card);
        }
    }

    fn rally(&mut self, w: Who) {
        let found = self.use_relic(w, |e| match e {
            RelicEffect::BoostOnFirstGraveyardLeave { amount } => Some(*amount),
            _ => None,
        });
        if let Some((relic, amount)) = found {
            let boost = (Filter::default(), amount);
            self.side_mut(w).turn_boosts.push(boost);
            self.gear_note(w, relic, RelicDid::Rallies(amount));
        }
    }

    fn heal_on_return(&mut self, w: Who, card: CardId) {
        let def = self.card(card);
        let fits: Vec<(String, i32)> = self
            .side(w)
            .perks
            .owned
            .iter()
            .filter_map(|r| match &r.effect {
                Some(RelicEffect::HealOnBanishedReturn { amount, filter })
                    if filter.matches(def) =>
                {
                    Some((r.id.clone(), *amount))
                }
                _ => None,
            })
            .collect();
        for (relic, amount) in fits {
            let used = &mut self.side_mut(w).perks.used_this_turn;
            if !used.contains(&relic) {
                used.push(relic.clone());
                self.relic_heal(w, &relic, amount);
            }
        }
    }

    /// `w`'s life went down: `FullEnergyUnder`, `HealUnder`.
    pub(in crate::game) fn gear_on_life_lost(&mut self, w: Who) {
        if !self.answers(w) || self.outcome.is_some() {
            return;
        }
        let life = self.side(w).life_points;
        let energy = self.use_relic(w, |e| match e {
            RelicEffect::FullEnergyUnder { life: under } => (life < *under).then_some(0),
            _ => None,
        });
        if let Some((relic, _)) = energy {
            self.fill_energy(w, relic);
        }
        let heal = self.use_relic(w, |e| match e {
            RelicEffect::HealUnder {
                life: under,
                amount,
            } => (life < *under).then_some(*amount),
            _ => None,
        });
        if let Some((relic, amount)) = heal {
            self.relic_heal(w, &relic, amount);
        }
    }

    /// A piloted side has no energy: its next pool comes at once instead.
    fn fill_energy(&mut self, w: Who, relic: String) {
        if self.piloted(w) {
            self.ai_mut(w).next_pool_early = true;
            self.gear_note(w, relic, RelicDid::NextPool);
            return;
        }
        let max = self.rules.energy.max;
        let before = self.board.player.energy;
        if self.powers.is_empty() || before >= max {
            return;
        }
        self.board.player.energy = max;
        self.emit(GameEvent::Energy { to: max });
        let did = RelicDid::Energizes {
            amount: max - before,
            energy: max,
            max,
        };
        self.gear_note(w, relic, did);
    }

    /// `w` lost a monster: `DrawOnFirstLoss`.
    pub(super) fn gear_on_loss(&mut self, w: Who) {
        let found = self.use_relic(w, |e| match e {
            RelicEffect::DrawOnFirstLoss { count } => Some(i32::from(*count)),
            _ => None,
        });
        let Some((relic, count)) = found else {
            return;
        };
        if self.piloted(w) {
            self.ai_mut(w).extra_plays += count.unsigned_abs();
            self.gear_note(w, relic, RelicDid::ExtraPlay(count));
        } else {
            self.relic_draws(w, relic, count);
        }
    }

    /// `w` summoned the monster in `zone`: the other side's `WeakenFirstSummon`.
    pub(in crate::game) fn gear_on_summon(&mut self, w: Who, zone: usize) {
        let o = w.other();
        if !self.answers(o) {
            return;
        }
        let found = self.use_relic(o, |e| match e {
            RelicEffect::WeakenFirstSummon { amount } => Some(*amount),
            _ => None,
        });
        if let Some((relic, amount)) = found
            && let Some(m) = self.side_mut(w).monsters[zone].as_mut()
        {
            m.atk_lost = amount;
            let card = m.card;
            self.gear_note(o, relic, RelicDid::Saps { card, amount });
        }
    }

    /// `w` plays the spell `card`, the last link of the chain: the other side's `NegateFirstSpell`.
    pub(in crate::game) fn gear_on_spell(&mut self, w: Who, card: CardId) {
        let o = w.other();
        if !self.answers(o) {
            return;
        }
        let found = self.use_relic(o, |e| match e {
            RelicEffect::NegateFirstSpell => Some(0),
            _ => None,
        });
        if let Some((relic, _)) = found
            && let Some(last) = self.links().and_then(|n| n.checked_sub(1))
        {
            self.gear_note(o, relic, RelicDid::Negates(card));
            self.negate_link(last, None);
        }
    }

    /// Your Power goes off: `SendOnFirstPower`, `RecoverOnFirstPower`, `EnergyOnPower`.
    pub(in crate::game) fn gear_on_power(&mut self) {
        let w = Who::Player;
        if !self.answers(w) {
            return;
        }
        for r in self.side(w).perks.owned.clone() {
            let (count, filter, send) = match &r.effect {
                Some(RelicEffect::SendOnFirstPower { count, filter }) => (*count, filter, true),
                Some(RelicEffect::RecoverOnFirstPower { count, filter }) => (*count, filter, false),
                Some(RelicEffect::EnergyOnPower { amount }) => {
                    self.give_energy(&r.id, *amount);
                    continue;
                }
                _ => continue,
            };
            let used = &mut self.side_mut(w).perks.used;
            if used.contains(&r.id) {
                continue;
            }
            used.push(r.id.clone());
            if send {
                let to = Pile::Graveyard;
                let order = Sending {
                    relic: &r.id,
                    count,
                    filter,
                    to,
                };
                self.send_from_deck(w, &order);
            } else {
                self.recover(&r.id, count, filter);
            }
        }
    }

    fn give_energy(&mut self, relic: &str, amount: u32) {
        let max = self.rules.energy.max;
        let energy = (self.board.player.energy + amount).min(max);
        if energy == self.board.player.energy {
            return;
        }
        self.board.player.energy = energy;
        self.emit(GameEvent::Energy { to: energy });
        let did = RelicDid::Energizes {
            amount,
            energy,
            max,
        };
        self.gear_note(Who::Player, relic.to_owned(), did);
    }

    /// Random banished cards of yours that match come back to your hand.
    fn recover(&mut self, relic: &str, count: u8, filter: &Filter) {
        let mut back = Vec::new();
        for _ in 0..count {
            let pile = &self.board.player.banished;
            let fits: Vec<usize> = (0..pile.len())
                .filter(|&i| filter.matches(self.card(pile[i])))
                .collect();
            let Some(i) = self.rng.pick(&fits) else {
                break;
            };
            back.push(self.move_card(Who::Player, Pile::Banished, i, Pile::Hand));
        }
        if !back.is_empty() {
            self.gear_note(Who::Player, relic.to_owned(), RelicDid::Recovers(back));
        }
    }
}
