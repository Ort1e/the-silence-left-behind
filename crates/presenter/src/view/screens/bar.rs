//! What the run is at, as the RunBar says it.

use crate::Session;
use crate::text::Hud;

/// The figures of the run.
pub struct RunBarView {
    pub life: String,
    pub floor: String,
    pub shards: String,
    pub relics: String,
    pub powers: String,
    /// The Traveler button, with the points waiting.
    pub traveler: String,
}

impl RunBarView {
    pub fn of(s: &Session) -> Option<RunBarView> {
        let run = s.flow.run()?;
        let n = (run.floors_cleared() + 1).min(run.map.floors.len());
        let biome = s.content.biome(run.biome);
        let biome = biome.map_or(String::new(), |b| {
            s.content.biome_name(s.lang(), b).to_owned()
        });
        Some(RunBarView {
            life: s.say(Hud::BarLife {
                life: run.start_life,
                max: run.max_life(&s.content),
            }),
            floor: s.say(Hud::BarFloor { n, biome }),
            shards: s.say(Hud::Shards { n: run.shards }),
            relics: s.say(Hud::RelicsCount {
                n: run.relics.len(),
            }),
            powers: s.say(Hud::PowersCount {
                n: run.powers.len(),
            }),
            traveler: s.say(match run.stats.points {
                0 => Hud::Traveler,
                n => Hud::TravelerPoints { n },
            }),
        })
    }
}
