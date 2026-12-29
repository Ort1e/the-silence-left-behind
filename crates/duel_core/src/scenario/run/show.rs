//! A run in a few lines, for the workshop.

use super::play::ids;
use crate::content::Content;
use crate::run::{NodeKind, Run, RunState};

/// The run as the workshop shows it, one line per fact.
pub fn show(c: &Content, run: &Run) -> Vec<String> {
    let floor = run.at().map_or(0, |a| a.0 + 1);
    let next: Vec<String> = run
        .choices()
        .iter()
        .filter_map(|&a| {
            run.map.node(a).map(|n| match n.kind {
                NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => {
                    format!("{:?} ({})", n.kind, n.enemy)
                }
                NodeKind::Event => format!("Event ({})", n.event),
                k => format!("{k:?}"),
            })
        })
        .collect();
    let state = match &run.state {
        RunState::Reward(o) => format!("Reward: {}", ids(c, o).join(", ")),
        RunState::Gear(o) => format!("Gear: {}", o.join(", ")),
        RunState::Upgrade(o) => format!("Upgrade: {}", ids(c, o).join(", ")),
        other => format!("{other:?}"),
    };
    let mut deck = ids(c, &run.deck(c));
    deck.sort();
    vec![
        format!("Floor {floor} of {} · {state}", run.map.floors.len()),
        format!(
            "Next: {}",
            if next.is_empty() {
                "none".into()
            } else {
                next.join(" · ")
            }
        ),
        format!("Next fight: {} LP", run.start_life),
        format!(
            "Powers: {} (equipped: {})",
            run.powers.join(", "),
            run.equipped.join(", ")
        ),
        format!(
            "Relics: {}",
            if run.relics.is_empty() {
                "none".into()
            } else {
                run.relics.join(", ")
            }
        ),
        format!("Deck ({}): {}", deck.len(), deck.join(", ")),
    ]
}
