//! Plays a run scenario: a new run of the class and seed, then each step through `Run`'s own methods, as a front
//! end would. A failure names the seed, the step and what was there instead.

use super::{Place, RunScenario, RunStep, map};
use crate::Outcome;
use crate::card::CardId;
use crate::content::{Content, EventOutcome};
use crate::run::{EventStep, NodeKind, NodeRef, Run, RunSave, RunState, Unlock};

/// One seed played: each step's result, and the run after it (none once a step failed).
pub struct Played {
    pub seed: u64,
    pub start: Option<Run>,
    pub steps: Vec<Result<Run, String>>,
}

fn unlocks(s: &RunScenario) -> Vec<Unlock> {
    let powers = s.unlocked.iter().cloned().map(Unlock::Power);
    powers
        .chain(s.doctrines.iter().cloned().map(Unlock::Doctrine))
        .collect()
}

/// Plays `s` on one seed, step by step, stopping at the first failure.
pub fn play_seed(c: &Content, s: &RunScenario, seed: u64) -> Played {
    let own = s.content(c);
    let c = own.as_ref();
    let mut out = Played {
        seed,
        start: None,
        steps: Vec::new(),
    };
    let mut run = match Run::new_with(c, &s.class, seed, &unlocks(s)) {
        Ok(_) if s.refused => {
            out.steps
                .push(Err("a run started: the class isn't refused".into()));
            return out;
        }
        Err(_) if s.refused => return out,
        Ok(mut r) => {
            let pieces = s.binder.iter().cloned().collect();
            let level = s.level;
            r.begin_with(c, &crate::run::Start { pieces, level });
            r.relics.extend(s.relics.iter().cloned());
            r.stats.points = s.points;
            r.shards = s.shards;
            for id in &s.gear {
                r.gain_gear(c, id);
            }
            r
        }
        Err(e) => {
            out.steps.push(Err(format!("no run: {e}")));
            return out;
        }
    };
    out.start = Some(run.clone());
    for step in &s.steps {
        match run_step(c, s, &mut run, step) {
            Ok(()) => out.steps.push(Ok(run.clone())),
            Err(e) => {
                out.steps.push(Err(e));
                break;
            }
        }
    }
    out
}

/// Plays `s` on each of its seeds; the error names the first seed and step that failed.
pub(crate) fn play_run(c: &Content, s: &RunScenario) -> Result<(), String> {
    for seed in s.seed..s.seed + s.seeds {
        let p = play_seed(c, s, seed);
        if let Some((i, Err(e))) = p.steps.iter().enumerate().find(|(_, r)| r.is_err()) {
            return Err(format!(
                "seed {seed}, step {} of {}, {}:\n  {e}",
                i + 1,
                s.steps.len(),
                s.steps.get(i).map_or("starting the run".into(), step_text)
            ));
        }
    }
    Ok(())
}

/// A run step as a scenario file writes it (an `Expect` or a `Map` only by name: its message says what differs).
pub(crate) fn step_text(step: &RunStep) -> String {
    match step {
        RunStep::Expect(_) => "Expect(...)".into(),
        RunStep::Map(_) => "Map(...)".into(),
        RunStep::Can(inner) => format!("Can({})", step_text(inner)),
        RunStep::Cannot(inner) => format!("Cannot({})", step_text(inner)),
        other => format!("{other:?}"),
    }
}

/// Whether the node `at` is such a place.
fn is(run: &Run, at: NodeRef, p: &Place) -> bool {
    let Some(n) = run.map.node(at) else {
        return false;
    };
    match p {
        Place::Fight => n.kind == NodeKind::Fight,
        Place::Elite => n.kind == NodeKind::Elite,
        Place::Event => n.kind == NodeKind::Event,
        Place::Chest => n.kind == NodeKind::Chest,
        Place::Rest => n.kind == NodeKind::Rest,
        Place::Reminder => n.kind == NodeKind::Reminder,
        Place::Boss => n.kind == NodeKind::Boss,
        Place::Named(id) => n.enemy == *id || n.event == *id,
    }
}

