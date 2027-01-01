//! Plays a run scenario: a new run of the class and seed, then each step through `Run`'s own methods, as a front
//! end would. A failure names the seed, the step and what was there instead.

use super::{Place, RunScenario, RunStep, map};
use crate::Outcome;
use crate::card::CardId;
use crate::content::{Content, EventOutcome};
use crate::run::{Choice, EventStep, NodeKind, NodeRef, Run, RunSave, RunState, TrailStep, Unlock};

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
            r.begin_with(
                c,
                &crate::run::Start {
                    pieces,
                    level,
                    starting: s.starting.clone(),
                },
            );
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
    // The map save and the steps done since it was made, as the game's save holds them while off the map.
    let map = run.save();
    let mut p = Playing {
        run: &mut run,
        map,
        since: Vec::new(),
    };
    for step in &s.steps {
        match run_step(c, s, &mut p, step) {
            Ok(()) => {
                if p.run.state == RunState::Map {
                    p.map = p.run.save();
                    p.since.clear();
                }
                out.steps.push(Ok(p.run.clone()))
            }
            Err(e) => {
                out.steps.push(Err(e));
                break;
            }
        }
    }
    out
}

/// A run being played by a scenario: the run, the save of it as it was last on the map, and the steps done
/// since (as the game's save holds them while the run is off the map).
pub(crate) struct Playing<'a> {
    pub run: &'a mut Run,
    pub map: Option<RunSave>,
    pub since: Vec<TrailStep>,
}

impl Playing<'_> {
    /// Records `step` in `since`, when the run is off the map and it isn't a going to a fight node.
    fn trace(&mut self, step: TrailStep) {
        if self.run.state == RunState::Map {
            return;
        }
        let to_fight = match &step {
            TrailStep::Do(Choice::Node(n)) => {
                self.run.map.node(*n).is_some_and(|n| n.kind.fights())
            }
            _ => false,
        };
        if !to_fight {
            self.since.push(step);
        }
    }

    /// Runs `inner` on a throwaway copy of the run, for `Can` and `Cannot`.
    fn on_copy(&mut self, c: &Content, s: &RunScenario, inner: &RunStep) -> Result<(), String> {
        let mut copy = self.run.clone();
        let mut p = Playing {
            run: &mut copy,
            map: None,
            since: Vec::new(),
        };
        run_step(c, s, &mut p, inner)
    }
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
            RunState::Fight => run.end_fight(c, Outcome::Won, run.start_life, None)?,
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

