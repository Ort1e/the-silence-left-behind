//! Scenario text written from a fight: a move as a file writes it, a side as a board, what a side shows as an
//! `Expect`. Used by the drafts (`tests/scenarios/drafts.rs`) and the workshop's scenario editor; `typed.rs` writes
//! a step or an `Expect` from its typed value, `observe.rs` the `Expect` of everything a fight shows.

use crate::scenario::{Aim, ScenarioMove};
use crate::{CardId, Game, Who};
use std::fmt::Write;

mod observe;
mod typed;
pub use observe::observe;
pub use typed::{names, pairs, ron_pool, ron_step};

fn aim(t: &Option<Aim>) -> String {
    match t {
        None => String::new(),
        Some(Aim::Own(c)) => format!("target: Own({c:?})"),
        Some(Aim::Enemy(c)) => format!("target: Enemy({c:?})"),
        Some(Aim::EnemyField) => "target: EnemyField".into(),
        Some(Aim::Card(c)) => format!("target: Card({c:?})"),
    }
}

/// A move as a scenario file writes it.
pub fn ron_move(m: &ScenarioMove) -> String {
    let with = |head: String, t: &Option<Aim>| match aim(t) {
        a if a.is_empty() => head,
        a => format!("{head}, {a}"),
    };
    match m {
        ScenarioMove::Summon {
            card,
            tributes,
            defense,
        } => {
            let position = if *defense { ", defense: true" } else { "" };
            let tributes = match tributes.as_slice() {
                [] => String::new(),
                t => format!(", tributes: {}", names(t)),
            };
            format!("Summon(card: {card:?}{tributes}{position})")
        }
        ScenarioMove::Spell { card, target } => {
            format!("Spell({})", with(format!("card: {card:?}"), target))
        }
        ScenarioMove::Set(c) => format!("Set({c:?})"),
        ScenarioMove::Graveyard { card, target } => {
            format!("Graveyard({})", with(format!("card: {card:?}"), target))
        }
        ScenarioMove::Cortege { card, materials } => {
            format!("Cortege(card: {card:?}, materials: {})", names(materials))
        }
        ScenarioMove::Effigy { card, materials } => {
            format!("Effigy(card: {card:?}, materials: {})", names(materials))
        }
        ScenarioMove::Effect { card, target } => {
            format!("Effect({})", with(format!("card: {card:?}"), target))
        }
        ScenarioMove::Power { target } => format!("Power({})", aim(target)),
        ScenarioMove::NextPower(p) => format!("NextPower({p:?})"),
        ScenarioMove::Attack { attacker, target } => match target {
            Some(t) => format!("Attack(attacker: {attacker:?}, target: {t:?})"),
            None => format!("Attack(attacker: {attacker:?})"),
        },
        ScenarioMove::Position(c) => format!("Position({c:?})"),
        ScenarioMove::Discard(c) => format!("Discard({c:?})"),
        ScenarioMove::EndTurn => "EndTurn".into(),
        ScenarioMove::Trap(c) => format!("Trap({c:?})"),
        ScenarioMove::TrapAt { card, target } => {
            let target = Some(target.clone());
            format!("TrapAt({})", with(format!("card: {card:?}"), &target))
        }
        ScenarioMove::Pass => "Pass".into(),
        ScenarioMove::Use { card: None, target } => format!("Use({})", aim(target)),
        ScenarioMove::Use {
            card: Some(card),
            target,
        } => format!("Use({})", with(format!("card: {card:?}"), target)),
        ScenarioMove::Decline => "Decline".into(),
        ScenarioMove::Pick(c) => format!("Pick({c:?})"),
        ScenarioMove::Pay(c) => format!("Pay({c:?})"),
        ScenarioMove::Choose(i) => format!("Choose({i})"),
        ScenarioMove::PayWith(c) => format!("PayWith({c:?})"),
        ScenarioMove::Recycle(c) => format!("Recycle({c:?})"),
        ScenarioMove::StopRecycling => "StopRecycling".into(),
        ScenarioMove::SummonPosition { card, defense } => {
            format!("SummonPosition(card: {card:?}, defense: {defense})")
        }
    }
}

pub fn list(g: &Game, cards: impl Iterator<Item = CardId>) -> String {
    let ids: Vec<String> = cards.map(|c| format!("{:?}", g.reg.get(c).id)).collect();
    format!("[{}]", ids.join(", "))
}

pub fn side(g: &Game, w: Who) -> String {
    let s = g.side(w);
    let monsters = |attack: bool, face_down: bool| {
        list(
            g,
            s.monsters
                .iter()
                .flatten()
                .filter(move |m| m.attack_position == attack && m.face_down == face_down)
                .map(|m| m.card),
        )
    };
    let spells = |face_down: bool| {
        list(
            g,
            s.spell_traps
                .iter()
                .flatten()
                .filter(move |st| st.face_down == face_down)
                .map(|st| st.card),
        )
    };
    let mut out = String::from("(\n");
    let mut field = |k: &str, v: String| {
        let _ = writeln!(out, "            {k}: {v},");
    };
    if w == Who::Player {
        field("hand", list(g, s.hand.iter().copied()));
        field("extra", list(g, s.vestiges.iter().copied()));
        field("deck", list(g, s.deck.iter().copied()));
        field("energy", s.energy.to_string());
    }
    field("monsters", monsters(true, false));
    field("defense", monsters(false, false));
    field("face_down", monsters(false, true));
    field("spells", spells(false));
    field("set", spells(true));
    if let Some(f) = &s.field_spell {
        field("field", format!("{:?}", g.reg.get(f.card).id));
    }
    field("graveyard", list(g, s.graveyard.iter().copied()));
    field("banished", list(g, s.banished.iter().copied()));
    field("life", s.life_points.to_string());
    out.push_str("        )");
    out
}

/// What the fight shows after the move, as an `Expect`.
pub fn seen(g: &Game, w: Who) -> String {
    let s = g.side(w);
    let sts = s.spell_traps.iter().flatten().chain(&s.field_spell);
    format!(
        "(monsters: {}, spell_traps: {}, graveyard: {}, banished: {}, life: {})",
        list(g, s.monsters.iter().flatten().map(|m| m.card)),
        list(g, sts.map(|st| st.card)),
        list(g, s.graveyard.iter().copied()),
        list(g, s.banished.iter().copied()),
        s.life_points
    )
}
