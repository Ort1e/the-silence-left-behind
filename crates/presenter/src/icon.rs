//! The icons (game-icons.net, CC BY 3.0, see `assets/CREDITS.md`), embedded in the binary so a
//! release build needs only `data/` next to it. A front end draws `svg()` tinted to any color.

use duel_core::Zone;
use duel_core::card::{CardDef, Kind, Role};
use duel_core::run::NodeKind;

macro_rules! icons {
    ($($variant:ident => $file:literal),* $(,)?) => {
        /// One SVG of `assets/icons/`.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
        pub enum Icon {
            #[default]
            $($variant),*
        }

        impl Icon {
            pub const ALL: &[Icon] = &[$(Icon::$variant),*];

            /// File name without `.svg`, as cards name it in their `icon` field.
            pub fn name(self) -> &'static str {
                match self {
                    $(Icon::$variant => $file),*
                }
            }

            /// The white SVG file.
            pub fn svg(self) -> &'static [u8] {
                match self {
                    $(Icon::$variant => include_bytes!(concat!("../assets/icons/", $file, ".svg"))),*
                }
            }
        }
    };
}

icons! {
    Uncertainty => "uncertainty",
    // Card families and races.
    Fist => "fist",
    MagicSwirl => "magic-swirl",
    WolfTrap => "wolf-trap",
    Portal => "portal",
    Gears => "gears",
    SpartanHelmet => "spartan-helmet",
    // Roles, and spare ones a card can name in its `icon` field.
    Sprout => "sprout",
    TwoShadows => "two-shadows",
    MagnifyingGlass => "magnifying-glass",
    Interdiction => "interdiction",
    ShieldReflect => "shield-reflect",
    Cycle => "cycle",
    Key => "key",
    BurningEmbers => "burning-embers",
    Cog => "cog",
    Crown => "crown",
    Punch => "punch",
    BrokenSkull => "broken-skull",
    FireRay => "fire-ray",
    // Stats and badges.
    Broadsword => "broadsword",
    Shield => "shield",
    FlatStar => "flat-star",
    LinkedRings => "linked-rings",
    Sun => "sun",
    CrossedChains => "crossed-chains",
    // Bars, piles and the map.
    Hearts => "hearts",
    PowerLightning => "power-lightning",
    Stack => "stack",
    CardJoker => "card-joker",
    Tombstone => "tombstone",
    Vortex => "vortex",
    CrossedSwords => "crossed-swords",
    CrownedSkull => "crowned-skull",
    LockedChest => "locked-chest",
    Hourglass => "hourglass",
    // The parts of every screen (`docs/design/ui/system.md` section 5).
    ReturnArrow => "return-arrow",
    CheckMark => "check-mark",
    HamburgerMenu => "hamburger-menu",
    CardPick => "card-pick",
    ScrollUnfurled => "scroll-unfurled",
    HazardSign => "hazard-sign",
    HeartPlus => "heart-plus",
    Stairs => "stairs",
    Help => "help",
    Gems => "gems",
    StarSwirl => "star-swirl",
    CheckedShield => "checked-shield",
    // The event scenes (`scene/`).
    Ticket => "ticket",
    Well => "well",
    TheaterCurtains => "theater-curtains",
    DungeonGate => "dungeon-gate",
    CampingTent => "camping-tent",
    WaterFountain => "water-fountain",
    OldLantern => "old-lantern",
    Hanger => "hanger",
    MusicalScore => "musical-score",
    Campfire => "campfire",
    FireBowl => "fire-bowl",
    StonePile => "stone-pile",
    SwordInStone => "sword-in-stone",
    EvilTree => "evil-tree",
    MirrorMirror => "mirror-mirror",
    OpenBook => "open-book",
    CandleHolder => "candle-holder",
    PineTree => "pine-tree",
    Violin => "violin",
    Rabbit => "rabbit",
    DigHole => "dig-hole",
    RuneStone => "rune-stone",
    StagHead => "stag-head",
    FloorHatch => "floor-hatch",
    DualityMask => "duality-mask",
    Gloves => "gloves",
    DominoMask => "domino-mask",
    Person => "person",
    // The player cards' own pictures and marks (`icon`, `icon_mark` in their data).
    AlarmClock => "alarm-clock",
    AxeInStump => "axe-in-stump",
    Bagpipes => "bagpipes",
    Barrier => "barrier",
    BoneGnawer => "bone-gnawer",
    Breastplate => "breastplate",
    BurningBook => "burning-book",
    CandleFlame => "candle-flame",
    CandleLight => "candle-light",
    Candles => "candles",
    Clockwork => "clockwork",
    Cobweb => "cobweb",
    Coffin => "coffin",
    DoorHandle => "door-handle",
    DramaMasks => "drama-masks",
    Drum => "drum",
    EntryDoor => "entry-door",
    ExitDoor => "exit-door",
    FamilyTree => "family-tree",
    Gate => "gate",
    Ghost => "ghost",
    GolemHead => "golem-head",
    Gong => "gong",
    Guards => "guards",
    HolyGrail => "holy-grail",
    Hood => "hood",
    JewelCrown => "jewel-crown",
    LanternFlame => "lantern-flame",
    Lever => "lever",
    LockedDoor => "locked-door",
    Log => "log",
    Lungs => "lungs",
    Lyre => "lyre",
    MagicGate => "magic-gate",
    Metronome => "metronome",
    Moon => "moon",
    MusicSpell => "music-spell",
    Mute => "mute",
    NightSleep => "night-sleep",
    Padlock => "padlock",
    PadlockOpen => "padlock-open",
    PauseButton => "pause-button",
    PlantRoots => "plant-roots",
    PrayerBeads => "prayer-beads",
    Quicksand => "quicksand",
    RingingBell => "ringing-bell",
    Rose => "rose",
    RustySword => "rusty-sword",
    SandsOfTime => "sands-of-time",
    ScrollQuill => "scroll-quill",
    ShieldEchoes => "shield-echoes",
    SkeletonKey => "skeleton-key",
    Sleepy => "sleepy",
    Snowflake1 => "snowflake-1",
    SoundWaves => "sound-waves",
    Spade => "spade",
    Spy => "spy",
    StoneBridge => "stone-bridge",
    StoneTower => "stone-tower",
    Sunrise => "sunrise",
    SwapBag => "swap-bag",
    SwordClash => "sword-clash",
    Theater => "theater",
    ThornyVine => "thorny-vine",
    TiedScroll => "tied-scroll",
    TopHat => "top-hat",
    TreeRoots => "tree-roots",
    Trumpet => "trumpet",
    TwoCoins => "two-coins",
    VisoredHelm => "visored-helm",
    WalkingBoot => "walking-boot",
    WaterSplash => "water-splash",
    WaveCrest => "wave-crest",
    WizardFace => "wizard-face",
    WizardStaff => "wizard-staff",
    WoodenChair => "wooden-chair",
    // The pieces of gear (`data/generic.ron`).
    WoodStick => "wood-stick",
    Poncho => "poncho",
    SleevelessJacket => "sleeveless-jacket",
    Daisy => "daisy",
    PlainDagger => "plain-dagger",
    Boots => "boots",
    TreasureMap => "treasure-map",
    QuillInk => "quill-ink",
    Shirt => "shirt",
    GClef => "g-clef",
    Cape => "cape",
    Shouting => "shouting",
    Gavel => "gavel",
    CarnivalMask => "carnival-mask",
    Ring => "ring",
    Raven => "raven",
    Drop => "drop",
}

