//! Plays one scenario: the board is placed on a quiet fight, then each step runs through `legal_actions()` and
//! `apply()`, as a front end would. A failure names the step and what was there instead.

use super::board::{card, start};
use super::name::{ids, name, normal};
use super::write::ron_move;
use crate::game::{FieldMonster, Phase};
use crate::scenario::{End, Expect, PhaseName, Scenario, ScenarioMove, ScenarioStep, Seen};
use crate::{CardId, Content, Game, Outcome, PlayerAction, Who};

/// Lines of the fight's log shown under a failure.
const LOG_TAIL: usize = 10;

/// Plays `s` and gives the fight as its last step left it; the error says which step failed, as written, why, and
/// what the fight's log said last.
pub fn play(c: &Content, s: &Scenario) -> Result<Game, String> {
    let mut g = start(c, s)?;
    for (i, step) in s.steps.iter().enumerate() {
        if let Err(e) = play_step(&mut g, step) {
            let n = s.steps.len();
            let tail = g.log().len().saturating_sub(LOG_TAIL);
            let log: Vec<String> = g.log()[tail..].iter().map(|l| format!("    {l}")).collect();
            return Err(format!(
                "step {} of {n}, {}:\n  {e}\n  the fight's last lines:\n{}",
                i + 1,
                step_text(step),
                log.join("\n")
            ));
        }
    }
    Ok(g)
}

/// A step as a scenario file writes it (an `Expect` only by name: its message says what differs).
pub(crate) fn step_text(step: &ScenarioStep) -> String {
    let moves = |ms: &[ScenarioMove]| ms.iter().map(ron_move).collect::<Vec<_>>().join(", ");
    match step {
        ScenarioStep::Do(m) => format!("Do({})", ron_move(m)),
        ScenarioStep::Can(m) => format!("Can({})", ron_move(m)),
        ScenarioStep::Cannot(m) => format!("Cannot({})", ron_move(m)),
        ScenarioStep::Legal(ms) => format!("Legal([{}])", moves(ms)),
        ScenarioStep::Expect(_) => "Expect(...)".into(),
    }
}

/// The legal actions, named.
pub fn legal(g: &Game) -> Vec<(ScenarioMove, PlayerAction)> {
    g.legal_actions()
        .into_iter()
        .map(|a| (name(g, &a), a))
        .collect()
}

fn offered(g: &Game) -> String {
    let names: Vec<String> = legal(g).into_iter().map(|(m, _)| ron_move(&m)).collect();
    format!("legal now: {}", names.join(", "))
}

/// Refuses a move that names an unknown card or a power not in the loadout: a typo would make its `Cannot` pass.
fn known(g: &Game, m: &ScenarioMove) -> Result<(), String> {
    for c in ids(m) {
        card(g, c)?;
    }
    if let ScenarioMove::NextPower(p) = m
        && !g.powers.iter().any(|x| &x.id == p)
    {
        return Err(format!("no power `{p}` in the loadout"));
    }
    Ok(())
}

/// The legal action a move names, if there is one.
fn find(g: &Game, m: &ScenarioMove) -> Result<Option<PlayerAction>, String> {
    known(g, m)?;
    let m = normal(m);
    Ok(legal(g).into_iter().find(|(n, _)| *n == m).map(|(_, a)| a))
}

/// Where in `legal_actions()` the move is, for a front end that plays by index; `None` if it isn't legal now.
pub fn index(g: &Game, m: &ScenarioMove) -> Option<usize> {
    let m = normal(m);
    legal(g).iter().position(|(n, _)| *n == m)
}

/// What a refused move leaves: the whole board as text, hands, piles, fields, life and energy of both sides.
fn board_text(g: &Game) -> String {
    let side = |w: Who| {
        let s = g.side(w);
        let cards = |v: &[CardId]| {
            v.iter()
                .map(|&c| g.reg.get(c).id.clone())
                .collect::<Vec<_>>()
        };
        let monsters: Vec<_> = s
            .monsters
            .iter()
            .map(|m| {
                m.as_ref()
                    .map(|m| (g.reg.get(m.card).id.clone(), m.attack_position, m.face_down))
            })
            .collect();
        let spell_traps: Vec<_> = s
            .spell_traps
            .iter()
            .map(|x| {
                x.as_ref()
                    .map(|x| (g.reg.get(x.card).id.clone(), x.face_down))
            })
            .collect();
        format!(
            "{:?}",
            (
                s.life_points,
                s.energy,
                s.fatigue,
                cards(&s.hand),
                cards(&s.deck),
                cards(&s.graveyard),
                cards(&s.banished),
                cards(&s.vestiges),
                monsters,
                spell_traps,
                s.field_spell.as_ref().map(|f| g.reg.get(f.card).id.clone())
            )
        )
    };
    format!("{} | {}", side(Who::Player), side(Who::Enemy))
}

