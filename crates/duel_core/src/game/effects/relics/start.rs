//! The relics of the fight's start, before the opening hand.

use crate::card::Filter;
use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Who};
use crate::game::{LogEntry, RelicDid};

impl Game {
    /// Fight start, before the opening hand: `StartInGraveyard`, `StartBanished`, `HealAtStart`, `WeakenEnemies`.
    pub(in crate::game) fn start_relics(&mut self) {
        for r in self.relics.clone() {
            match &r.effect {
                Some(RelicEffect::StartInGraveyard { count, filter }) => {
                    self.send_from_deck(&r.id, *count, filter, Pile::Graveyard);
                }
                Some(RelicEffect::StartBanished { count, filter }) => {
                    self.send_from_deck(&r.id, *count, filter, Pile::Banished);
                }
                Some(RelicEffect::StartSet { count, filter }) => {
                    self.start_set(&r.id, *count, filter);
                }
                Some(RelicEffect::EnemyLessLife { percent }) => {
                    self.enemy_less_life(&r.id, *percent);
                }
                Some(RelicEffect::HealAtStart { amount }) => self.relic_heal(&r.id, *amount),
                Some(RelicEffect::WeakenEnemies { amount }) => {
                    // Cleared at the end of the enemy's turn.
                    self.board
                        .enemy
                        .turn_boosts
                        .push((Filter::default(), -amount));
                    self.note(LogEntry::Relic {
                        relic: r.id.clone(),
                        did: RelicDid::Weakens(*amount),
                    });
                }
                _ => {}
            }
        }
    }

    /// The enemy's life, and its maximum, lowered before the first turn.
    fn enemy_less_life(&mut self, relic: &str, percent: u32) {
        let kept = i64::from(100u32.saturating_sub(percent));
        let side = &mut self.board.enemy;
        let life = i64::from(side.life_points) * kept / 100;
        let life = i32::try_from(life).unwrap_or(side.life_points);
        let from = side.life_points;
        side.life_points = life;
        let less = from - life;
        self.emit(GameEvent::LifeChanged {
            who: Who::Enemy,
            from,
            to: life,
            paid: false,
        });
        self.note(LogEntry::Relic {
            relic: relic.to_owned(),
            did: RelicDid::LessLife(less),
        });
    }

    /// Random matching spells or traps of your deck are set, while a zone is free.
    fn start_set(&mut self, relic: &str, count: u8, filter: &Filter) {
        for _ in 0..count {
            let Some(z) = self.board.player.free_spell_trap_zone() else {
                return;
            };
            let Some(i) = self.random_in_deck(filter) else {
                return;
            };
            let (c, from) = self.take(Who::Player, Pile::Deck, i);
            self.set_spell_trap(Who::Player, z, c, from);
            self.note(LogEntry::Relic {
                relic: relic.to_owned(),
                did: RelicDid::Sets(c),
            });
        }
    }

    /// The place in your deck of a random matching card.
    fn random_in_deck(&mut self, filter: &Filter) -> Option<usize> {
        let fits: Vec<usize> = (0..self.board.player.deck.len())
            .filter(|&i| filter.matches(self.card(self.board.player.deck[i])))
            .collect();
        (!fits.is_empty()).then(|| fits[self.rng.below(fits.len())])
    }

    /// Random matching cards of your deck go to `to`. Banished so at the start, they don't act: the fight hasn't begun.
    pub(super) fn send_from_deck(&mut self, relic: &str, count: u8, filter: &Filter, to: Pile) {
        let mut sent = Vec::new();
        for _ in 0..count {
            let Some(i) = self.random_in_deck(filter) else {
                break;
            };
            let c = self.move_card(Who::Player, Pile::Deck, i, to);
            sent.push(c);
        }
        if !sent.is_empty() {
            self.note(LogEntry::Relic {
                relic: relic.to_owned(),
                did: RelicDid::Sends {
                    cards: sent,
                    banished: to == Pile::Banished,
                },
            });
        }
    }
}
