//! Loads everything under `data/`:
//!
//! ```text
//! data/
//!   rules.ron                      engine and deck-rule numbers (zones, hand, life points...)
//!   balance/balance.ron            prices of the power score, generated (devtools only)
//!   balance/balance_rules.ron      rarity ranges, level caps, scale (devtools only)
//!   balance/mirror.ron             card values for Mirror Bot, generated
//!   balance/picks-*.ron            pick measures, generated (devtools only; not loaded here)
//!   archetypes/<id>/archetype.ron  starter deck, powers, relics, design doc link
//!   archetypes/<id>/cards.ron      the archetype's cards
//!   enemies/<id>/enemy.ron         life points and the 3 pools
//!   enemies/<id>/cards.ron         the enemy's cards
//!   generic.ron                    generic staples, event cards, generic relics and gear
//!   events.ron                     the run's events
//!   biomes.ron                     the biomes of a run, in order: enemies, bosses, events
//!   help.ron                       the help screen's sections and the scenario behind each line
//!   lang/<code>/text.ron           the sentences of the program
//!   lang/<code>/nouns.ron          archetype tags, races, the nouns of filters
//!   lang/<code>/describe.ron       the phrases of the card text
//!   lang/<code>/help.ron           the words of the help screen
//!   lang/<code>/                   names, flavor and event texts, in the same folders
//! ```
//!
//! Folders starting with `_` (like `_templates`) are ignored.

mod archetype;
mod biome;
mod enemy;
mod event;
mod fingerprint;
mod gear;
mod generic;
mod help;
mod mirror;
mod ranks;
mod relic;
mod rules;
#[cfg(test)]
pub(crate) mod tests;
mod upgrade;
pub(crate) mod words;

pub use archetype::*;
pub use biome::*;
pub use enemy::*;
pub use event::*;
pub use gear::*;
pub use generic::*;
pub use help::*;
pub use mirror::MIRROR_FILE;
pub use ranks::*;
pub use relic::*;
pub use rules::*;
pub use words::{HelpLine, HelpSection};

use crate::card::{CardDef, CardId, Filter, Registry};
use crate::files::{Files, parse};
use crate::lang::{Lang, Languages, Texts};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct Content {
    pub root: PathBuf,
    pub rules: Rules,
    pub cards: Registry,
    pub archetypes: Vec<ArchetypeDef>,
    pub enemies: Vec<EnemyDef>,
    pub events: Vec<EventDef>,
    /// The biomes of a run, in order.
    pub biomes: Vec<BiomeDef>,
    /// The help screen's sections.
    pub help: HelpDef,
    /// The generic relics.
    pub relics: Vec<RelicDef>,
    /// The pieces of gear, and their sets.
    pub gear: Vec<GearDef>,
    pub gear_sets: Vec<GearSet>,
    /// The sentences of the program, in every language.
    pub texts: HashMap<Lang, Texts>,
    /// Which folder each card came from, e.g. "archetypes/dirgewrought".
    pub card_source: HashMap<CardId, String>,
    /// Each card's value by Doctrine then `CardId`, for Mirror Bot (`MIRROR_FILE`).
    pub mirror_scores: BTreeMap<String, Vec<f32>>,
    /// Mirror Bot's win rate by Doctrine, enemy id and stage (`balance/matchups-<doctrine>-planner.ron`): what its path goes by.
    pub matchups: BTreeMap<String, BTreeMap<String, Vec<f64>>>,
    /// A hash of the files play reads (`fingerprint.rs`): a record against Mirror Bot keeps it.
    pub data_hash: u64,
    /// A hash of `mirror_scores`, kept by a record too: the data hash leaves `balance/` out.
    pub scores_hash: u64,
}

/// Path and text of every file of `data/`.
#[cfg(feature = "embedded")]
static EMBEDDED: &[(&str, &str)] = include!(concat!(env!("OUT_DIR"), "/data.rs"));