pub(super) fn place(k: NodeKind) -> Place {
    match k {
        NodeKind::Fight => Place::Fight,
        NodeKind::Elite => Place::Elite,
        NodeKind::Event => Place::Event,
        NodeKind::Chest => Place::Chest,
        NodeKind::Rest => Place::Rest,
        NodeKind::Reminder => Place::Reminder,
        NodeKind::Boss => Place::Boss,
    }
}

pub(super) fn kind_at(run: &Run, at: NodeRef) -> Option<NodeKind> {
    run.map.node(at).map(|n| n.kind)
}

/// The leftmost next node of that kind.
fn next_of(run: &Run, p: &Place) -> Result<NodeRef, String> {
    let mut choices = run.choices();
    choices.sort_by_key(|&at| run.map.node(at).map_or(0, |n| n.column));
    choices
        .iter()
        .copied()
        .find(|&at| is(run, at, p))
        .ok_or_else(|| {
            let kinds: Vec<_> = choices.iter().filter_map(|&at| kind_at(run, at)).collect();
            format!("no {p:?} among the next nodes: {kinds:?} ({:?})", run.state)
        })
}

/// Enters `at`, whatever it holds.
fn enter(c: &Content, run: &mut Run, at: NodeRef) -> Result<(), String> {
    match kind_at(run, at).ok_or("no such node")? {
        NodeKind::Fight | NodeKind::Elite | NodeKind::Boss => run.enter(c, at, false).map(|_| ()),
        NodeKind::Event => run.open_event(at),
        NodeKind::Chest => run.open_chest(c, at),
        NodeKind::Rest => run.open_rest(at),
        NodeKind::Reminder => run.open_reminder(c, at),
    }
}

pub(super) fn card(c: &Content, id: &str) -> Result<CardId, String> {
    c.cards
        .find(id)
        .ok_or_else(|| format!("unknown card id `{id}`"))
}

pub(super) fn ids(c: &Content, cards: &[CardId]) -> Vec<String> {
    cards.iter().map(|&id| c.cards.get(id).id.clone()).collect()
}

/// Goes through the node just entered the plain way (see `RunStep::ClimbTo`).
fn plainly(c: &Content, run: &mut Run) -> Result<(), String> {
    for _ in 0..8 {
        match run.state.clone() {
            RunState::Map => return Ok(()),
            RunState::Fight => run.finish(c, Outcome::Won, run.start_life)?,
            RunState::Reward(_) => run.take(c, &[])?,
            RunState::Chest(Some(_)) => run.take_chest_relic()?,
            RunState::Chest(None) => run.leave_chest()?,
            RunState::Rest(_) => {
                if run.rest(c).is_err() {
                    run.leave_rest()?;
                }
            }
            RunState::Event(e) => match e.step {
                EventStep::Choose => {
                    let choices = run.event_choices(c);
                    let plain = |o: &EventOutcome| {
                        matches!(o, EventOutcome::Life(n) if *n >= 0)
                            || matches!(o, EventOutcome::Shards(..))
                    };
                    let safe = run.safe_event_choices(c);
                    let i = (safe.iter().copied())
                        .find(|&i| choices[i].every_outcome().all(plain))
                        .or_else(|| safe.first().copied())
                        .ok_or("every choice ends the run")?;
                    run.choose_event(c, i)?;
                }
                EventStep::Remove => {
                    let first = *run.removable(c).first().ok_or("nothing to remove")?;
                    run.event_card(c, first)?;
                }
                EventStep::Copy => {
                    let first = *run.copyable(c).first().ok_or("nothing to copy")?;
                    run.event_card(c, first)?;
                }
                EventStep::Swap => {
                    let first = *run.swappable(c).first().ok_or("nothing to swap")?;
                    run.event_card(c, first)?;
                }
                EventStep::Staple(cards)
                | EventStep::Rare(cards)
                | EventStep::SwapOffer { cards, .. } => run.event_card(c, cards[0])?,
                EventStep::Done => run.leave_event(c)?,
            },
            RunState::Shop(_) => run.leave_reminder()?,
            RunState::Gear(_) => run.take_gear(c, None)?,
            other => return Err(format!("can't go on plainly from {other:?}")),
        }
    }
    Err("a node that never ends".into())
}

