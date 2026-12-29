//! A monster's ATK and DEF in words, and what acts on it while it is on the field.

use crate::text::{CardWord, Voice};
use duel_core::game::{Cause, Influence};
use duel_core::{CardDef, Game, Kind, Who};

/// "ATK 1400 · DEF 0", with the printed value beside one that differs; `None` for a spell or a trap. `at`: where it
/// stands on the field.
pub(super) fn stats_line(
    voice: Voice,
    g: &Game,
    d: &CardDef,
    at: Option<(Who, usize)>,
) -> Option<String> {
    if matches!(
        super::CardKind::of(d),
        super::CardKind::Spell | super::CardKind::Trap
    ) {
        return None;
    }
    let (atk, def) = at.map_or((d.atk, d.def), |(w, z)| (g.atk(w, z), g.def(w, z)));
    let value = |now: i32, printed: i32| match now == printed {
        true => now.to_string(),
        false => voice.say(CardWord::ChangedFrom { now, printed }),
    };
    let mut line = voice.say(CardWord::Atk {
        value: value(atk, d.atk),
    });
    let join = |line: String, more: String| voice.say(CardWord::TypeLine { line, more });
    if d.kind == Kind::Cortege {
        let rating = voice.say(CardWord::CortegeRating {
            n: d.cortege_rating,
        });
        return Some(join(rating, line));
    }
    let def = voice.say(CardWord::Def {
        value: value(def, d.def),
    });
    line = join(line, def);
    Some(line)
}

/// One line for each thing acting on the monster of `who` in `zone`.
pub(super) fn effect_lines(voice: Voice, g: &Game, who: Who, zone: usize) -> Vec<String> {
    let acting = g.influences(who, zone).into_iter();
    acting.map(|i| effect_line(voice, i)).collect()
}

fn effect_line(voice: Voice, i: Influence) -> String {
    match i {
        Influence::Stats { from, atk, def } => {
            let signed = |v: i32| format!("{v:+}");
            let atk = (atk != 0).then(|| voice.say(CardWord::AtkChange { n: signed(atk) }));
            let def = (def != 0).then(|| voice.say(CardWord::DefChange { n: signed(def) }));
            let what = [atk, def].into_iter().flatten().collect::<Vec<_>>();
            let what = what.join(", ");
            voice.say(match from {
                Cause::Card(c) => CardWord::FromCard {
                    name: voice.card(c),
                    what,
                },
                Cause::ThisTurn => CardWord::ThisTurn { what },
                Cause::Changed => CardWord::SetByEffect { what },
                Cause::Cycle => CardWord::PoolsLooped { what },
                Cause::Rank => CardWord::FromRank { what },
                Cause::Relics => CardWord::FromRelics { what },
            })
        }
        Influence::Equipped(c) => voice.say(CardWord::Equipped {
            name: voice.card(c),
        }),
        Influence::Negated => voice.say(CardWord::Negated),
        Influence::CannotAttack => voice.say(CardWord::CannotAttack),
        Influence::CannotAttackNext(n) => voice.say(CardWord::NoAttackTurns { n }),
        Influence::Burns(n) => voice.say(CardWord::Burns { n }),
    }
}
