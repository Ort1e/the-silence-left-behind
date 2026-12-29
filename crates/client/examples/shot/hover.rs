//! What a mode points at.

use client::state::Fight;
use client::target::{Go, OverGo, RunGo, SetupGo, Target};
use duel_core::{Who, Zone};

/// What the pointer is on in the picture.
pub fn hover(fight: &Fight, mode: Option<&str>) -> Target {
    match mode {
        Some("setup") => Target::Screen(Go::Setup(SetupGo::AddCard(0))),
        Some("map" | "elite:map") => Target::Screen(Go::Run(RunGo::Node((0, 0)))),
        Some("collection") => Target::Screen(Go::Over(OverGo::Look(0))),
        Some("rundeck" | "fightdeck") => {
            let first = fight.session.run_deck().first().map(|&(id, _)| id);
            first.map_or(Target::Hand(0), |id| {
                Target::Screen(Go::Over(OverGo::Look(id)))
            })
        }
        // The first card the section's page names.
        Some(m) if m.starts_with("guide") => {
            let shown = fight.session.guide_shown();
            let card = shown.and_then(|s| s.lines.iter().find_map(|l| l.cards.first().copied()));
            card.map_or(Target::Hand(0), |id| {
                Target::Screen(Go::Over(OverGo::Look(id)))
            })
        }
        // Your monster with the most acting on it.
        Some("field") => {
            let listed = |z| {
                let g = fight.session.bout.table();
                g.map_or(0, |g| {
                    g.effect_lines(fight.session.voice(), Who::Player, z).len()
                })
            };
            let zones = fight.session.bout.game().map_or(0, |g| g.rules().zones);
            let taken = (0..zones).filter(|&z| {
                let g = fight.session.bout.game();
                g.is_some_and(|g| g.player().monsters[z].is_some())
            });
            let z = taken.max_by_key(|&z| listed(z)).unwrap_or(0);
            Target::Field(Who::Player, Zone::Monster(z))
        }
        _ => Target::Hand(0),
    }
}
