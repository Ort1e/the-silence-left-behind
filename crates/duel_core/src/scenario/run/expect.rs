//! The checks of a run scenario (`Expect(...)`): where the run is, its deck, its powers, the offer.

use super::play::{card, ids, kind_at, place};
use super::{OfferExpect, RunAt, RunExpect, RunScenario, SwapExpect};
use crate::card::CardId;
use crate::content::Content;
use crate::run::RestStep;
use crate::run::{NodeRef, Run, RunState, Unlock, next_unlock};

fn at(run: &Run) -> RunAt {
    match run.state {
        RunState::Map => RunAt::Map,
        RunState::Fight => RunAt::Fight,
        RunState::Reward(_) => RunAt::Reward,
        RunState::Chest(_) => RunAt::Chest,
        RunState::Rest(_) => RunAt::Rest,
        RunState::Event(_) => RunAt::Event,
        RunState::Shop(_) => RunAt::Shop,
        RunState::Upgrade(_) => RunAt::Upgrade,
        RunState::Gear(_) => RunAt::Gear,
        RunState::Won => RunAt::Won,
        RunState::Lost => RunAt::Lost,
    }
}

fn set(v: &[String]) -> Vec<String> {
    let mut v = v.to_vec();
    v.sort();
    v
}

fn offer(c: &Content, s: &RunScenario, cards: &[CardId], e: &OfferExpect) -> Result<(), String> {
    let names = ids(c, cards);
    if let Some(n) = e.size
        && cards.len() != n
    {
        return Err(format!(
            "{} cards on offer instead of {n}: {names:?}",
            cards.len()
        ));
    }
    if let Some(n) = e.at_most_copies
        && let Some(id) = names
            .iter()
            .find(|id| names.iter().filter(|x| x == id).count() > n)
    {
        return Err(format!("{id} more than {n} times on offer: {names:?}"));
    }
    for &id in cards {
        let d = c.cards.get(id);
        if e.no_rarity.contains(&d.rarity) {
            return Err(format!("{} is {:?}", d.id, d.rarity));
        }
        if e.no_extra && d.kind.is_vestige() {
            return Err(format!("{} is a Vestige", d.id));
        }
        let own = format!("archetypes/{}", s.class);
        if e.own_class && c.card_source.get(&id) != Some(&own) {
            return Err(format!("{} isn't a card of {}", d.id, s.class));
        }
    }
    Ok(())
}

fn swap_offer(c: &Content, run: &Run, e: &SwapExpect) -> Result<(), String> {
    let RunState::Rest(RestStep::Offer { cards, .. }) = &run.state else {
        return Err("no swap on offer".to_owned());
    };
    let like = c.cards.get(card(c, &e.like)?);
    let names = ids(c, cards);
    if cards.is_empty() || cards.len() > e.at_most {
        return Err(format!(
            "{} cards on offer, not 1 to {}",
            cards.len(),
            e.at_most
        ));
    }
    for (i, &id) in cards.iter().enumerate() {
        let d = c.cards.get(id);
        if d.id == like.id || d.rarity != like.rarity || d.rarity == crate::card::Rarity::Unique {
            return Err(format!(
                "{} is {:?} on offer for {}",
                d.id, d.rarity, like.id
            ));
        }
        if d.kind.is_vestige() != like.kind.is_vestige() {
            return Err(format!("{} isn't of the deck of {}", d.id, like.id));
        }
        if cards[..i].contains(&id) {
            return Err(format!("{} twice on offer: {names:?}", d.id));
        }
    }
    Ok(())
}

/// Checks `e` on `run`; `unlocked` is what the scenario's save has unlocked.
pub(super) fn expect(
    c: &Content,
    s: &RunScenario,
    run: &Run,
    e: &RunExpect,
    unlocked: &[Unlock],
) -> Result<(), String> {
    expect_where(c, run, e)?;
    expect_owned(c, run, e)?;
    expect_stops(c, s, run, e, unlocked)
}

/// Where the run is and what lies ahead.
fn expect_where(c: &Content, run: &Run, e: &RunExpect) -> Result<(), String> {
    let now = at(run);
    if let Some(w) = e.at
        && now != w
    {
        return Err(format!("at {now:?} instead of {w:?}"));
    }
    if let Some(b) = &e.biome {
        let now = c.biome(run.biome).map_or("", |x| x.id.as_str());
        if now != b {
            return Err(format!("in biome `{now}` instead of `{b}`"));
        }
    }
    if let Some(want) = e.rank
        && let Some(node) = run.choices().first()
    {
        let got = run.rank(c, *node);
        if got != want {
            return Err(format!(
                "the next enemies have rank {got} instead of {want}"
            ));
        }
    }
    if let Some(f) = e.floor {
        let floor = run.at().map_or(0, |a| a.0 + 1);
        if floor != f {
            return Err(format!("floor {floor} instead of {f}"));
        }
    }
    let next: Vec<NodeRef> = run.choices();
    if let Some(n) = e.choices
        && next.len() != n
    {
        return Err(format!("{} next nodes instead of {n}", next.len()));
    }
    if let Some(want) = &e.next {
        let mut got: Vec<String> = next
            .iter()
            .filter_map(|&a| kind_at(run, a))
            .map(|k| format!("{:?}", place(k)))
            .collect();
        let mut want: Vec<String> = want.iter().map(|p| format!("{p:?}")).collect();
        got.sort();
        got.dedup();
        want.sort();
        want.dedup();
        if got != want {
            return Err(format!("next nodes {got:?} instead of {want:?}"));
        }
    }
    if let Some(l) = e.start_life
        && run.start_life != l
    {
        return Err(format!(
            "next fight starts at {} LP instead of {l}",
            run.start_life
        ));
    }
    expect_stats(c, run, e)?;
    expect_gear(c, run, e)
}

