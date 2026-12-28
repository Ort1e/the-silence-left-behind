//! What a choice does to the run.

use super::EventStep;
use crate::card::Rarity;
use crate::content::{Content, EventChoice, EventOutcome, Gain};
use crate::run::reward::reward_pool;
use crate::run::{Run, RunState};

/// What a choice can do to the run's life.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    /// The run goes on.
    None,
    /// One side of its roll loses the run.
    May,
    /// It loses the run.
    Sure,
}

impl Run {
    /// The starting life after `change`: 0 to the maximum.
    fn life_after(&self, c: &Content, change: i32) -> i32 {
        (self.start_life + change).clamp(0, c.rules.player_life_points)
    }

    /// Can this choice lose the run?
    pub fn choice_risk(&self, c: &Content, choice: &EventChoice) -> Risk {
        let max = c.rules.player_life_points;
        // The life left, `None` once it reached 0.
        let after = |life: i32, outcomes: &[EventOutcome]| {
            outcomes.iter().try_fold(life, |life, o| match o {
                EventOutcome::Life(n) => Some((life + n).min(max)).filter(|&life| life > 0),
                _ => Some(life),
            })
        };
        let Some(life) = after(self.start_life, &choice.outcomes) else {
            return Risk::Sure;
        };
        let sides = choice.branches().count();
        let lost = choice
            .branches()
            .filter(|b| after(life, &b.outcomes).is_none());
        match lost.count() {
            0 => Risk::None,
            n if n == sides => Risk::Sure,
            _ => Risk::May,
        }
    }

    /// The outcomes in order, up to the end of the run.
    pub(super) fn apply_outcomes(
        &mut self,
        c: &Content,
        outcomes: &[EventOutcome],
    ) -> Result<(), String> {
        for o in outcomes {
            self.apply_outcome(c, o)?;
            if self.state == RunState::Lost {
                break;
            }
        }
        Ok(())
    }

    /// At 0 life the run is lost. An outcome that asks something changes the event's step.
    fn apply_outcome(&mut self, c: &Content, o: &EventOutcome) -> Result<(), String> {
        let gain = match o {
            EventOutcome::Life(n) => {
                let life = self.life_after(c, *n);
                let change = life - self.start_life;
                self.start_life = life;
                if life == 0 {
                    self.state = RunState::Lost;
                    return Ok(());
                }
                Gain::Life(change)
            }
            EventOutcome::Card(id) | EventOutcome::GainCurse(id) => {
                let card = c.cards.find(id).ok_or(format!("unknown card '{id}'"))?;
                for _ in 1..self.gain_card(c, card) {
                    self.event_state_mut()?.gains.push(Gain::Card(card));
                }
                Gain::Card(card)
            }
            EventOutcome::GenericRelic => Gain::Relic(self.find_generic_relic(c)),
            EventOutcome::Relic(id) => Gain::Relic(self.find_named_relic(id)),
            EventOutcome::UnlockPower => match self.unlock_power(c) {
                Some(id) => Gain::Power(id),
                None => Gain::CardReward,
            },
            EventOutcome::RemoveCard => return self.ask(EventStep::Remove),
            EventOutcome::PickStaple(shown) => {
                let mut offer = c.staples();
                self.rng.shuffle(&mut offer);
                offer.truncate(*shown);
                return self.ask(EventStep::Staple(offer));
            }
            EventOutcome::SwapCard if self.swappable(c).is_empty() => Gain::Nothing,
            EventOutcome::SwapCard => return self.ask(EventStep::Swap),
            EventOutcome::Shards(min, max) => {
                let n = self.roll_shards((*min, *max));
                self.rng.next_u64();
                Gain::Shards(self.gain_shards(c, n))
            }
            EventOutcome::Nothing => return Ok(()),
            EventOutcome::PayShards(n) => {
                self.shards = self.shards.saturating_sub(*n);
                Gain::ShardsPaid(*n)
            }
            EventOutcome::CopyCard if self.copyable(c).is_empty() => Gain::Nothing,
            EventOutcome::CopyCard => return self.ask(EventStep::Copy),
            EventOutcome::NextFight(percent) => {
                self.next_enemy_life += percent;
                Gain::NextFight(*percent)
            }
            EventOutcome::PickRare(shown) => {
                let extra = self.vestiges_len(c);
                let mut offer = reward_pool(c, &self.archetype, extra);
                offer.retain(|&id| c.cards.get(id).rarity == Rarity::Rare);
                if offer.is_empty() {
                    Gain::Nothing
                } else {
                    self.rng.shuffle(&mut offer);
                    offer.truncate(*shown);
                    return self.ask(EventStep::Rare(offer));
                }
            }
        };
        let e = self.event_state_mut()?;
        e.gains.push(gain);
        e.settled = true;
        Ok(())
    }

    fn ask(&mut self, step: EventStep) -> Result<(), String> {
        self.event_state_mut()?.step = step;
        Ok(())
    }
}
