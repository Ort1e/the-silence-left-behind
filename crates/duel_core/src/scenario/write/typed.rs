//! Scenario text written from the typed values of a scenario (a step, an `Expect`), in the files' style
//! (`implicit_some`: an optional field is written as its value). Used by the workshop's scenario editor; fields left
//! at their default are left out.

use super::ron_move;
use crate::content::Pool;
use crate::scenario::{Expect, ScenarioStep, Seen};
use std::fmt::Display;

/// `["a", "b"]`.
pub fn names(v: &[String]) -> String {
    let v: Vec<String> = v.iter().map(|s| format!("{s:?}")).collect();
    format!("[{}]", v.join(", "))
}

/// `[("a", 1), ("b", 2)]`: a card id and a value for each.
pub fn pairs<T>(v: &[(String, T)], value: impl Fn(&T) -> String) -> String {
    let v: Vec<String> = v
        .iter()
        .map(|(card, x)| format!("({card:?}, {})", value(x)))
        .collect();
    format!("[{}]", v.join(", "))
}

/// `name: value` pushed to `out` when there is a value.
fn put<T: Display>(out: &mut Vec<String>, name: &str, value: Option<T>) {
    if let Some(v) = value {
        out.push(format!("{name}: {v}"));
    }
}

/// What a side must show, `(life: 4000)`; `None` when nothing is asked of it.
fn side(s: &Seen) -> Option<String> {
    let mut f = Vec::new();
    let list = |v: &Option<Vec<String>>| v.as_deref().map(names);
    let stats = |v: &[(String, i32)]| (!v.is_empty()).then(|| pairs(v, i32::to_string));
    put(&mut f, "hand", list(&s.hand));
    put(&mut f, "hand_size", s.hand_size);
    put(&mut f, "monsters", list(&s.monsters));
    put(&mut f, "defense", list(&s.defense));
    put(&mut f, "face_down", list(&s.face_down));
    put(&mut f, "negated", list(&s.negated));
    put(&mut f, "atk", stats(&s.atk));
    put(&mut f, "def", stats(&s.def));
    put(&mut f, "spell_traps", list(&s.spell_traps));
    put(&mut f, "graveyard", list(&s.graveyard));
    put(&mut f, "banished", list(&s.banished));
    put(&mut f, "deck_size", s.deck_size);
    put(&mut f, "life", s.life);
    put(&mut f, "fatigue", s.fatigue);
    put(&mut f, "energy", s.energy);
    (!f.is_empty()).then(|| format!("({})", f.join(", ")))
}

/// What an `Expect` holds, between its parentheses: `(turn: 2, player: (life: 100))`.
pub(crate) fn ron_expect(e: &Expect) -> String {
    let mut f = Vec::new();
    put(&mut f, "turn", e.turn);
    put(&mut f, "phase", e.phase.map(|p| format!("{p:?}")));
    put(&mut f, "window", e.window);
    put(&mut f, "links", e.links);
    put(&mut f, "prompt", e.prompt);
    put(&mut f, "power", e.power.as_ref().map(|p| format!("{p:?}")));
    put(&mut f, "outcome", e.outcome.map(|o| format!("{o:?}")));
    put(&mut f, "player", side(&e.player));
    put(&mut f, "enemy", side(&e.enemy));
    format!("({})", f.join(", "))
}

/// A pool of the enemy's cards, as `enemy_turn` writes it; the lists left empty are left out where they may be.
pub fn ron_pool(p: &Pool) -> String {
    let mut f = Vec::new();
    for (name, list, required) in [
        ("monsters", &p.monsters, true),
        ("spells", &p.spells, true),
        ("traps", &p.traps, true),
        ("vestiges", &p.vestiges, false),
        ("beyond", &p.beyond, false),
    ] {
        if required || !list.is_empty() {
            f.push(format!("{name}: {}", names(list)));
        }
    }
    f.extend(p.opening.iter().map(|id| format!("opening: {id:?}")));
    format!("({})", f.join(", "))
}

/// A step as a fight scenario writes it.
pub fn ron_step(s: &ScenarioStep) -> String {
    match s {
        ScenarioStep::Do(m) => format!("Do({})", ron_move(m)),
        ScenarioStep::Can(m) => format!("Can({})", ron_move(m)),
        ScenarioStep::Cannot(m) => format!("Cannot({})", ron_move(m)),
        ScenarioStep::Legal(moves) => {
            let moves: Vec<String> = moves.iter().map(ron_move).collect();
            format!("Legal([{}])", moves.join(", "))
        }
        ScenarioStep::Expect(e) => format!("Expect({})", ron_expect(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenario::Any;
    use std::path::Path;

    fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("the scenarios") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                files(&path, out);
            } else if path.extension().is_some_and(|e| e == "ron") {
                out.push(path);
            }
        }
    }

    /// At every state of every fight scenario, the `Expect` of everything it shows holds, written and read again.
    #[test]
    fn what_a_fight_shows_holds() {
        let c = crate::Content::load_default().expect("data/");
        let mut all = Vec::new();
        files(&crate::scenario::dir(), &mut all);
        let check = |g: &mut crate::Game, path: &Path| {
            let step = ScenarioStep::Expect(Box::new(crate::scenario::write::observe(g)));
            let written = ron_step(&step);
            let read: ScenarioStep =
                ron::from_str(&format!("#![enable(implicit_some)]\n{written}"))
                    .unwrap_or_else(|e| panic!("{}: {written}: {e}", path.display()));
            assert_eq!(read, step, "{}", path.display());
            if let Err(e) = crate::scenario::play_step(g, &read) {
                panic!("{}: {e}", path.display());
            }
        };
        for path in all {
            let text = std::fs::read_to_string(&path).expect("readable");
            let Ok(Any::Fight(s)) = Any::read(&text) else {
                continue;
            };
            let mut g = crate::scenario::start(&c, &s).expect("starts");
            check(&mut g, &path);
            for step in &s.steps {
                crate::scenario::play_step(&mut g, step).expect("holds");
                check(&mut g, &path);
            }
        }
    }

    /// Every step of every fight scenario, written and read again, is the same step.
    #[test]
    fn every_written_step_reads_back() {
        let mut all = Vec::new();
        files(&crate::scenario::dir(), &mut all);
        let mut steps = 0;
        for path in all {
            let text = std::fs::read_to_string(&path).expect("readable");
            let Ok(Any::Fight(s)) = Any::read(&text) else {
                continue;
            };
            for step in &s.steps {
                let written = ron_step(step);
                let read: ScenarioStep =
                    ron::from_str(&format!("#![enable(implicit_some)]\n{written}"))
                        .unwrap_or_else(|e| panic!("{}: {written}: {e}", path.display()));
                assert_eq!(&read, step, "{}: {written}", path.display());
                steps += 1;
            }
        }
        assert!(steps > 500, "{steps}");
    }
}
