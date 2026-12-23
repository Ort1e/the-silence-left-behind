//! What the monsters of the Vestiges are summoned with.

use crate::card::Materials;
use crate::lang::Language;
use crate::lang::phrases::{MaterialsPhrase, Monsters};

/// "2 Machines of the same level, or 1 Dirgewrought Cortege".
pub(crate) fn materials_text(l: &Language, m: &Materials) -> String {
    let mut materials = l.say(MaterialsPhrase::Base {
        n: m.count,
        monster: Monsters(&m.filter),
    });
    if m.same_level {
        materials = l.say(MaterialsPhrase::SameLevel { materials });
    }
    if let Some(one) = &m.with_one {
        let monster = Monsters(one);
        materials = l.say(MaterialsPhrase::WithOne { materials, monster });
    }
    if let Some(other) = &m.or {
        materials = l.say(MaterialsPhrase::Or {
            first: materials,
            second: materials_text(l, other),
        });
    }
    materials
}

/// "1 herald and 1 or more non-herald Gleaner monsters, levels adding up to exactly 8".
pub(super) fn accord_text(l: &Language, m: &Materials, level: u8) -> String {
    l.say(MaterialsPhrase::Accord {
        n: m.count.max(2) - 1,
        monster: Monsters(&m.filter),
        level,
    })
}