impl Icon {
    pub fn from_name(name: &str) -> Option<Icon> {
        Icon::ALL.iter().copied().find(|i| i.name() == name)
    }

    /// The picture of the card's `look`, else its own `icon`, else one for its role, else for its race or family.
    pub fn for_card(d: &CardDef) -> Icon {
        let own = d
            .look
            .as_ref()
            .map(|l| l.icon.as_str())
            .or(d.icon.as_deref());
        if let Some(i) = own.and_then(Icon::from_name) {
            return i;
        }
        if let Some(role) = d.role {
            return Icon::for_role(role);
        }
        match (d.kind, d.race.as_deref()) {
            (_, Some("machine")) => Icon::Gears,
            (_, Some("beast_warrior")) => Icon::SpartanHelmet,
            (Kind::Monster, _) => Icon::Fist,
            (Kind::FieldSpell, _) => Icon::for_zone(Zone::Field),
            (Kind::Spell | Kind::QuickSpell | Kind::ContinuousSpell | Kind::EquipSpell, _) => {
                Icon::MagicSwirl
            }
            (Kind::Trap, _) => Icon::WolfTrap,
            (Kind::Cortege | Kind::Effigy | Kind::Accord | Kind::Amalgam, _) => Icon::Portal,
        }
    }

    pub fn for_role(r: Role) -> Icon {
        match r {
            Role::Beater => Icon::Punch,
            Role::Resource => Icon::Cycle,
            Role::Answer => Icon::BrokenSkull,
            Role::Wall => Icon::Shield,
            Role::Protection => Icon::ShieldReflect,
            Role::Enabler => Icon::Key,
            Role::Boss => Icon::Crown,
        }
    }

    /// Faint mark of an empty zone.
    pub fn for_zone(z: Zone) -> Icon {
        match z {
            Zone::Monster(_) => Icon::Fist,
            Zone::SpellTrap(_) => Icon::MagicSwirl,
            Zone::Field => Icon::Sun,
        }
    }

    pub fn for_node(k: NodeKind) -> Icon {
        match k {
            NodeKind::Fight => Icon::CrossedSwords,
            NodeKind::Elite => Icon::BrokenSkull,
            NodeKind::Chest => Icon::LockedChest,
            NodeKind::Event => Icon::Uncertainty,
            NodeKind::Rest => Icon::Hearts,
            NodeKind::Reminder => Icon::Hourglass,
            NodeKind::Boss => Icon::CrownedSkull,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Icon;

    #[test]
    fn every_icon_file_is_in_the_enum() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/icons");
        for f in std::fs::read_dir(&dir).expect("assets/icons") {
            let name = f
                .expect("dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
            let stem = name.strip_suffix(".svg").expect("only .svg files");
            assert!(
                Icon::from_name(stem).is_some(),
                "{name} is not in the Icon enum"
            );
        }
    }
}
