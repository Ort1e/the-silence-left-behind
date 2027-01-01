//! The one way a screen changes the run: it builds a `TrailStep`, and `Session::act` does it.

use super::super::{Screen, Session};
use duel_core::record::FightRecord;
use duel_core::run::{Choice, TrailStep};

impl Session {
    /// Does one step of the run: applies it to the run, writes it in the trail, and on a run screen marks
    /// what it shows as seen, picks the next screen from the run's state and keeps the save. A step that
    /// goes to a fight node starts its fight. The screens' methods only build the step.
    pub(in crate::session) fn act(&mut self, step: TrailStep) -> Result<(), String> {
        let node = match &step {
            TrailStep::Do(Choice::Node(node)) => Some(*node),
            _ => None,
        };
        // The save of the map the step leaves, kept once the node is gone to.
        let before = node.and_then(|n| self.before(n));
        // A fight node: what its fight needs, read before the step moves the run on.
        let fight = node.filter(|n| {
            self.flow
                .run()
                .and_then(|r| r.map.node(*n))
                .is_some_and(|n| n.kind.fights())
        });
        let pre = fight.map(|n| {
            let run = self.flow.run().expect("a run is in progress");
            (
                run.clone(),
                run.archetype.clone(),
                run.fight_setup(&self.content, n, true),
                run.next_fight_seed(n),
            )
        });
        let Some(run) = self.flow.run_in_progress() else {
            return Ok(());
        };
        match step.apply(&self.content, run) {
            Ok(game) => {
                self.trace(step.clone());
                self.error = None;
                match (fight, game) {
                    (Some(node), Some(game)) => {
                        let (start, archetype, setup, seed) = pre.expect("read above");
                        if let Some(n) = self.flow.run().and_then(|r| r.map.node(node)) {
                            self.bout.set_enemy(n.enemy.clone());
                        }
                        let record = FightRecord::new(&archetype, self.bout.enemy(), seed, &setup);
                        self.keep_gone(before);
                        self.show_fight(Ok(game), record);
                        self.bout.set_start(start, node);
                        self.screen = Screen::Fight;
                    }
                    _ => {
                        self.keep_gone(before);
                        if self.screen.in_run() {
                            self.show_run();
                        }
                    }
                }
                self.keep_since(&step);
                Ok(())
            }
            Err(e) => {
                if fight.is_some() {
                    self.screen = Screen::Map;
                }
                self.error = Some(e.clone());
                Err(e)
            }
        }
    }
}