impl Content {
    /// Where the game data is: `$THE_SILENCE_LEFT_BEHIND_DATA` if set (used by the Nix package), else a
    /// `data/` folder next to the executable (release archives), else the repository's `data/`.
    // Not in a program that holds its data: the path of the repository would be published with it.
    #[cfg(not(feature = "embedded"))]
    pub fn default_dir() -> PathBuf {
        if let Some(dir) = std::env::var_os("THE_SILENCE_LEFT_BEHIND_DATA") {
            return PathBuf::from(dir);
        }
        let beside_exe = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(|d| d.join("data")))
            .filter(|d| d.join("rules.ron").is_file());
        beside_exe.unwrap_or_else(|| Path::new(crate::util::SOURCE).join("../../data"))
    }

    #[cfg(not(feature = "embedded"))]
    pub fn load_default() -> Result<Self, String> {
        Self::load(&Self::default_dir())
    }

    /// The data built into the program.
    #[cfg(feature = "embedded")]
    pub fn load_default() -> Result<Self, String> {
        Self::from_list(EMBEDDED)
    }

    pub fn load(root: &Path) -> Result<Self, String> {
        Self::from_files(&Files::Folder(root.to_path_buf()), root.to_path_buf())
    }

    #[cfg(any(test, feature = "embedded"))]
    pub(crate) fn from_list(files: &[(&str, &str)]) -> Result<Self, String> {
        Self::from_files(&Files::Listed(files), PathBuf::new())
    }

    fn from_files(files: &Files, root: PathBuf) -> Result<Self, String> {
        let mut c = Content {
            root,
            rules: parse(files, "rules.ron")?,
            cards: Registry::default(),
            archetypes: Vec::new(),
            enemies: Vec::new(),
            events: parse(files, "events.ron")?,
            biomes: parse(files, "biomes.ron")?,
            help: parse(files, "help.ron")?,
            relics: Vec::new(),
            gear: Vec::new(),
            gear_sets: Vec::new(),
            texts: HashMap::new(),
            card_source: HashMap::new(),
            mirror_scores: BTreeMap::new(),
            matchups: BTreeMap::new(),
            data_hash: fingerprint::data_hash(files)?,
            scores_hash: 0,
        };
        for kind in ["archetypes", "enemies"] {
            for id in files.subfolders(kind)? {
                let source = format!("{kind}/{id}");
                let cards_file = format!("{source}/cards.ron");
                if files.exists(&cards_file) {
                    let cards = parse(files, &cards_file)?;
                    c.add_cards(cards, &files.name(&cards_file), &source)?;
                }
                if kind == "archetypes" {
                    let mut a: ArchetypeDef = parse(files, &format!("{source}/archetype.ron"))?;
                    a.id = id;
                    c.archetypes.push(a);
                } else {
                    let mut e: EnemyDef = parse(files, &format!("{source}/enemy.ron"))?;
                    e.id = id;
                    c.enemies.push(e);
                }
            }
        }
        let generic: GenericDef = parse(files, "generic.ron")?;
        c.add_cards(generic.staples, &files.name("generic.ron"), GENERIC)?;
        c.relics = generic.relics;
        c.gear = generic.gear;
        c.gear_sets = generic.gear_sets;
        for lang in Lang::ALL {
            let table = parse(files, &lang.file("text.ron"))?;
            c.texts.insert(lang, table);
        }
        c.mirror_scores = mirror::scores(files, &c.cards)?;
        let doctrines: Vec<String> = c.archetypes.iter().map(|a| a.id.clone()).collect();
        c.matchups = mirror::matchups(files, &doctrines)?;
        c.scores_hash = fingerprint::scores_hash(&c.mirror_scores, &c.matchups);
        c.cards.languages = Arc::new(Languages::load(files, &c)?);
        Ok(c)
    }

    fn add_cards(&mut self, defs: Vec<CardDef>, file: &str, source: &str) -> Result<(), String> {
        for mut d in defs {
            d.enemy = source.starts_with("enemies/");
            let added = self.cards.insert(d);
            let id = added.map_err(|e| format!("{file}: {e}"))?;
            self.card_source.insert(id, source.to_owned());
        }
        Ok(())
    }

    pub fn archetype(&self, id: &str) -> Option<&ArchetypeDef> {
        self.archetypes.iter().find(|a| a.id == id)
    }

    pub fn enemy(&self, id: &str) -> Option<&EnemyDef> {
        self.enemies.iter().find(|e| e.id == id)
    }

    /// Expands a deck list into card ids. Panics on unknown ids: run `devtools check` first.
    pub fn expand(&self, list: &[(String, u8)]) -> Vec<CardId> {
        let mut out = Vec::new();
        for (id, n) in list {
            for _ in 0..*n {
                out.push(self.cards.id(id));
            }
        }
        out
    }

    /// Where a card is written: "generic.ron: 'cold_embers'".
    pub fn place(&self, card: CardId) -> String {
        let id = &self.cards.get(card).id;
        match self.card_source.get(&card).map_or("?", String::as_str) {
            GENERIC => format!("generic.ron: '{id}'"),
            source => format!("{source}/cards.ron: '{id}'"),
        }
    }

    /// Every filter of `data/`, without its alternatives (`Filter::all`), and whose it is.
    pub fn filters(&self) -> Vec<(String, &Filter)> {
        let mut out = Vec::new();
        for (card, d) in self.cards.cards.iter().enumerate() {
            out.extend(d.filters().into_iter().map(|f| (self.place(card), f)));
        }
        let mut relics = |file: &str, list| {
            for r in list {
                let r: &RelicDef = r;
                let filter = r.effect.as_ref().and_then(RelicEffect::filter);
                out.extend(filter.map(|f| (format!("{file}: '{}'", r.id), f)));
            }
        };
        relics("generic.ron", &self.relics);
        for a in &self.archetypes {
            relics(&format!("archetypes/{}/archetype.ron", a.id), &a.relics);
        }
        for a in &self.archetypes {
            for p in &a.powers {
                let place = || format!("archetypes/{}/archetype.ron: '{}'", a.id, p.id);
                out.extend(
                    p.every_action()
                        .flat_map(crate::card::Action::filters)
                        .map(|f| (place(), f)),
                );
            }
        }
        out
    }
}