/// The pieces owned, and what the run's stats come to.
fn expect_gear(c: &Content, run: &Run, e: &RunExpect) -> Result<(), String> {
    for (what, want, got) in [
        ("worn", &e.worn, &run.gear.worn),
        ("in the bag", &e.bag, &run.gear.bag),
    ] {
        if let Some(want) = want
            && set(want) != set(got)
        {
            return Err(format!("{got:?} {what} instead of {want:?}"));
        }
    }
    if let Some(want) = e.stats {
        let [v, f, m] = crate::run::Stat::ALL.map(|s| run.stat(c, s));
        if (v, f, m) != want {
            return Err(format!("stats {:?} instead of {want:?}", (v, f, m)));
        }
    }
    if let Some(want) = &e.records {
        let got = run.earned().cloned().unwrap_or_default();
        if let Some((id, t)) = want.iter().find(|(id, t)| got.get(id) != Some(t)) {
            return Err(format!("'{id}' isn't recorded at +{t}: {got:?}"));
        }
    }
    if let Some(want) = e.gear_offered {
        let got = run.gear_offered().map_or(0, <[String]>::len);
        if got != want {
            return Err(format!("{got} pieces on offer instead of {want}"));
        }
    }
    Ok(())
}

/// What the stats make of the run.
fn expect_stats(c: &Content, run: &Run, e: &RunExpect) -> Result<(), String> {
    let checks = [
        (
            "points to place",
            e.points.map(i64::from),
            i64::from(run.stats.points),
        ),
        (
            "maximum life",
            e.max_life.map(i64::from),
            i64::from(run.max_life(c)),
        ),
        (
            "energy at the start of a fight",
            e.fight_energy.map(i64::from),
            i64::from(run.start_energy(c)),
        ),
        (
            "shards to remove a card",
            e.removal_price.map(i64::from),
            i64::from(run.removal_price(c)),
        ),
    ];
    for (what, want, got) in checks {
        if let Some(want) = want
            && want != got
        {
            return Err(format!("{what}: {got} instead of {want}"));
        }
    }
    Ok(())
}

/// The deck, the relics and the powers.
fn expect_owned(c: &Content, run: &Run, e: &RunExpect) -> Result<(), String> {
    let deck = ids(c, &run.deck(c));
    for id in &e.deck_has {
        card(c, id)?;
        if !deck.contains(id) {
            return Err(format!("{id} isn't in the deck"));
        }
    }
    for id in &e.deck_lacks {
        card(c, id)?;
        if deck.contains(id) {
            return Err(format!("{id} is in the deck"));
        }
    }
    if let Some(n) = e.deck_size
        && deck.len() != n
    {
        return Err(format!("{} cards in the deck instead of {n}", deck.len()));
    }
    if let Some(w) = &e.swap_offer {
        swap_offer(c, run, w)?;
    }
    if let Some(n) = e.shards
        && run.shards != n
    {
        return Err(format!("{} memory shards instead of {n}", run.shards));
    }
    if let Some(n) = e.relics
        && run.relics.len() != n
    {
        return Err(format!(
            "{} relics instead of {n}: {:?}",
            run.relics.len(),
            run.relics
        ));
    }
    if let Some(b) = &e.branches {
        let active = run.active_branches(c);
        if active.len() != b.len() || b.iter().any(|x| !active.contains(x)) {
            return Err(format!("branches {active:?} instead of {b:?}"));
        }
    }
    if let Some(p) = &e.powers
        && set(&run.powers) != set(p)
    {
        return Err(format!("powers {:?} instead of {p:?}", run.powers));
    }
    if let Some(p) = &e.equipped
        && set(&run.equipped) != set(p)
    {
        return Err(format!("equipped {:?} instead of {p:?}", run.equipped));
    }
    if let Some(want) = &e.starts_on {
        let got = run.starting_power(c);
        if got.as_ref() != Some(want) {
            return Err(format!("starts on {got:?} instead of {want:?}"));
        }
    }
    Ok(())
}

/// What the current stop offers or allows, and what a win unlocks.
fn expect_stops(
    c: &Content,
    s: &RunScenario,
    run: &Run,
    e: &RunExpect,
    unlocked: &[Unlock],
) -> Result<(), String> {
    if let Some(o) = &e.offer {
        let RunState::Reward(cards) = &run.state else {
            return Err(format!("no reward on offer ({:?})", run.state));
        };
        offer(c, s, cards, o)?;
    }
    if let Some(n) = e.upgrades {
        let got = match &run.state {
            RunState::Upgrade(o) => o.len(),
            _ => 0,
        };
        if got != n {
            return Err(format!("{got} upgrades on offer instead of {n}"));
        }
    }
    let removable = ids(c, &run.removable(c));
    for id in &e.not_removable {
        card(c, id)?;
        if removable.contains(id) {
            return Err(format!("{id} can be removed"));
        }
    }
    for id in &e.removable {
        card(c, id)?;
        if !removable.contains(id) {
            return Err(format!("{id} can't be removed"));
        }
    }
    if let Some(want) = &e.unlocks {
        let got = next_unlock(c, &s.class, unlocked).map(|u| match u {
            Unlock::Power(id) | Unlock::Doctrine(id) => id,
        });
        if &got != want {
            return Err(format!("a win unlocks {got:?} instead of {want:?}"));
        }
    }
    Ok(())
}
