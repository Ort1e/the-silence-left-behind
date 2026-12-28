//! What can be answered without being a link: an attack, a special summon, a monster destroyed.

use super::{Answered, LinkKind, Occasion, Opening};
use crate::card::{CardId, Trigger};
use crate::game::{Game, Who, Window};

impl Game {
    /// Records what just happened: it is answered in the next chain.
    pub(in crate::game) fn occurs(&mut self, o: Occasion) {
        if self.outcome.is_none() {
            self.queue.occasions.push(o);
        }
    }

    /// What `w`'s traps can answer now: the last link if it is the other side's, then the chain's occasions.
    pub(in crate::game) fn openings(&self, w: Who) -> Vec<Opening> {
        let Some(chain) = &self.queue.chain else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if let Some((i, link)) = chain.links.iter().enumerate().next_back()
            && link.who() != w
            && !link.negated
        {
            let monster = link
                .resolution
                .card
                .is_some_and(|c| self.card(c).kind.is_monster());
            let opening = match link.kind {
                LinkKind::Effect | LinkKind::Negation if monster => {
                    Some((Trigger::WhenEnemyMonsterEffect, link.resolution.zone))
                }
                LinkKind::Effect
                | LinkKind::Placed(_)
                | LinkKind::SetSpell(_)
                | LinkKind::FieldSpell
                    if link.trigger == Trigger::OnActivate =>
                {
                    Some((Trigger::WhenEnemySpell, None))
                }
                _ => None,
            };
            out.extend(opening.map(|(trigger, target)| Opening {
                trigger,
                target,
                answers: Answered::Effect(i),
            }));
        }
        for (i, o) in chain.occasions.iter().enumerate() {
            out.extend(self.occasion_opening(w, o).map(|(trigger, target)| {
                let answers = Answered::Occasion(i);
                Opening {
                    trigger,
                    target,
                    answers,
                }
            }));
        }
        out
    }

    /// The trigger of `w`'s traps that answer `o`, and the monster they aim at. `None` if `o` isn't `w`'s to answer, or
    /// what it is about has left.
    fn occasion_opening(&self, w: Who, o: &Occasion) -> Option<(Trigger, Option<usize>)> {
        match *o {
            Occasion::Attack { who, zone, target } => (who != w
                && !self.attack_changed(who, zone, target))
            .then_some((Trigger::WhenEnemyAttacks, target)),
            Occasion::SpecialSummon { who, card, zone } => (who != w
                && self.up_at(who, card, zone))
            .then_some((Trigger::WhenOpponentSpecialSummons, Some(zone))),
            Occasion::Destroyed { who, .. } => {
                (who == w).then_some((Trigger::WhenOwnMonsterDestroyed, None))
            }
            Occasion::BattleWin { who, .. } => {
                (who == w).then_some((Trigger::WhenOwnMonsterDestroysByBattle, None))
            }
        }
    }

    /// Whether `w` may start a chain with a Quick effect: there is a link, or an attack or a special summon of the other
    /// side. A destruction alone is answered by traps only.
    pub(in crate::game) fn quick_opening(&self, w: Who) -> bool {
        let Some(chain) = &self.queue.chain else {
            return false;
        };
        !chain.links.is_empty()
            || chain.occasions.iter().any(|o| {
                matches!(o, Occasion::Attack { .. } | Occasion::SpecialSummon { .. })
                    && self.occasion_opening(w, o).is_some()
            })
    }

    /// What you are asked about: the last link, or with none yet, the first occasion that is yours to answer.
    pub(in crate::game) fn asked_about(&self) -> Option<Window> {
        let chain = self.queue.chain.as_ref()?;
        if let Some(link) = chain.links.last() {
            let r = &link.resolution;
            return Some(match (link.who(), r.card) {
                (Who::Enemy, Some(card)) => Window::MonsterEffect {
                    card,
                    trigger: link.trigger,
                    zone: r.zone,
                },
                _ => Window::OwnLink { card: r.card },
            });
        }
        let mine = |o: &&Occasion| self.occasion_opening(Who::Player, o).is_some();
        chain.occasions.iter().find(mine).map(|o| match *o {
            Occasion::Attack { zone, target, .. } => Window::Attack {
                attacker: zone,
                target,
            },
            Occasion::SpecialSummon { card, zone, .. } => {
                Window::OpponentSpecialSummoned { card, zone }
            }
            Occasion::Destroyed { card, .. } => Window::OwnDestroyed { card },
            // Only a piloted side's (`battle/damage.rs`).
            Occasion::BattleWin { .. } => Window::OwnLink { card: None },
        })
    }

    /// `w`'s monster destroyed the one just destroyed, by battle: a piloted side's traps may answer.
    pub(in crate::game) fn won_battle(&mut self, w: Who) {
        if self.piloted(w) {
            let atk = self.last_destroyed_atk;
            self.occurs(Occasion::BattleWin { who: w, atk });
        }
    }

    /// `w`'s monster `card` was just destroyed.
    pub(in crate::game) fn was_destroyed(&mut self, w: Who, card: CardId) {
        let atk = self.last_destroyed_atk;
        self.occurs(Occasion::Destroyed { who: w, card, atk });
    }
}
