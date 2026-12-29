//! Card definitions. Cards are pure data, loaded from RON files in `data/`.

use crate::lang::{Lang, Languages};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

mod effect;
mod fast_hash;
pub use effect::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Monster,
    Spell,
    /// Played from the hand in your turn, in answer too; set, from the next turn on, in either turn. The player's only.
    QuickSpell,
    ContinuousSpell,
    /// Stays in its side's field zone.
    FieldSpell,
    EquipSpell,
    Trap,
    Cortege,
    Effigy,
    Accord,
    Amalgam,
}

impl Kind {
    pub fn is_monster(self) -> bool {
        matches!(
            self,
            Kind::Monster | Kind::Cortege | Kind::Effigy | Kind::Accord | Kind::Amalgam
        )
    }
    pub fn is_vestige(self) -> bool {
        matches!(
            self,
            Kind::Cortege | Kind::Effigy | Kind::Accord | Kind::Amalgam
        )
    }
    pub fn is_spell(self) -> bool {
        matches!(
            self,
            Kind::Spell
                | Kind::QuickSpell
                | Kind::ContinuousSpell
                | Kind::FieldSpell
                | Kind::EquipSpell
        )
    }
}

/// Selects cards. Every field that is set must match.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Filter {
    pub archetype: Option<String>,
    pub race: Option<String>,
    pub monster: bool,
    pub spell: bool,
    /// Continuous spells only.
    pub continuous: bool,
    /// Field spells only.
    pub field_spell: bool,
    pub spell_or_trap: bool,
    pub not_cortege: bool,
    /// Cortege monsters only.
    pub cortege: bool,
    /// Traps only.
    pub trap: bool,
    /// Alternatives: the filter also matches a card that matches one of these
    /// ("a Dirgewrought spell or a Reliquary monster").
    pub or: Vec<Filter>,
}

impl Filter {
    pub fn matches(&self, c: &CardDef) -> bool {
        self.matches_own(c) || self.or.iter().any(|f| f.matches(c))
    }

    /// This filter and its alternatives (for validation).
    pub fn all(&self) -> Vec<&Filter> {
        std::iter::once(self)
            .chain(self.or.iter().flat_map(Filter::all))
            .collect()
    }

    fn matches_own(&self, c: &CardDef) -> bool {
        if let Some(a) = &self.archetype
            && !c.archetypes.iter().any(|x| x == a)
        {
            return false;
        }
        if let Some(r) = &self.race
            && c.race.as_deref() != Some(r.as_str())
        {
            return false;
        }
        if self.monster && !c.kind.is_monster() {
            return false;
        }
        if self.spell && !c.kind.is_spell() {
            return false;
        }
        if self.continuous && c.kind != Kind::ContinuousSpell {
            return false;
        }
        if self.field_spell && c.kind != Kind::FieldSpell {
            return false;
        }
        if self.spell_or_trap && c.kind.is_monster() {
            return false;
        }
        if self.not_cortege && c.kind == Kind::Cortege {
            return false;
        }
        if self.cortege && c.kind != Kind::Cortege {
            return false;
        }
        if self.trap && c.kind != Kind::Trap {
            return false;
        }
        true
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Materials {
    /// Cortege: the Cortege rating to reach (a Cortege material can count as its rating).
    /// Effigy and Amalgam: the number of materials. Accord: the fewest, herald included.
    pub count: u8,
    pub filter: Filter,
    /// Effigy: all materials have the same level (and a level).
    #[serde(default)]
    pub same_level: bool,
    /// At least one material must also match this ("3 monsters including a Cortege").
    #[serde(default)]
    pub with_one: Option<Filter>,
    /// An alternate set of materials ("... or 1 Dirgewrought Cortege").
    #[serde(default)]
    pub or: Option<Box<Materials>>,
}

impl CardDef {
    /// True if one of this card's effects is limited to once per fight.
    pub(crate) fn once_per_fight(&self) -> bool {
        self.effects.iter().any(|e| e.once_per_fight)
    }

    /// The filters of its materials, effects and costs.
    pub fn filters(&self) -> Vec<&Filter> {
        let mut out = Vec::new();
        let mut materials = self.materials.as_ref();
        while let Some(m) = materials {
            out.push(&m.filter);
            out.extend(m.with_one.as_ref());
            materials = m.or.as_deref();
        }
        for e in &self.effects {
            out.extend(e.action.filters());
            out.extend(e.cost.as_ref().and_then(Cost::filter));
        }
        out
    }
}

/// What a card is for: good at it, weak elsewhere. Every player card has one, and `devtools check`
/// holds it to the role's band (`role_bands` in data/balance/balance_rules.ron); enemy cards may go without.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Role {
    /// A body: no effect, or a battle one.
    Beater,
    /// Replaces itself or makes value: search, draw, fuel, revive, summon from the deck, recycle.
    Resource,
    /// Removal or negation, always with a cost.
    Answer,
    /// High DEF, low ATK; may stop attacks.
    Wall,
    /// A trap, or a quick-play spell, that stops an attack.
    Protection,
    /// Field, continuous or equip spell: makes the deck's plan work.
    Enabler,
    /// Stats and an effect, paid by tributes or materials.
    Boss,
}

/// Rarity sets the power budget a card should fit in (see data/balance/balance_rules.ron).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Rarity {
    #[default]
    Common,
    Uncommon,
    Rare,
    /// From one place only, never in a reward pool, never removed from the deck: a deck's key card
    /// (Unfinished Spire, in the starter) or a card one event gives (Black Water).
    Unique,
}

