//! Captures anonymous run offers/fights and emits the finished `AnalyticsRun` when opted in.

use super::Session;
use crate::analytics::{AnalyticsRun, FightLog, OfferLog, RunTrace, player_id};
use crate::save::AnalyticsConsent;
use duel_core::Outcome;
use duel_core::run::Run;

/// The most finished runs kept while they can't be sent.
const QUEUE_MAX: usize = 50;

impl Session {
    /// The oldest finished run waiting to be sent (`Save::analytics_queue`).
    pub fn queued_analytics(&self) -> Option<AnalyticsRun> {
        self.keeper.save.analytics_queue.first().cloned()
    }

    /// The queue's revision: bumped on every change (`analytics_revision`).
    pub fn analytics_revision(&self) -> u64 {
        self.analytics_revision
    }

    /// `run` was sent, or never can be: it leaves the queue, and the save is kept.
    pub fn analytics_done(&mut self, run: &AnalyticsRun) {
        let queue = &mut self.keeper.save.analytics_queue;
        // The queue may have changed while it was on its way.
        if let Some(i) = queue.iter().position(|r| r == run) {
            queue.remove(i);
            self.analytics_revision += 1;
            self.keeper.write();
        }
    }

    /// The version of the game, told by the front end: this crate has its own.
    pub fn set_game_version(&mut self, version: &str) {
        version.clone_into(&mut self.game_version);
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

    /// Queues the summary of `run`, which ended, if the player opted in. Called by what records the run
    /// (`challenge.rs`), after the record: once a run, never for a cheated one.
    pub(super) fn emit_analytics(&mut self, run: &Run, outcome: &'static str) {
        let trace = std::mem::take(&mut self.keeper.save.analytics_trace);
        if self.settings().analytics != AnalyticsConsent::Accepted {
            return;
        }
        let records = &self.keeper.save.challenge.records;
        let player_runs = u32::try_from(records.len()).unwrap_or(u32::MAX);
        let player_wins =
            u32::try_from(records.iter().filter(|r| r.player.won).count()).unwrap_or(u32::MAX);
        let deck = run
            .deck(&self.content)
            .into_iter()
            .map(|id| self.content.cards.get(id).id.clone())
            .collect();
        let data_hash = self.content.data_hash;
        let secret = self.keeper.save.analytics_secret.as_ref();
        let player = secret.map_or_else(String::new, |s| player_id(s, data_hash));
        let queue = &mut self.keeper.save.analytics_queue;
        queue.push(AnalyticsRun {
            v: self.game_version.clone(),
            data_hash,
            archetype: run.archetype.clone(),
            outcome: outcome.to_owned(),
            floors: run.run_floors_cleared(),
            player_runs,
            player_wins,
            player,
            offers: trace.offers,
            relics: run.relics.clone(),
            deck,
            fights: trace.fights,
        });
        // Long offline: the oldest go.
        queue.drain(..queue.len().saturating_sub(QUEUE_MAX));
        self.analytics_revision += 1;
        self.keeper.write();
    }
}