/// Saves the run as the game does, through its file format, and reads it back.
fn reload(c: &Content, save: &RunSave) -> Result<Run, String> {
    let text = ron::to_string(save).map_err(|e| format!("can't write the save: {e}"))?;
    let back: RunSave = ron::from_str(&text).map_err(|e| format!("can't read the save: {e}"))?;
    back.restore(c)
}

/// Refuses a step that names an unknown card, power, enemy or event: a typo would make its `Cannot` pass.
fn known(c: &Content, s: &RunScenario, step: &RunStep) -> Result<(), String> {
    if let Some(id) = s.gear.iter().find(|id| c.piece(id).is_none()) {
        return Err(format!("unknown piece `{id}`"));
    }
    match step {
        RunStep::Take(ids) => ids.iter().try_for_each(|id| card(c, id).map(|_| ())),
        RunStep::Pick(id)
        | RunStep::Swap(id)
        | RunStep::Upgrade(id)
        | RunStep::RemoveForShards(id) => card(c, id).map(|_| ()),
        RunStep::Equip(powers) => {
            let class = c
                .archetype(&s.class)
                .ok_or(format!("unknown class `{}`", s.class))?;
            match powers
                .iter()
                .find(|p| !class.powers.iter().any(|x| &x.id == *p))
            {
                Some(p) => Err(format!("unknown power `{p}` of {}", s.class)),
                None => Ok(()),
            }
        }
        RunStep::Wear(id) | RunStep::TakeOff(id) | RunStep::SellGear(id) => c
            .piece(id)
            .map(|_| ())
            .ok_or(format!("unknown piece `{id}`")),
        RunStep::Go(Place::Named(id))
        | RunStep::ClimbTo(Place::Named(id))
        | RunStep::ReloadInside(Place::Named(id)) => {
            if c.enemy(id).is_some() || c.events.iter().any(|e| &e.id == id) {
                Ok(())
            } else {
                Err(format!("unknown enemy or event id `{id}`"))
            }
        }
        RunStep::Can(inner) | RunStep::Cannot(inner) => known(c, s, inner),
        _ => Ok(()),
    }
}

/// Does `step` on `run`.
pub(crate) fn run_step(
    c: &Content,
    s: &RunScenario,
    run: &mut Run,
    step: &RunStep,
) -> Result<(), String> {
    known(c, s, step)?;
    match step {
        RunStep::Go(p) => {
            let at = next_of(run, p)?;
            enter(c, run, at)
        }
        RunStep::ClimbTo(p) => climb_to(c, run, p),
        RunStep::Win => run.finish(c, Outcome::Won, run.start_life),
        RunStep::WinWith(life) => run.finish(c, Outcome::Won, *life),
        RunStep::Lose => run.finish(c, Outcome::Lost, 0),
        RunStep::Take(want) => take(c, run, want),
        RunStep::TakeFirst(n) => run.take(c, &(0..*n).collect::<Vec<_>>()),
        RunStep::Choose(i) => run.choose_event(c, *i),
        RunStep::Pick(id) => run.event_card(c, card(c, id)?),
        RunStep::PickFirst => pick_first(c, run),
        RunStep::Rest => run.rest(c),
        RunStep::Swap(id) => {
            run.prepare(c)?;
            run.rest_card(c, card(c, id)?)
        }
        RunStep::SwapSlot(slot) => run.rest_swap(c, *slot),
        RunStep::Back => run.rest_back(),
        RunStep::TakeRelic => run.take_chest_relic(),
        RunStep::BuyCard(shelf) => run.buy_card(c, *shelf),
        RunStep::BuyRelic => run.buy_relic(),
        RunStep::RemoveForShards(id) => run.buy_removal(c, card(c, id)?),
        RunStep::Leave => match run.state {
            RunState::Map if run.gear_offered().is_some() => run.take_gear(c, None),
            RunState::Chest(_) => run.leave_chest(),
            RunState::Rest(_) => run.leave_rest(),
            RunState::Event(_) => run.leave_event(c),
            RunState::Shop(_) => run.leave_reminder(),
            RunState::Gear(_) => run.take_gear(c, None),
            ref other => Err(format!("nothing to leave ({other:?})")),
        },
        RunStep::Upgrade(id) => upgrade(c, run, id),
        RunStep::Equip(p) => run.equip(c, p),
        RunStep::StartOn(p) => run.start_on(p),
        RunStep::Raise(stat) => run.raise(c, *stat),
        RunStep::Branch(id, stat) => run.choose_branch(c, id, *stat),
        RunStep::TakeGear(slot) => run.take_gear(c, Some(*slot)),
        RunStep::Wear(id) => run.wear(c, id),
        RunStep::TakeOff(id) => run.take_off(c, id),
        RunStep::BuyGear => run.buy_gear(c),
        RunStep::SellGear(id) => run.sell_gear(c, id),
        RunStep::Reload => {
            let save = run.save().ok_or("only a run on the map is saved")?;
            *run = reload(c, &save)?;
            Ok(())
        }
        RunStep::ReloadInside(p) => {
            let at = next_of(run, p)?;
            let mut save = run.save().ok_or("only a run on the map is saved")?;
            save.commit(at);
            *run = reload(c, &save)?;
            Ok(())
        }
        RunStep::Can(inner) => {
            run_step(c, s, &mut run.clone(), inner).map_err(|e| format!("can't: {e}"))
        }
        RunStep::Cannot(inner) => match run_step(c, s, &mut run.clone(), inner) {
            Ok(()) => Err("can be done".into()),
            Err(_) => Ok(()),
        },
        RunStep::Expect(e) => super::expect::expect(c, s, run, e, &unlocks(s)),
        RunStep::Map(e) => map::check(c, &run.map, run.seed, run.biome, e),
    }
}