/// Its name and flavor are in `data/lang/<code>/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CardDef {
    pub id: String,
    pub kind: Kind,
    #[serde(default)]
    pub archetypes: Vec<String>,
    #[serde(default)]
    pub race: Option<String>,
    #[serde(default)]
    pub level: u8,
    #[serde(default)]
    pub atk: i32,
    #[serde(default)]
    pub def: i32,
    /// An Accord summon needs exactly one herald among its materials.
    #[serde(default)]
    pub herald: bool,
    #[serde(default)]
    pub cortege_rating: u8,
    /// Monster is summoned in defense position (Sandwarden, Aegis of Hush).
    #[serde(default)]
    pub defense_position: bool,
    /// Enemy only: the monster is set face-down in defense position, until this makes it emerge.
    #[serde(default)]
    pub burrow: Option<Emerge>,
    #[serde(default)]
    pub materials: Option<Materials>,
    #[serde(default, deserialize_with = "effect::effects_list")]
    pub effects: Vec<Effect>,
    #[serde(default)]
    pub role: Option<Role>,
    #[serde(default)]
    pub rarity: Rarity,
    /// Design tag, never shown to the player: the card its class is built around, the plan the other cards serve.
    /// The engine ignores it; `devtools check` wants at least 3 per class, each Uncommon or Rare, the Uncommon
    /// ones weaker than the Rare ones.
    #[serde(default)]
    pub win_condition: bool,
    /// Designed but not playable yet (its effect isn't implemented). Draft cards
    /// can't be put in decks or enemy pools (only in `planned_pools`); `devtools check` lists them.
    #[serde(default)]
    pub draft: bool,
    /// The Unique card this one is an upgrade of (the boss reward, `run/upgrade.rs`): it replaces that card in
    /// the run's deck and can't be had any other way.
    #[serde(default)]
    pub upgrade_of: Option<String>,
    /// A curse (`Unique`, from an event only, `GainCurse`): it only hurts, is never in a pool, a shop, a pick-rate or
    /// a balance number, and is the one Unique card that can be removed from the deck (an event, a rest site).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub curse: bool,
    /// Can't be used as Effigy material (Lullaby Engine).
    #[serde(default)]
    pub no_effigy_material: bool,
    /// Icon file the game window draws on the card (`crates/presenter/assets/icons/<icon>.svg`);
    /// without one it picks an icon from the role, kind or race. The engine ignores it.
    #[serde(default)]
    pub icon: Option<String>,
    /// The card's own picture until it has artwork (instead of `icon`). The engine and the measures ignore it.
    #[serde(default)]
    pub look: Option<Look>,
    /// From `data/enemies/` (set by the loader): it uses all its triggers, and it has no rarity.
    #[serde(skip)]
    pub enemy: bool,
}

/// What tells a card from the others on screen.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// Its picture: a file of `crates/presenter/assets/icons/`.
    pub icon: String,
    /// A small icon over the picture's corner: what the card does.
    pub mark: String,
    /// The picture's color, a name of `presenter/src/tint.rs`: its family.
    pub tint: String,
}

/// All known cards. Cards are referred to by their index (`CardId`).
pub type CardId = usize;

#[derive(Debug, Clone, Default)]
pub struct Registry {
    /// Shared by every copy (a fight, an imagined one); `edit` copies them first.
    pub cards: Arc<Vec<CardDef>>,
    /// The names of the cards, and of everything else.
    pub languages: Arc<Languages>,
    by_id: Arc<HashMap<String, CardId, fast_hash::FnvBuild>>,
}

impl Registry {
    pub fn insert(&mut self, d: CardDef) -> Result<CardId, String> {
        if self.by_id.contains_key(&d.id) {
            return Err(format!("duplicate card id '{}'", d.id));
        }
        Arc::make_mut(&mut self.by_id).insert(d.id.clone(), self.cards.len());
        Arc::make_mut(&mut self.cards).push(d);
        Ok(self.cards.len() - 1)
    }

    /// A card to change, in this copy of the registry only.
    pub fn edit(&mut self, c: CardId) -> &mut CardDef {
        &mut Arc::make_mut(&mut self.cards)[c]
    }

    pub fn find(&self, id: &str) -> Option<CardId> {
        self.by_id.get(id).copied()
    }

    pub fn id(&self, id: &str) -> CardId {
        *self
            .by_id
            .get(id)
            .unwrap_or_else(|| panic!("unknown card id: {id}"))
    }

    pub fn get(&self, c: CardId) -> &CardDef {
        &self.cards[c]
    }

    /// The card's English name, for the log.
    pub fn name(&self, c: CardId) -> &str {
        self.languages.card_name(Lang::En, &self.cards[c].id)
    }
}
