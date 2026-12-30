//! Once-per-turn limits, kept by card name and effect: two copies share a use, two effects of a card don't.

use crate::card::{CardId, Effect, Trigger};
use crate::game::{Game, Who};

impl Game {
    /// Whether `w` already used this turn an effect of `c` that matches `f`. A refusal is noted (`used.rs`, kind
    /// `Limit`): `devtools check` wants a scenario that reaches it for each kind of limited effect.
    pub(in crate::game) fn limit_reached(
        &self,
        w: Who,
        c: CardId,
        f: impl Fn(&Effect) -> bool,
    ) -> bool {
        let used = &self.side(w).used_once_per_turn;
        let mut effects = self.card(c).effects.iter().enumerate();
        let Some((_, e)) = effects.find(|&(i, e)| f(e) && used.contains(&(c, i))) else {
            return false;
        };
        let card = || Some(self.card(c).id.clone());
        crate::used::note("Limit", || crate::used::limit_word(e), card);
        true
    }

    /// Notes the turn's use of the effects of `c` that match `f`.
    pub(in crate::game) fn mark_used(&mut self, w: Who, c: CardId, f: impl Fn(&Effect) -> bool) {
        let effects = self.card(c).effects.iter().enumerate();
        let matching: Vec<usize> = effects.filter(|(_, e)| f(e)).map(|(i, _)| i).collect();
        let used = &mut self.side_mut(w).used_once_per_turn;
        for i in matching {
            if !used.contains(&(c, i)) {
                used.push((c, i));
            }
        }
    }

    /// Whether a waiting trigger can't be used because its turn's use is gone. Those of `marked_when_queued` were
    /// checked then: their own use is the mark.
    pub(in crate::game) fn trigger_limited(&self, w: Who, c: CardId, t: Trigger) -> bool {
        !marked_when_queued(t) && self.limit_reached(w, c, |e| e.trigger == t)
    }
}

/// The triggers whose turn's use is taken as they are queued, so one event queues a card name once.
fn marked_when_queued(t: Trigger) -> bool {
    matches!(
        t,
        Trigger::OnBanished
            | Trigger::OnAllySummoned
            | Trigger::OnAllyDestroyed
            | Trigger::WhenMilled
            | Trigger::WhenOpponentMilled
    )
}