/// The action that plays a card of the hand as the move says, with no target or tribute: enough to try it.
fn attempt(g: &Game, m: &ScenarioMove) -> Option<PlayerAction> {
    let hand = |id: &str| {
        g.board
            .player
            .hand
            .iter()
            .position(|&c| g.reg.get(c).id == id)
    };
    Some(match m {
        ScenarioMove::Spell { card, .. } => PlayerAction::ActivateSpell {
            hand: hand(card)?,
            target: None,
        },
        ScenarioMove::Set(card) => PlayerAction::SetCard { hand: hand(card)? },
        ScenarioMove::Summon { card, defense, .. } => PlayerAction::NormalSummon {
            hand: hand(card)?,
            tributes: vec![],
            defense: *defense,
        },
        ScenarioMove::Power { .. } => PlayerAction::UsePower { choice: None },
        _ => return None,
    })
}

/// A move that is not legal is refused whole: a card of the hand it names stays there and nothing in the hand plays
/// as that card, trying it changes nothing on the board, and nothing is asked.
fn refused(g: &Game, m: &ScenarioMove) -> Result<(), String> {
    let m = normal(m);
    if let Some(&first) = ids(&m).first()
        && matches!(m, ScenarioMove::Spell { .. } | ScenarioMove::Set(_))
    {
        let c = card(g, first)?;
        let named = |n: &ScenarioMove| {
            ids(n).first() == Some(&first)
                && !matches!(n, ScenarioMove::Discard(_) | ScenarioMove::Pay(_))
        };
        if g.board.player.hand.contains(&c)
            && let Some((n, _)) = legal(g).into_iter().find(|(n, _)| named(n))
        {
            return Err(format!(
                "`{first}` is in the hand but {} is legal",
                ron_move(&n)
            ));
        }
    }
    let Some(a) = attempt(g, &m) else {
        return Ok(());
    };
    let (before, prompt, window) = (
        board_text(g),
        g.queue.prompt.is_some(),
        g.queue.window.is_some(),
    );
    let mut tried = g.clone();
    if tried.apply(a).is_ok() {
        // A variant with no target or tribute happens to be legal: nothing is refused to check.
        return Ok(());
    }
    if board_text(&tried) != before
        || tried.queue.prompt.is_some() != prompt
        || tried.queue.window.is_some() != window
    {
        return Err("the refused move changed the board".into());
    }
    Ok(())
}

/// Plays or checks one step on `g`; the error says why it failed.
pub fn play_step(g: &mut Game, step: &ScenarioStep) -> Result<(), String> {
    match step {
        ScenarioStep::Do(m) => match find(g, m)? {
            Some(a) => g.apply(a),
            None => Err(format!("not legal; {}", offered(g))),
        },
        ScenarioStep::Can(m) => match find(g, m)? {
            Some(_) => Ok(()),
            None => Err(format!("should be legal; {}", offered(g))),
        },
        ScenarioStep::Cannot(m) => match find(g, m)? {
            Some(_) => Err("should not be legal".into()),
            None => refused(g, m),
        },
        ScenarioStep::Legal(ms) => {
            for m in ms {
                known(g, m)?;
            }
            let mut want: Vec<String> = ms.iter().map(|m| ron_move(&normal(m))).collect();
            let mut got: Vec<String> = legal(g).iter().map(|(m, _)| ron_move(m)).collect();
            want.sort();
            want.dedup();
            got.sort();
            got.dedup();
            if want == got {
                Ok(())
            } else {
                let list = |v: Vec<&String>| match v.is_empty() {
                    true => "none".to_owned(),
                    false => v.into_iter().cloned().collect::<Vec<_>>().join(", "),
                };
                let extra = list(got.iter().filter(|m| !want.contains(m)).collect());
                let missing = list(want.iter().filter(|m| !got.contains(m)).collect());
                Err(format!(
                    "legal moves differ; also legal: {extra}; not legal: {missing}"
                ))
            }
        }
        ScenarioStep::Expect(e) => expect(g, e),
    }
}

