//! Captures anonymous run offers/fights and emits the finished `AnalyticsRun` when opted in.

use super::Session;
use crate::analytics::{AnalyticsRun, FightLog, OfferLog, RunTrace};
use crate::save::AnalyticsConsent;
use duel_core::Outcome;

impl Session {
    /// The oldest finished run waiting to be sent (`Save::analytics_queue`).
    pub fn queued_analytics(&self) -> Option<AnalyticsRun> {
        self.keeper.save.analytics_queue.first().cloned()
    }

    /// The queue's revision: bumped on every change (`analytics_revision`).
    pub fn analytics_revision(&self) -> u64 {
        self.analytics_revision
    }

    /// The head of the queue was sent, or cannot be encoded: drop it and keep the save.
    pub fn queued_analytics_sent(&mut self) {
        if !self.keeper.save.analytics_queue.is_empty() {
            self.keeper.save.analytics_queue.remove(0);
            self.analytics_revision += 1;
            self.keeper.write();
        }
    }

    pub(super) fn reset_analytics_trace(&mut self) {
        self.keeper.save.analytics_trace = RunTrace::default();
    }

    pub(super) fn record_analytics_offer(
        &mut self,
        floor: usize,
        offered: Vec<String>,
        picked: Vec<String>,
    ) {
        if self.mirror.detached() {
            return;
        }
        self.keeper.save.analytics_trace.offers.push(OfferLog {
            floor,
            offered,
            picked,
        });
    }

    pub(super) fn record_analytics_fight(&mut self, outcome: Outcome, life_after: i32) {
        if self.mirror.detached() {
            return;
        }
        let Some(run) = self.flow.run() else {
            return;
        };
        let floor = run.run_floors_cleared();
        let enemy = self.bout.enemy().to_owned();
        let turns = self.bout.game().map_or(0, |g| g.turn());
        let life_before = self.bout.game().map_or(life_after, |_| run.start_life);
        let life_delta = life_after - life_before;
        self.keeper.save.analytics_trace.fights.push(FightLog {
            floor,
            enemy,
            won: outcome == Outcome::Won,
            turns,
            life_delta,
        });
    }

    /// Builds and queues an `AnalyticsRun` if the run is honest and the player opted in.
    /// Must be called after `record_race` so `challenge.records` includes this run.
    pub(super) fn emit_analytics(&mut self, outcome: &'static str) {
        if self.mirror.detached() {
            return;
        }
        let trace = std::mem::take(&mut self.keeper.save.analytics_trace);
        if self.settings().analytics != AnalyticsConsent::Accepted {
            return;
        }
        let Some(run) = self.flow.run() else {
            return;
        };
        if run.cheated {
            return;
        }
        let records = &self.keeper.save.challenge.records;
        let player_runs = u32::try_from(records.len()).unwrap_or(u32::MAX).max(1);
        let player_wins =
            u32::try_from(records.iter().filter(|r| r.player.won).count()).unwrap_or(u32::MAX);
        let deck = run
            .deck(&self.content)
            .into_iter()
            .map(|id| self.content.cards.get(id).id.clone())
            .collect();
        self.keeper.save.analytics_queue.push(AnalyticsRun {
            v: env!("CARGO_PKG_VERSION").to_owned(),
            data_hash: self.content.data_hash,
            archetype: run.archetype.clone(),
            outcome: outcome.to_owned(),
            floors: run.run_floors_cleared(),
            player_runs,
            player_wins,
            offers: trace.offers,
            relics: run.relics.clone(),
            deck,
            fights: trace.fights,
        });
        self.analytics_revision += 1;
        self.keeper.write();
    }
}
