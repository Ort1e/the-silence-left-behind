//! What a summon is worth: the ATK it adds to the board, minus what it spends.

use crate::card::{Action, CardDef, CardId, Cost, Filter, Kind, Trigger, Zones};
use crate::game::{Game, Who};

// Weights in ATK points, picked with `devtools sweep` (docs/BALANCE.md): a coarse scan, not a fit.
/// A continuous or field spell the player doesn't have yet pays every turn (Unfinished Spire: +300 ATK each, every turn).
const CONTINUOUS_SPELL: i32 = 3500;
const OTHER_SPELL_TRAP: i32 = 1000;
/// Part of a found card's worth a search is worth, in percent.
const SEARCH_PERCENT: i32 = 50;
const SEND_TO_GRAVEYARD: i32 = 500;
const REMOVAL: i32 = 1000;
const DISCARD: i32 = 300;
/// Part of a life cost counted against what its effect brings, in percent (life points as ATK points).
const LIFE_PERCENT: i32 = 50;
/// A spent monster with a graveyard effect is fuel.
const FUEL: i32 = 500;
/// Beating a monster the rest of the board can't.
const BREAK_THROUGH: i32 = 1000;
/// Part of its DEF a defense-position body is worth, in percent.
const DEFENSE_PERCENT: i32 = 50;

/// A card's worth in the hand, in ATK points. A continuous or field spell the player doesn't have yet
/// pays every turn.
pub(super) fn worth(g: &Game, c: CardId) -> i32 {
    let d = g.card(c);
    if d.kind.is_monster() {
        return d.atk;
    }
    let p = &g.board.player;
    let have = p.hand.contains(&c) || p.on_field(c);
    match d.kind {
        Kind::ContinuousSpell | Kind::FieldSpell if !have => CONTINUOUS_SPELL,
        _ => OTHER_SPELL_TRAP,
    }
}

/// The ATK a card would have on the player's field now (continuous boosts included).
fn field_atk(g: &Game, c: CardId) -> i32 {
    let d = g.card(c);
    let p = &g.board.player;
    let boosts: i32 = p
        .face_up_spells()
        .flat_map(|s| &g.card(s.card).effects)
        .map(|e| match &e.action {
            Action::BoostAtk { filter, amount } | Action::BoostAllAtk { filter, amount }
                if filter.matches(d) =>
            {
                *amount
            }
            _ => 0,
        })
        .sum();
    d.atk + boosts
}

fn has_graveyard_effect(d: &CardDef) -> bool {
    d.effects
        .iter()
        .any(|e| e.trigger == Trigger::BanishFromGraveyard)
}

/// True if an enemy card in `zones` can be destroyed or banished.
pub(super) fn enemy_has(g: &Game, zones: Zones) -> bool {
    let e = &g.board.enemy;
    let monster = e.monsters.iter().any(Option::is_some);
    let spell_trap = e
        .spell_traps
        .iter()
        .chain([&e.field_spell])
        .any(Option::is_some);
    match zones {
        Zones::Any => monster || spell_trap,
        Zones::Monster => monster,
        Zones::SpellTrap => spell_trap,
        Zones::FaceDown => {
            e.spell_traps.iter().flatten().any(|s| s.face_down)
                || e.monsters.iter().flatten().any(|m| m.face_down)
        }
    }
}

/// The on-summon effects of a card, in ATK points: what they find, or 0 with no target.
fn summon_effects(g: &Game, c: CardId) -> i32 {
    let in_deck = |f: &Filter| -> Option<i32> {
        g.board
            .player
            .deck
            .iter()
            .filter(|&&x| f.matches(g.card(x)))
            .map(|&x| worth(g, x))
            .max()
    };
    let one = |a: &Action| -> i32 {
        match a {
            Action::SearchDeck(f) | Action::SetFromDeck(f) => {
                in_deck(f).map_or(0, |v| v * SEARCH_PERCENT / 100)
            }
            Action::SendFromDeckToGraveyard(f) => in_deck(f).map_or(0, |_| SEND_TO_GRAVEYARD),
            Action::DestroyCards { zones, .. }
            | Action::DestroyAll { zones }
            | Action::BanishCards { zones } => {
                if enemy_has(g, *zones) {
                    REMOVAL
                } else {
                    0
                }
            }
            Action::BurnOnBattleDestroy(n) => *n,
            _ => 0,
        }
    };
    g.card(c)
        .effects
        .iter()
        .filter(|e| e.trigger == Trigger::OnSummon)
        .map(|e| {
            let found = match &e.action {
                Action::OneOf(list) => list.iter().map(one).max().unwrap_or(0),
                a => one(a),
            };
            match &e.cost {
                // The discard is paid from the hand: no card, no effect.
                Some(Cost::Discard { .. }) if g.board.player.hand.is_empty() => 0,
                Some(Cost::Mill { count }) => {
                    let left = g.board.player.deck.len();
                    if left < g.mill_amount(Who::Player, *count).into() {
                        0
                    } else {
                        found
                    }
                }
                Some(Cost::Discard { .. }) => (found - DISCARD).max(0),
                // Life spent is life the run doesn't get back: worth some ATK, and none can't be paid.
                Some(Cost::Life(n)) => {
                    let n = g.life_cost(Who::Player, *n);
                    if g.board.player.life_points <= n {
                        0
                    } else {
                        (found - n * LIFE_PERCENT / 100).max(0)
                    }
                }
                _ => found,
            }
        })
        .sum()
}

/// True if this ATK beats an enemy monster that no player monster beats.
fn breaks_through(g: &Game, atk: i32) -> bool {
    let z = g.rules.zones;
    let best = (0..z)
        .filter(|&i| {
            g.board.player.monsters[i]
                .as_ref()
                .is_some_and(|m| m.attack_position)
        })
        .map(|i| g.atk(Who::Player, i))
        .max()
        .unwrap_or(0);
    (0..z).any(|i| {
        let wall = super::wall(g, i);
        g.board.enemy.monsters[i].is_some() && wall >= best && wall < atk
    })
}

/// What summoning `c` gains, in ATK points. `spent`: the player's monster zones it uses up.
/// `attached`: they stay under it (Effigy) instead of going to the graveyard.
pub(super) fn gain(g: &Game, c: CardId, spent: &[usize], attached: bool) -> i32 {
    let monsters = &g.board.player.monsters;
    let mut lost = 0;
    for &z in spent {
        let Some(m) = &monsters[z] else { continue };
        // Spending a copy of the same card goes round in circles.
        if m.card == c {
            return -10_000;
        }
        if m.attack_position {
            lost += g.atk(Who::Player, z);
        }
        if !attached && has_graveyard_effect(g.card(m.card)) {
            lost -= FUEL;
        }
    }
    let atk = field_atk(g, c);
    let body = if g.card(c).defense_position {
        g.card(c).def * DEFENSE_PERCENT / 100
    } else {
        atk
    };
    let wall = if !spent.is_empty() && breaks_through(g, atk) {
        BREAK_THROUGH
    } else {
        0
    };
    body - lost + summon_effects(g, c) + wall
}