fn expect(g: &Game, e: &Expect) -> Result<(), String> {
    if let Some(t) = e.turn
        && g.turn != t
    {
        return Err(format!("turn {} instead of {t}", g.turn));
    }
    if let Some(p) = e.phase {
        let want = match p {
            PhaseName::Start => Phase::Start,
            PhaseName::Main => Phase::Main,
            PhaseName::Battle => Phase::Battle,
        };
        if g.phase() != want {
            return Err(format!("phase {:?} instead of {want:?}", g.phase()));
        }
    }
    if let Some(w) = e.window
        && g.queue.window.is_some() != w
    {
        return Err(format!("window {:?}", g.queue.window));
    }
    if let Some(n) = e.links
        && g.links().unwrap_or(0) != n
    {
        return Err(format!("{:?} links instead of {n}", g.links()));
    }
    if let Some(p) = e.prompt
        && g.queue.prompt.is_some() != p
    {
        return Err(format!("prompt {:?}", g.queue.prompt));
    }
    if let Some(p) = &e.power {
        let now = g.current_power().map(|x| x.id.as_str());
        if now != Some(p.as_str()) {
            return Err(format!("power {now:?} instead of {p}"));
        }
    }
    if let Some(o) = e.outcome {
        let want = match o {
            End::Won => Some(Outcome::Won),
            End::Lost => Some(Outcome::Lost),
            End::Going => None,
        };
        if g.outcome != want {
            return Err(format!("outcome {:?} instead of {want:?}", g.outcome));
        }
    }
    seen(g, Who::Player, &e.player)?;
    seen(g, Who::Enemy, &e.enemy)
}

/// Card ids sorted, so lists compare as sets of copies.
fn sorted(g: &Game, cs: impl Iterator<Item = CardId>) -> Vec<String> {
    let mut v: Vec<String> = cs.map(|c| g.reg.get(c).id.clone()).collect();
    v.sort();
    v
}

fn same(what: &str, w: Who, got: Vec<String>, want: &Option<Vec<String>>) -> Result<(), String> {
    let Some(want) = want else {
        return Ok(());
    };
    let mut want = want.clone();
    want.sort();
    if got == want {
        Ok(())
    } else {
        Err(format!("{w:?} {what}: {got:?} instead of {want:?}"))
    }
}

fn number<T: PartialEq + std::fmt::Display>(
    what: &str,
    w: Who,
    got: T,
    want: Option<T>,
) -> Result<(), String> {
    match want {
        Some(v) if got != v => Err(format!("{w:?} {what} {got} instead of {v}")),
        _ => Ok(()),
    }
}

fn seen(g: &Game, w: Who, s: &Seen) -> Result<(), String> {
    let side = g.side(w);
    same("hand", w, sorted(g, side.hand.iter().copied()), &s.hand)?;
    number("hand size", w, side.hand.len(), s.hand_size)?;
    let monsters = side.monsters.iter().flatten().map(|m| m.card);
    same("monsters", w, sorted(g, monsters), &s.monsters)?;
    let those = |f: fn(&FieldMonster) -> bool| {
        let found = side.monsters.iter().flatten().filter(|m| f(m));
        sorted(g, found.map(|m| m.card))
    };
    same(
        "monsters in defense",
        w,
        those(|m| !m.attack_position),
        &s.defense,
    )?;
    same(
        "face-down monsters",
        w,
        those(|m| m.face_down),
        &s.face_down,
    )?;
    same("negated monsters", w, those(|m| m.negated), &s.negated)?;
    let zone_of = |id: &str| {
        let c = card(g, id)?;
        let mut zones = side.monsters.iter();
        zones
            .position(|m| m.as_ref().is_some_and(|m| m.card == c))
            .ok_or_else(|| format!("no `{id}` on the {w:?}'s field"))
    };
    for (id, want) in &s.atk {
        let z = zone_of(id)?;
        number(&format!("{id} ATK"), w, g.atk(w, z), Some(*want))?;
    }
    for (id, want) in &s.def {
        let z = zone_of(id)?;
        number(&format!("{id} DEF"), w, g.def(w, z), Some(*want))?;
    }
    let spell_traps = side.spell_traps.iter().flatten().chain(&side.field_spell);
    same(
        "spells and traps",
        w,
        sorted(g, spell_traps.map(|s| s.card)),
        &s.spell_traps,
    )?;
    let graveyard = sorted(g, side.graveyard.iter().copied());
    same("graveyard", w, graveyard, &s.graveyard)?;
    let banished = sorted(g, side.banished.iter().copied());
    same("banished", w, banished, &s.banished)?;
    number("deck size", w, side.deck.len(), s.deck_size)?;
    number("life", w, side.life_points, s.life)?;
    number("fatigue", w, side.fatigue, s.fatigue)?;
    number("energy", w, side.energy, s.energy)
}
