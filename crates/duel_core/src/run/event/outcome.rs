//! What a choice does to the run.

use super::EventStep;
use crate::card::Rarity;
use crate::content::{Content, EventChoice, EventOutcome, Gain};
use crate::run::reward::reward_pool;
use crate::run::{Run, RunState};

impl Run {
    /// The starting life after `change`: 0 to the maximum.
    fn life_after(&self, c: &Content, change: i32) -> i32 {
        (self.start_life + change).clamp(0, c.rules.player_life_points)
    }

    /// True if this choice loses the run.
    pub fn choice_kills(&self, c: &Content, choice: &EventChoice) -> bool {
        choice
            .outcomes
            .iter()
            .any(|o| matches!(o, EventOutcome::Life(n) if self.life_after(c, *n) == 0))
    }

    /// At 0 life the run is lost. An outcome that asks something changes the event's step.
    pub(super) fn apply_outcome(&mut self, c: &Content, o: &EventOutcome) -> Result<(), String> {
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
            EventOutcome::Card(id) => {
                let card = c.cards.find(id).ok_or(format!("unknown card '{id}'"))?;
                self.cards.push(id.clone());
                Gain::Card(card)
            }
            EventOutcome::GenericRelic => Gain::Relic(self.find_generic_relic(c)),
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
                self.shards += n;
                Gain::Shards(n)
            }
            EventOutcome::Nothing => return Ok(()),
            EventOutcome::GainCurse => {
                let mut curses = c.curses();
                if curses.is_empty() {
                    Gain::Nothing
                } else {
                    self.rng.shuffle(&mut curses);
                    let card = curses[0];
                    self.cards.push(c.cards.get(card).id.clone());
                    Gain::Card(card)
                }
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
        self.event_state_mut()?.gains.push(gain);
        Ok(())
    }

    fn ask(&mut self, step: EventStep) -> Result<(), String> {
        self.event_state_mut()?.step = step;
        Ok(())
    }
}
