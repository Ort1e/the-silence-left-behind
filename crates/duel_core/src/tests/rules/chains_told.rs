//! What a chain tells a front end and the log: events and lines, which no board can expect.

use super::*;
use crate::scenario::{self, ScenarioStep, legal, start};

/// Plays a chain scenario in stepping mode: the chains told, and the log's chain lines.
fn told(key: &str) -> (Vec<(Vec<bool>, bool)>, Vec<String>) {
    let s = scenario::find(key).unwrap();
    let mut g = start(test_content(), &s).unwrap();
    g.stepping = true;
    for step in &s.steps {
        let ScenarioStep::Do(m) = step else { continue };
        let (_, a) = legal(&g).into_iter().find(|(n, _)| n == m).unwrap();
        g.apply(a).unwrap();
    }
    let events = g.take_events().into_iter().filter_map(|e| match e {
        GameEvent::Chain { links, resolving } => {
            Some((links.iter().map(|l| l.negated).collect(), resolving))
        }
        _ => None,
    });
    let events = events.collect();
    let lines = g.log().into_iter().filter(|l| l.starts_with("Chain "));
    (events, lines.collect())
}

#[test]
fn a_chain_of_three_tells_each_link_then_resolves_them_last_first() {
    let (events, lines) = told("chains/three_links_resolve_last_in_first_out");
    let shape: Vec<(usize, bool)> = events.iter().map(|(l, r)| (l.len(), *r)).collect();
    let expected = [
        (2, false),
        (3, false),
        (3, true),
        (2, true),
        (1, true),
        (0, false),
    ];
    assert_eq!(shape, expected);
    // The Warden's effect (link 2) is negated by the trap above it.
    assert_eq!(events[3].0, [false, true]);
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(lines[0].starts_with("Chain 3: You resolve "), "{lines:?}");
    assert!(lines[1].ends_with(" is cancelled."), "{lines:?}");
    assert!(lines[2].starts_with("Chain 1: "), "{lines:?}");
}

#[test]
fn a_chain_of_one_link_tells_nothing() {
    let (events, lines) = told("triggers/single_candidate_taken");
    let single = events.is_empty() && lines.is_empty();
    assert!(single, "{events:?} {lines:?}");
}
