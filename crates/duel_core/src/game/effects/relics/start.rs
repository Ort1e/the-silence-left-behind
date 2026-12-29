//! The relics of the fight's start, before the opening hand.

use crate::card::Filter;
use crate::content::RelicEffect;
use crate::game::{Game, GameEvent, Pile, Who};
use crate::game::{LogEntry, RelicDid};

/// What a relic or a piece takes from a deck.
pub(super) struct Sending<'a> {
    pub(super) relic: &'a str,
    pub(super) count: u8,
    pub(super) filter: &'a Filter,
    pub(super) to: Pile,
}

impl Game {
    /// Fight start, before the opening hand: `StartInGraveyard`, `StartBanished`, `HealAtStart`, `WeakenEnemies`.
    pub(in crate::game) fn start_relics(&mut self, w: Who) {
        for r in self.side(w).perks.owned.clone() {
            match &r.effect {
                Some(RelicEffect::StartInGraveyard { count, filter }) => {
                    let to = Pile::Graveyard;
                    self.send_from_deck(
                        w,
                        &Sending {
                            relic: &r.id,
                            count: *count,
                            filter,
                            to,
                        },
                    );
                }
                Some(RelicEffect::StartBanished { count, filter }) => {
                    let to = Pile::Banished;
                    self.send_from_deck(
                        w,
                        &Sending {
                            relic: &r.id,
                            count: *count,
                            filter,
                            to,
                        },
                    );
                }
                Some(RelicEffect::StartSet { count, filter }) => {
                    self.start_set(w, &r.id, *count, filter);
                }
                Some(RelicEffect::EnemyLessLife { percent }) => {
                    self.other_less_life(w, &r.id, *percent);
                }
                Some(RelicEffect::HealAtStart { amount }) => self.relic_heal(w, &r.id, *amount),
                Some(RelicEffect::WeakenEnemies { amount }) => {
                    // Cleared at the end of the enemy's turn.
                    self.side_mut(w.other())
                        .turn_boosts
                        .push((Filter::default(), -amount));
                    self.note(LogEntry::Relic {
                        who: w,
                        relic: r.id.clone(),
                        did: RelicDid::Weakens(*amount),
                    });
                }
                _ => {}
            }
        }
    }

    /// The other side's life, and its maximum, lowered before the first turn.
    fn other_less_life(&mut self, w: Who, relic: &str, percent: u32) {
        let kept = i64::from(100u32.saturating_sub(percent));
        let side = self.side_mut(w.other());
        let life = i64::from(side.life_points) * kept / 100;
        let life = i32::try_from(life).unwrap_or(side.life_points);
        let from = side.life_points;
        side.life_points = life;
        let less = from - life;
        self.emit(GameEvent::LifeChanged {
            who: w.other(),
            from,
            to: life,
            paid: false,
        });
        self.note(LogEntry::Relic {
            who: w,
            relic: relic.to_owned(),
            did: RelicDid::LessLife(less),
        });
    }

    /// Random matching spells or traps of your deck are set, while a zone is free.
    fn start_set(&mut self, w: Who, relic: &str, count: u8, filter: &Filter) {
        for _ in 0..count {
            let Some(z) = self.side(w).free_spell_trap_zone() else {
                return;
            };
            let Some(i) = self.random_in_deck(w, filter) else {
                return;
            };
            let (c, from) = self.take(w, Pile::Deck, i);
            self.set_spell_trap(w, z, c, from);
            self.note(LogEntry::Relic {
                who: w,
                relic: relic.to_owned(),
                did: RelicDid::Sets(c),
            });
        }
    }

    /// The place in `w`'s deck of a random matching card.
    fn random_in_deck(&mut self, w: Who, filter: &Filter) -> Option<usize> {
        let fits: Vec<usize> = (0..self.side(w).deck.len())
            .filter(|&i| filter.matches(self.card(self.side(w).deck[i])))
            .collect();
        (!fits.is_empty()).then(|| fits[self.rng.below(fits.len())])
    }

    /// Random matching cards of `w`'s deck go to `to`. Banished so at the start, they don't act: the fight hasn't begun.
    pub(super) fn send_from_deck(&mut self, w: Who, order: &Sending) {
        let &Sending {
            relic,
            count,
            filter,
            to,
        } = order;
        let mut sent = Vec::new();
        for _ in 0..count {
            let Some(i) = self.random_in_deck(w, filter) else {
                break;
            };
            let c = self.move_card(w, Pile::Deck, i, to);
            sent.push(c);
        }
        if !sent.is_empty() {
            self.note(LogEntry::Relic {
                who: w,
                relic: relic.to_owned(),
                did: RelicDid::Sends {
                    cards: sent,
                    banished: to == Pile::Banished,
                },
            });
        }
    }
}