/// Climbs, stops played plainly, until a node of kind `p` is next.
fn climb_to(c: &Content, run: &mut Run, p: &Place) -> Result<(), String> {
    for _ in 0..run.map.floors.len() {
        if next_of(run, p).is_ok() {
            return Ok(());
        }
        // Around an elite when one can be: its piece would change what the scenario tells.
        let choices = run.choices();
        let plain = |at: &&NodeRef| {
            run.map
                .node(**at)
                .is_some_and(|n| n.kind != NodeKind::Elite)
        };
        let at = *choices
            .iter()
            .find(plain)
            .or(choices.first())
            .ok_or(format!("no {p:?} before the end ({:?})", run.state))?;
        enter(c, run, at)?;
        plainly(c, run)?;
    }
    Err(format!("no {p:?} on the way up"))
}

/// Takes the cards `want` from the reward on offer.
fn take(c: &Content, run: &mut Run, want: &[String]) -> Result<(), String> {
    let RunState::Reward(offer) = &run.state else {
        return Err(format!("no reward on offer ({:?})", run.state));
    };
    let mut slots = Vec::new();
    for id in want {
        let card = card(c, id)?;
        let slot = (0..offer.len())
            .find(|i| offer[*i] == card && !slots.contains(i))
            .ok_or_else(|| format!("no {id} on offer: {:?}", ids(c, offer)))?;
        slots.push(slot);
    }
    run.take(c, &slots)
}

fn pick_first(c: &Content, run: &mut Run) -> Result<(), String> {
    let RunState::Event(e) = &run.state else {
        return Err(format!("no event ({:?})", run.state));
    };
    let (EventStep::Staple(offer) | EventStep::Rare(offer)) = &e.step else {
        return Err(format!("no offer in this event step ({:?})", e.step));
    };
    let first = *offer.first().ok_or("the offer is empty")?;
    run.event_card(c, first)
}

fn upgrade(c: &Content, run: &mut Run, id: &str) -> Result<(), String> {
    let RunState::Upgrade(offer) = &run.state else {
        return Err(format!("no upgrade on offer ({:?})", run.state));
    };
    let card = card(c, id)?;
    let slot = offer
        .iter()
        .position(|&x| x == card)
        .ok_or_else(|| format!("no {id} on offer: {:?}", ids(c, offer)))?;
    run.upgrade(c, slot)
}