/// Saves the run with the steps done since the map, both through the file format, and reads the run back.
fn reload_steps(c: &Content, save: &RunSave, since: &[TrailStep]) -> Result<Run, String> {
    let text = ron::to_string(save).map_err(|e| format!("can't write the save: {e}"))?;
    let save: RunSave = ron::from_str(&text).map_err(|e| format!("can't read the save: {e}"))?;
    let text = ron::to_string(since).map_err(|e| format!("can't write the steps: {e}"))?;
    let steps: Vec<TrailStep> =
        ron::from_str(&text).map_err(|e| format!("can't read the steps: {e}"))?;
    save.restore_steps(c, &steps)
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

/// Does `step` on the run: the steps inside a node in `node_step`, the others in `map_step`.
pub(crate) fn run_step(
    c: &Content,
    s: &RunScenario,
    p: &mut Playing,
    step: &RunStep,
) -> Result<(), String> {
    known(c, s, step)?;
    match step {
        RunStep::Win
        | RunStep::WinWith(_)
        | RunStep::Lose
        | RunStep::Take(_)
        | RunStep::TakeFirst(_)
        | RunStep::Choose(_)
        | RunStep::Pick(_)
        | RunStep::PickFirst
        | RunStep::Rest
        | RunStep::Swap(_)
        | RunStep::SwapSlot(_)
        | RunStep::Back
        | RunStep::Leave
        | RunStep::TakeRelic
        | RunStep::BuyCard(_)
        | RunStep::BuyRelic
        | RunStep::RemoveForShards(_)
        | RunStep::Upgrade(_) => node_step(c, p, step),
        _ => map_step(c, s, p, step),
    }
}

/// A step done inside a node: a fight's end, a reward, an event, a rest site, a chest, the Reminder.
fn node_step(c: &Content, p: &mut Playing, step: &RunStep) -> Result<(), String> {
    match step {
        RunStep::Win => {
            let life = p.run.start_life;
            p.run.end_fight(c, Outcome::Won, life, None)?;
            p.trace(TrailStep::fought(Outcome::Won, life, None));
        }
        RunStep::WinWith(life) => {
            p.run.end_fight(c, Outcome::Won, *life, None)?;
            p.trace(TrailStep::fought(Outcome::Won, *life, None));
        }
        RunStep::Lose => {
            p.run.end_fight(c, Outcome::Lost, 0, None)?;
            p.trace(TrailStep::fought(Outcome::Lost, 0, None));
        }
        RunStep::Take(_) | RunStep::TakeFirst(_) => return reward_take(c, p, step),
        RunStep::Choose(i) => {
            p.run.choose_event(c, *i)?;
            p.trace(TrailStep::Do(Choice::EventChoice(*i)));
        }
        RunStep::Pick(id) => {
            let card = card(c, id)?;
            p.run.event_card(c, card)?;
            p.trace(TrailStep::Do(Choice::EventCard(card)));
        }
        RunStep::PickFirst => {
            let first = pick_first(c, p.run)?;
            p.trace(TrailStep::Do(Choice::EventCard(first)));
        }
        RunStep::Rest => {
            p.run.rest(c)?;
            p.trace(TrailStep::Do(Choice::Rest));
        }
        RunStep::Swap(id) => {
            let card = card(c, id)?;
            p.run.prepare(c)?;
            p.trace(TrailStep::Do(Choice::Prepare));
            p.run.rest_card(c, card)?;
            p.trace(TrailStep::Do(Choice::RestCard(card)));
        }
        RunStep::SwapSlot(slot) => {
            p.run.rest_swap(c, *slot)?;
            p.trace(TrailStep::Do(Choice::RestSwap(*slot)));
        }
        RunStep::Back => {
            p.run.rest_back()?;
            p.trace(TrailStep::Back);
        }
        RunStep::TakeRelic => {
            p.run.take_chest_relic()?;
            p.trace(TrailStep::Do(Choice::TakeRelic));
        }
        RunStep::BuyCard(shelf) => {
            p.run.buy_card(c, *shelf)?;
            p.trace(TrailStep::Do(Choice::BuyCard(*shelf)));
        }
        RunStep::BuyRelic => {
            p.run.buy_relic()?;
            p.trace(TrailStep::Do(Choice::BuyRelic));
        }
        RunStep::RemoveForShards(id) => {
            let card = card(c, id)?;
            p.run.buy_removal(c, card)?;
            p.trace(TrailStep::Do(Choice::BuyRemoval(card)));
        }
        RunStep::Leave => return leave(c, p),
        RunStep::Upgrade(id) => {
            let slot = upgrade(c, p.run, id)?;
            p.trace(TrailStep::Do(Choice::Upgrade(slot)));
        }
        _ => unreachable!("a step inside a node"),
    }
    Ok(())
}

/// Takes from the reward on offer, as the step says.
fn reward_take(c: &Content, p: &mut Playing, step: &RunStep) -> Result<(), String> {
    let slots = match step {
        RunStep::Take(want) => take(c, p.run, want)?,
        RunStep::TakeFirst(n) => {
            let slots: Vec<usize> = (0..*n).collect();
            p.run.take(c, &slots)?;
            slots
        }
        _ => unreachable!("a reward taken"),
    };
    p.trace(TrailStep::Do(Choice::Take(slots)));
    Ok(())
}

/// Leaves the node the run is in (a chest, a rest site, an event, the Reminder, the gear offer).
fn leave(c: &Content, p: &mut Playing) -> Result<(), String> {
    let step = match p.run.state {
        RunState::Chest(_) => {
            p.run.leave_chest()?;
            TrailStep::Do(Choice::LeaveChest)
        }
        RunState::Rest(_) => {
            p.run.leave_rest()?;
            TrailStep::Do(Choice::LeaveRest)
        }
        RunState::Event(_) => {
            p.run.leave_event(c)?;
            TrailStep::Do(Choice::LeaveEvent)
        }
        RunState::Shop(_) => {
            p.run.leave_reminder()?;
            TrailStep::Do(Choice::LeaveReminder)
        }
        RunState::Gear(_) => {
            p.run.take_gear(c, None)?;
            TrailStep::Do(Choice::TakeGear(None))
        }
        ref other => return Err(format!("nothing to leave ({other:?})")),
    };
    p.trace(step);
    Ok(())
}

/// A step on the map or about the run: the node to go to, the powers, the gear, closing the game, checks.
fn map_step(c: &Content, s: &RunScenario, p: &mut Playing, step: &RunStep) -> Result<(), String> {
    match step {
        RunStep::Go(place) => {
            let at = next_of(p.run, place)?;
            let step = TrailStep::Do(Choice::Node(at));
            enter(c, p.run, at)?;
            p.trace(step);
        }
        RunStep::ClimbTo(place) => climb_to(c, p.run, place)?,
        RunStep::Equip(powers) => {
            p.run.equip(c, powers)?;
            p.trace(TrailStep::Do(Choice::Equip(powers.clone())));
        }
        RunStep::StartOn(power) => {
            p.run.start_on(power)?;
            p.trace(TrailStep::Do(Choice::StartOn(power.clone())));
        }
        RunStep::Raise(stat) => {
            p.run.raise(c, *stat)?;
            p.trace(TrailStep::Do(Choice::Raise(*stat)));
        }
        RunStep::Branch(id, stat) => {
            p.run.choose_branch(c, id, *stat)?;
            p.trace(TrailStep::Do(Choice::Branch(id.clone(), *stat)));
        }
        RunStep::TakeGear(slot) => {
            p.run.take_gear(c, Some(*slot))?;
            p.trace(TrailStep::Do(Choice::TakeGear(Some(*slot))));
        }
        RunStep::Wear(id) => {
            p.run.wear(c, id)?;
            p.trace(TrailStep::Do(Choice::Wear(id.clone())));
        }
        RunStep::TakeOff(id) => {
            p.run.take_off(c, id)?;
            p.trace(TrailStep::Do(Choice::TakeOff(id.clone())));
        }
        RunStep::BuyGear => {
            p.run.buy_gear(c)?;
            p.trace(TrailStep::Do(Choice::BuyGear));
        }
        RunStep::SellGear(id) => {
            p.run.sell_gear(c, id)?;
            p.trace(TrailStep::Do(Choice::SellGear(id.clone())));
        }
        RunStep::Reload => {
            // Closed now: on the map the save stands alone; off it, the map save and the steps since go
            // with it, the node the run is at committed.
            if p.run.state == RunState::Map {
                let save = p.run.save().ok_or("only a run on the map is saved")?;
                *p.run = reload(c, &save)?;
            } else {
                let mut save = p.map.clone().ok_or("no map save")?;
                save.commit(p.run.at().ok_or("off the map, at a node")?);
                *p.run = reload_steps(c, &save, &p.since)?;
            }
            p.map = p.run.save();
            p.since.clear();
        }
        RunStep::ReloadInside(place) => {
            let at = next_of(p.run, place)?;
            let mut save = p.run.save().ok_or("only a run on the map is saved")?;
            save.commit(at);
            *p.run = reload(c, &save)?;
            p.map = p.run.save();
            p.since.clear();
        }
        RunStep::Can(inner) => return p.on_copy(c, s, inner).map_err(|e| format!("can't: {e}")),
        RunStep::Cannot(inner) => {
            return match p.on_copy(c, s, inner) {
                Ok(()) => Err("can be done".into()),
                Err(_) => Ok(()),
            };
        }
        RunStep::Expect(e) => return super::expect::expect(c, s, p.run, e, &unlocks(s)),
        RunStep::Map(e) => return map::check(c, &p.run.map, p.run.seed, p.run.biome, e),
        _ => unreachable!("a step on the map"),
    }
    Ok(())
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

/// Takes the cards `want` from the reward on offer; the slots taken.
fn take(c: &Content, run: &mut Run, want: &[String]) -> Result<Vec<usize>, String> {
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
    run.take(c, &slots)?;
    Ok(slots)
}

/// Takes the first card of the event's offer; the card taken.
fn pick_first(c: &Content, run: &mut Run) -> Result<CardId, String> {
    let RunState::Event(e) = &run.state else {
        return Err(format!("no event ({:?})", run.state));
    };
    let (EventStep::Staple(offer) | EventStep::Rare(offer)) = &e.step else {
        return Err(format!("no offer in this event step ({:?})", e.step));
    };
    let first = *offer.first().ok_or("the offer is empty")?;
    run.event_card(c, first)?;
    Ok(first)
}

/// Takes the boss's upgrade of `id`; the slot taken.
fn upgrade(c: &Content, run: &mut Run, id: &str) -> Result<usize, String> {
    let RunState::Upgrade(offer) = &run.state else {
        return Err(format!("no upgrade on offer ({:?})", run.state));
    };
    let card = card(c, id)?;
    let slot = offer
        .iter()
        .position(|&x| x == card)
        .ok_or_else(|| format!("no {id} on offer: {:?}", ids(c, offer)))?;
    run.upgrade(c, slot)?;
    Ok(slot)
}
