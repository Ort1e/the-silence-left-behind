//! Where the player stands, for the picture behind a screen's words (`crate::scene`).

use crate::Session;
use duel_core::content::EventDef;
use duel_core::run::{EventState, Run};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SceneView {
    /// What the picture shows: an event's, a boss's or a moment's id (`crate::scene`).
    pub id: String,
    /// The biome's id.
    pub biome: String,
    /// Pages turned: 0 on the first one.
    pub depth: usize,
}

impl SceneView {
    /// The picture of a boss or a moment, in the biome of the run; outside a run, in the boss's own.
    pub fn of(s: &Session, id: &str) -> SceneView {
        let biome = match s.flow.run() {
            Some(r) => s.content.biome(r.biome),
            None => {
                let mut all = (0..).map_while(|i| s.content.biome(i));
                all.find(|b| b.bosses.iter().any(|boss| boss == id))
            }
        };
        SceneView {
            id: id.to_owned(),
            biome: biome.map(|b| b.id.clone()).unwrap_or_default(),
            depth: 0,
        }
    }

    pub(super) fn of_event(
        s: &Session,
        run: &Run,
        (event, state): (&EventDef, &EventState),
    ) -> SceneView {
        let biome = s.content.biome(run.biome);
        SceneView {
            id: event.id.clone(),
            biome: biome.map(|b| b.id.clone()).unwrap_or_default(),
            depth: event.depth(state.page.as_deref()),
        }
    }
}
