//! What a fight shows now, as an `Expect` with every fact filled: the values a board check starts from.

use crate::game::Phase;
use crate::scenario::{End, Expect, PhaseName, Seen};
use crate::{CardId, Game, Outcome, Who};

fn ids(g: &Game, cards: impl Iterator<Item = CardId>) -> Vec<String> {
    cards.map(|c| g.reg.get(c).id.clone()).collect()
}

fn seen(g: &Game, w: Who) -> Seen {
    let s = g.side(w);
    let monsters = || {
        s.monsters
            .iter()
            .enumerate()
            .filter_map(|(z, m)| Some((z, m.as_ref()?)))
    };
    // `atk` and `def` name a monster by its id: the first of that id is the one checked.
    let (mut atk, mut def) = (Vec::<(String, i32)>::new(), Vec::new());
    for (z, m) in monsters() {
        let id = &g.reg.get(m.card).id;
        if !atk.iter().any(|(known, _)| known == id) {
            atk.push((id.clone(), g.atk(w, z)));
            def.push((id.clone(), g.def(w, z)));
        }
    }
    let defense = monsters().filter(|(_, m)| !m.attack_position);
    let face_down = monsters().filter(|(_, m)| m.face_down);
    let negated = monsters().filter(|(_, m)| m.negated);
    let spell_traps = s.spell_traps.iter().flatten().chain(&s.field_spell);
    Seen {
        hand: Some(ids(g, s.hand.iter().copied())),
        hand_size: Some(s.hand.len()),
        monsters: Some(ids(g, monsters().map(|(_, m)| m.card))),
        defense: Some(ids(g, defense.map(|(_, m)| m.card))),
        face_down: Some(ids(g, face_down.map(|(_, m)| m.card))),
        negated: Some(ids(g, negated.map(|(_, m)| m.card))),
        atk,
        def,
        spell_traps: Some(ids(g, spell_traps.map(|s| s.card))),
        graveyard: Some(ids(g, s.graveyard.iter().copied())),
        banished: Some(ids(g, s.banished.iter().copied())),
        deck_size: Some(s.deck.len()),
        life: Some(s.life_points),
        fatigue: Some(s.fatigue),
        // Only the player has power energy.
        energy: (w == Who::Player).then_some(s.energy),
    }
}

/// Every fact of the fight as it is. `power` is `None` without one in the loadout.
pub fn observe(g: &Game) -> Expect {
    Expect {
        player: seen(g, Who::Player),
        enemy: seen(g, Who::Enemy),
        turn: Some(g.turn),
        phase: Some(match g.phase() {
            Phase::Start => PhaseName::Start,
            Phase::Main => PhaseName::Main,
            Phase::Battle => PhaseName::Battle,
        }),
        window: Some(g.queue.window.is_some()),
        links: g.links(),
        prompt: Some(g.queue.prompt.is_some()),
        power: g.current_power().map(|p| p.id.clone()),
        outcome: Some(match g.outcome {
            Some(Outcome::Won) => End::Won,
            Some(Outcome::Lost) => End::Lost,
            None => End::Going,
        }),
    }
}
