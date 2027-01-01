//! A legal action named the way a scenario names a move: by card id, never by index. A scenario's move is found
//! among the legal actions by comparing names, so copies, hand order and zones never matter.

use crate::scenario::{Aim, ScenarioMove};
use crate::{CardId, CostPick, Game, PlayerAction, Prompt, Target, Who};

fn id(g: &Game, c: CardId) -> String {
    g.reg.get(c).id.clone()
}

fn monster_at(g: &Game, w: Who, z: usize) -> String {
    match &g.side(w).monsters[z] {
        Some(m) => id(g, m.card),
        None => format!("<empty monster zone {z}>"),
    }
}

fn spell_trap_at(g: &Game, w: Who, z: usize) -> String {
    match &g.side(w).spell_traps[z] {
        Some(s) => id(g, s.card),
        None => format!("<empty spell/trap zone {z}>"),
    }
}

fn aim(g: &Game, t: Option<Target>) -> Option<Aim> {
    Some(match t? {
        Target::OwnMonster(z) => Aim::Own(monster_at(g, Who::Player, z)),
        Target::EnemyMonster(z) => Aim::Enemy(monster_at(g, Who::Enemy, z)),
        Target::EnemySpellTrap(z) => Aim::Enemy(spell_trap_at(g, Who::Enemy, z)),
        Target::EnemyField => Aim::EnemyField,
        Target::Card(c) => Aim::Card(id(g, c)),
    })
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

fn zones(g: &Game, zs: &[usize]) -> Vec<String> {
    sorted(zs.iter().map(|&z| monster_at(g, Who::Player, z)).collect())
}

/// The name of a legal action of `g`.
pub fn name(g: &Game, a: &PlayerAction) -> ScenarioMove {
    let p = &g.board.player;
    match a {
        PlayerAction::NormalSummon {
            hand,
            tributes,
            defense,
        } => ScenarioMove::Summon {
            card: id(g, p.hand[*hand]),
            tributes: zones(g, tributes),
            defense: *defense,
        },
        PlayerAction::ActivateSpell { hand, target } => ScenarioMove::Spell {
            card: id(g, p.hand[*hand]),
            target: aim(g, *target),
        },
        PlayerAction::SetCard { hand } => ScenarioMove::Set(id(g, p.hand[*hand])),
        PlayerAction::GraveyardEffect { graveyard, choice } => ScenarioMove::Graveyard {
            card: id(g, p.graveyard[*graveyard]),
            target: aim(g, *choice),
        },
        PlayerAction::CortegeSummon { extra, materials } => ScenarioMove::Cortege {
            card: id(g, p.vestiges[*extra]),
            materials: zones(g, materials),
        },
        PlayerAction::EffigySummon { extra, materials } => ScenarioMove::Effigy {
            card: id(g, p.vestiges[*extra]),
            materials: zones(g, materials),
        },
        PlayerAction::MonsterEffect { zone, choice } => ScenarioMove::Effect {
            card: monster_at(g, Who::Player, *zone),
            target: aim(g, *choice),
        },
        PlayerAction::UsePower { choice } => ScenarioMove::Power {
            target: aim(g, *choice),
        },
        PlayerAction::ChoosePower { slot } => ScenarioMove::NextPower(g.powers[*slot].id.clone()),
        PlayerAction::Attack { attacker, target } => ScenarioMove::Attack {
            attacker: monster_at(g, Who::Player, *attacker),
            target: target.map(|z| monster_at(g, Who::Enemy, z)),
        },
        PlayerAction::ChangePosition { zone } => {
            ScenarioMove::Position(monster_at(g, Who::Player, *zone))
        }
        PlayerAction::Discard { hand } => ScenarioMove::Discard(id(g, p.hand[*hand])),
        PlayerAction::EndTurn => ScenarioMove::EndTurn,
        PlayerAction::ActivateSet { zone, choice } => {
            let card = spell_trap_at(g, Who::Player, *zone);
            match aim(g, *choice) {
                None => ScenarioMove::Trap(card),
                Some(target) => ScenarioMove::TrapAt { card, target },
            }
        }
        PlayerAction::Pass => ScenarioMove::Pass,
        PlayerAction::ActivateTrigger { index, target } => ScenarioMove::Use {
            card: match &g.queue.prompt {
                Some(Prompt::Trigger { waiting }) if waiting.len() > 1 => {
                    Some(id(g, waiting[*index].card))
                }
                _ => None,
            },
            target: aim(g, *target),
        },
        PlayerAction::DeclineTrigger => ScenarioMove::Decline,
        PlayerAction::Pick { card } => ScenarioMove::Pick(id(g, *card)),
        PlayerAction::DiscardCost { hand } => ScenarioMove::Pay(id(g, p.hand[*hand])),
        PlayerAction::Choose { option } => ScenarioMove::Choose(*option),
        PlayerAction::PayCost { pick } => ScenarioMove::PayWith(match *pick {
            CostPick::Card(c) => id(g, c),
            CostPick::Zone(z) => monster_at(g, Who::Player, z),
        }),
        PlayerAction::Recycle { card } => ScenarioMove::Recycle(id(g, *card)),
        PlayerAction::StopRecycling => ScenarioMove::StopRecycling,
        PlayerAction::SummonPosition { defense } => summon_position(g, *defense),
    }
}

/// The battle position answer of the open `Prompt::SummonPosition`.
fn summon_position(g: &Game, defense: bool) -> ScenarioMove {
    let card = match &g.queue.prompt {
        Some(Prompt::SummonPosition { card, .. }) => id(g, *card),
        _ => String::new(),
    };
    ScenarioMove::SummonPosition { card, defense }
}

/// A scenario's move with its lists sorted, so it compares with `name`.
pub fn normal(m: &ScenarioMove) -> ScenarioMove {
    match m.clone() {
        ScenarioMove::Summon {
            card,
            tributes,
            defense,
        } => ScenarioMove::Summon {
            card,
            tributes: sorted(tributes),
            defense,
        },
        ScenarioMove::Cortege { card, materials } => ScenarioMove::Cortege {
            card,
            materials: sorted(materials),
        },
        ScenarioMove::Effigy { card, materials } => ScenarioMove::Effigy {
            card,
            materials: sorted(materials),
        },
        m => m,
    }
}

fn aim_id(t: &Option<Aim>) -> Vec<&str> {
    match t {
        Some(Aim::Own(c) | Aim::Enemy(c) | Aim::Card(c)) => vec![c.as_str()],
        _ => vec![],
    }
}

/// The card ids a move names, to refuse a typo: an unknown id would make every `Cannot` pass.
pub fn ids(m: &ScenarioMove) -> Vec<&str> {
    match m {
        ScenarioMove::Summon {
            card, tributes: l, ..
        }
        | ScenarioMove::Cortege { card, materials: l }
        | ScenarioMove::Effigy { card, materials: l } => {
            let mut v = vec![card.as_str()];
            v.extend(l.iter().map(String::as_str));
            v
        }
        ScenarioMove::TrapAt { card, target } => {
            let mut v = vec![card.as_str()];
            if let Aim::Own(c) | Aim::Enemy(c) | Aim::Card(c) = target {
                v.push(c.as_str());
            }
            v
        }
        ScenarioMove::Spell { card, target }
        | ScenarioMove::Graveyard { card, target }
        | ScenarioMove::Effect { card, target } => {
            let mut v = vec![card.as_str()];
            v.extend(aim_id(target));
            v
        }
        ScenarioMove::Power { target } => aim_id(target),
        ScenarioMove::Use { card, target } => {
            let mut v: Vec<&str> = card.as_deref().into_iter().collect();
            v.extend(aim_id(target));
            v
        }
        ScenarioMove::Attack { attacker, target } => {
            let mut v = vec![attacker.as_str()];
            v.extend(target.as_deref());
            v
        }
        ScenarioMove::Set(c)
        | ScenarioMove::Position(c)
        | ScenarioMove::Discard(c)
        | ScenarioMove::Trap(c)
        | ScenarioMove::Pick(c)
        | ScenarioMove::Pay(c)
        | ScenarioMove::PayWith(c)
        | ScenarioMove::Recycle(c) => {
            vec![c.as_str()]
        }
        ScenarioMove::SummonPosition { card, .. } => vec![card.as_str()],
        ScenarioMove::NextPower(_)
        | ScenarioMove::EndTurn
        | ScenarioMove::Pass
        | ScenarioMove::Decline
        | ScenarioMove::Choose(_)
        | ScenarioMove::StopRecycling => {
            vec![]
        }
    }
}
