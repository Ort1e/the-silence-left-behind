//! What a fight is worth to the player when their next turn starts, in ATK points. First guesses, checked against the
//! greedy bot (`docs/BALANCE.md`, the bots).

use crate::card::{Action, CardId, Cost, Filter, Kind, Trigger};
use crate::game::{Game, Outcome, Who};

/// A won fight: above what any board is worth, not so far above that a small chance of it beats everything.
pub(super) const WON: f64 = 20_000.0;
/// A life point above `LOW_LIFE`, and below it.
const LIFE: f64 = 0.5;
const LAST_LIFE: f64 = 1.0;
const LOW_LIFE: f64 = 3000.0;
/// Part of its DEF a defense-position monster is worth.
const DEFENSE: f64 = 0.5;
/// Part of its worth an enemy monster keeps when the player can beat it in their turn.
const BEATABLE: f64 = 0.5;
const CONTINUOUS_SPELL: f64 = 1500.0;
const HAND_CARD: f64 = 700.0;
const EXTRA_CARD: f64 = 200.0;
/// A graveyard card that can still be banished, for its own effect or by another card.
const GRAVEYARD_EFFECT: f64 = 400.0;
const ENERGY: f64 = 100.0;
/// The deck's last cards: fatigue comes after them.
const THIN_DECK: usize = 4;
const THIN_DECK_CARD: f64 = 200.0;

/// The weights a bot experiment can change (`planner_gate`). The defaults are the ones the planner plays with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weights {
    /// A face-down spell or trap.
    pub set_card: f64,
    /// Times the worth of the player's own life, and of the enemy's.
    pub own_life: f64,
    pub enemy_life: f64,
    /// A monster in the player's banished pile.
    pub banished: f64,
    /// A counter on the player's face-up spells.
    pub counter: f64,
}

impl Default for Weights {
    fn default() -> Self {
        Weights {
            set_card: 600.0,
            own_life: 1.0,
            enemy_life: 1.0,
            banished: 0.0,
            counter: 0.0,
        }
    }
}

pub(super) fn of(g: &Game, w: &Weights) -> f64 {
    match g.outcome {
        Some(Outcome::Won) => return WON,
        Some(Outcome::Lost) => return -WON,
        None => {}
    }
    life(g.board.player.life_points) * w.own_life - life(g.board.enemy.life_points) * w.enemy_life
        + board(g, w)
        + cards(g)
        + kept(g, w)
}

/// What the default weights leave out: banished monsters and counters.
fn kept(g: &Game, w: &Weights) -> f64 {
    let banished = g.board.player.banished.iter();
    let monsters = banished.filter(|&&c| g.card(c).kind == Kind::Monster);
    let spells = g.board.player.spell_traps.iter().flatten();
    let counters: u32 = spells.map(|s| s.counters).sum();
    monsters.count() as f64 * w.banished + f64::from(counters) * w.counter
}

fn life(points: i32) -> f64 {
    let p = f64::from(points.max(0));
    p * LIFE + p.min(LOW_LIFE) * (LAST_LIFE - LIFE)
}

/// A monster's worth on the field, and what it takes to beat it.
fn body(g: &Game, w: Who, zone: usize) -> Option<(f64, i32)> {
    let m = g.side(w).monsters[zone].as_ref()?;
    Some(if m.attack_position {
        let atk = g.atk(w, zone);
        (f64::from(atk), atk)
    } else {
        let def = g.def(w, zone);
        (f64::from(def) * DEFENSE, def)
    })
}

fn board(g: &Game, w: &Weights) -> f64 {
    let zones = 0..g.rules.zones;
    let strongest = zones
        .clone()
        .filter(|&z| matches!(&g.board.player.monsters[z], Some(m) if m.attack_position))
        .map(|z| g.atk(Who::Player, z))
        .max()
        .unwrap_or(0);
    let mine: f64 = zones
        .clone()
        .filter_map(|z| body(g, Who::Player, z))
        .map(|(worth, _)| worth)
        .sum();
    let theirs: f64 = zones
        .filter_map(|z| body(g, Who::Enemy, z))
        .map(|(worth, wall)| {
            if wall < strongest {
                worth * BEATABLE
            } else {
                worth
            }
        })
        .sum();
    let back = back_row(g, Who::Player, w) - back_row(g, Who::Enemy, w);
    mine - theirs + back
}

fn back_row(g: &Game, who: Who, w: &Weights) -> f64 {
    let side = g.side(who);
    let set = side.spell_traps.iter().flatten().filter(|s| s.face_down);
    let up = side
        .face_up_spells()
        .filter(|s| g.card(s.card).kind != Kind::EquipSpell);
    set.count() as f64 * w.set_card + up.count() as f64 * CONTINUOUS_SPELL
}

fn cards(g: &Game) -> f64 {
    let p = &g.board.player;
    let fuel = fuel(g);
    let missing = THIN_DECK.saturating_sub(p.deck.len());
    let fatigue = f64::from(p.fatigue) * f64::from(g.rules.fatigue_damage);
    p.hand.len() as f64 * HAND_CARD
        + p.vestiges.len() as f64 * EXTRA_CARD
        + fuel as f64 * GRAVEYARD_EFFECT
        + f64::from(p.energy) * ENERGY
        - missing as f64 * THIN_DECK_CARD
        - fatigue
}

/// The graveyard cards still of use: one with an effect to banish itself for, or one the player's own cards can banish
/// (as a cost or an effect), whether it acts when banished or only pays.
fn fuel(g: &Game) -> usize {
    let p = &g.board.player;
    let monsters = p.monsters.iter().flatten().map(|m| m.card);
    let back = p.spell_traps.iter().flatten().map(|s| s.card);
    let own = [&p.hand, &p.deck, &p.graveyard, &p.vestiges];
    let own = own.into_iter().flatten().copied();
    let wanted: Vec<&Filter> = own
        .chain(monsters)
        .chain(back)
        .flat_map(|c| &g.card(c).effects)
        .filter_map(|e| match (&e.cost, &e.action) {
            (Some(Cost::Banish { filter, .. }), _) => Some(filter),
            (_, Action::BanishFromOwnGraveyard(filter)) => Some(filter),
            _ => None,
        })
        .collect();
    let useful = |c: &&CardId| {
        let d = g.card(**c);
        let mut effects = d.effects.iter();
        effects.any(|e| e.trigger == Trigger::BanishFromGraveyard)
            || wanted.iter().any(|f| f.matches(d))
    };
    p.graveyard.iter().filter(useful).count()
}
