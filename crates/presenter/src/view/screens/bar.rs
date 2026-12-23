//! What the run is at, as the RunBar says it.

use crate::Session;
use crate::text::Hud;

/// The figures of the run; `_short` for a narrow screen.
pub struct RunBarView {
    pub life: String,
    pub life_short: String,
    pub floor: String,
    pub floor_short: String,
    pub shards: String,
    pub shards_short: String,
    pub relics: String,
    pub powers: String,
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
                max: s.content.rules.player_life_points,
            }),
            life_short: s.say(Hud::Life { n: run.start_life }),
            floor: s.say(Hud::BarFloor { n, biome }),
            floor_short: s.say(Hud::BarFloorShort { n }),
            shards: s.say(Hud::Shards { n: run.shards }),
            shards_short: run.shards.to_string(),
            relics: s.say(Hud::RelicsCount {
                n: run.relics.len(),
            }),
            powers: s.say(Hud::PowersCount {
                n: run.powers.len(),
            }),
        })
    }
}
