//! Playing again from a record: Mirror Bot's whole run or one of its fights, watched, or one of the player's fights
//! as practice. The record's run is built again and played through the same methods as the player's, so the screens
//! are the game's own. Nothing is kept: the save is left as it is.

use super::bot::{Bot, Kind, Stash, Watch};
use super::{Screen, Session};
use duel_core::mirror::{Brain, Choice, TrailStep};
use duel_core::record::Move;
use duel_core::run::challenge::{Record, RunResult, Stamp};
use duel_core::run::{NodeKind, NodeRef, Run};

impl Session {
    /// On the comparison with Mirror Bot shown and done, and the bot of this game is the one that was raced (another
    /// would play another run).
    pub fn can_watch(&self) -> bool {
        let stamp = Stamp::now(&self.content);
        let over = self.flow.challenge_over();
        let watchable = |r: &Record| r.stamp == stamp && r.mirror.is_some();
        self.screen == Screen::ChallengeOver
            && self.shows_mirror()
            && over.is_some_and(|o| watchable(&o.record))
    }

    /// Starts Mirror Bot's run again, on the map.
    pub fn start_watch(&mut self) {
        if !self.can_watch() || !self.detach(Kind::Run, &[]) {
            return;
        }
        self.screen = self.map_screen();
        self.begin_journal();
    }

    /// The route's picked stop is a fight: it can be played again, or watched if the route is the bot's.
    pub fn can_replay_stop(&self) -> bool {
        let fight = self
            .mirror
            .picked_stop()
            .and_then(|(leg, s)| leg.map.node(s.node));
        self.screen == Screen::Route && fight.is_some_and(|n| n.kind.fights())
    }

    /// Starts that fight again, as it was: the same enemy, deck, powers and draw.
    pub fn replay_stop(&mut self) {
        if !self.can_replay_stop() {
            return;
        }
        let (Some(route), Some((_, stop))) = (self.mirror.route(), self.mirror.picked_stop())
        else {
            return;
        };
        let (node, at, bot) = (stop.node, stop.at, route.bot);
        let record = self.flow.challenge_over().map(|o| &o.record);
        let Some(record) = record else { return };
        let trail = if bot {
            &record.mirror_trail
        } else {
            &record.trail
        };
        let before = trail[..at.min(trail.len())].to_vec();
        let kind = if bot { Kind::Fight } else { Kind::Practice };
        if !self.detach(kind, &before) {
            return;
        }
        match self.mirror.take_bot() {
            Some(mut bot) => {
                self.watch_node(&mut bot, node);
                self.mirror.put_bot(bot);
            }
            None => self.enter_fight(node),
        }
    }

    /// Puts the record's run, as it was after `trail`, in the place of the player's.
    fn detach(&mut self, kind: Kind, trail: &[TrailStep]) -> bool {
        let Some(record) = self.flow.challenge_over().map(|o| &o.record) else {
            return false;
        };
        let (seed, class) = (record.seed, record.archetype.clone());
        let run =
            Run::of_any_class(&self.content, &class, seed, &record.unlocks).and_then(|mut run| {
                run.begin_with(&self.content, &record.start);
                for step in trail {
                    step.apply(&self.content, &mut run)?;
                }
                Ok(run)
            });
        let run = match run {
            Ok(run) => run,
            Err(e) => {
                self.error = Some(e);
                return false;
            }
        };
        let bot = (kind != Kind::Practice).then(|| {
            Box::new(Bot {
                brain: Brain::new(&run, self.mirror.limits()),
                fight: None,
                shown: None,
            })
        });
        let mine = Stash {
            run: self.flow.replace_run(Some(run)),
            seed: std::mem::replace(&mut self.seed, seed),
            fight: self.bout.set_aside(class),
            record: std::mem::take(&mut self.record),
        };
        self.mirror.start_watch(Watch { kind, bot, mine });
        self.flow.forget_picks();
        self.pages.set_inventory(None);
        self.error = None;
        self.bout.close();
        true
    }

    /// One move of the bot in a fight, or one choice on the way (a pick is highlighted a step before it is taken).
    /// Does nothing over another screen (options, help). The bot's result once its run is over: the comparison is
    /// back then.
    pub fn watch_step(&mut self) -> Option<RunResult> {
        let mut bot = self.mirror.take_bot()?;
        if self.screen.in_run()
            && let Err(e) = self.bot_acts(&mut bot)
        {
            self.error = Some(e);
        }
        // One fight watched may be over already.
        self.mirror.watch_kind()?;
        self.mirror.put_bot(bot);
        let over = self.flow.run().and_then(RunResult::of);
        // A lost fight is shown until the next step, which ends the run.
        if over.is_some() {
            self.stop_watch();
        }
        over
    }

    /// Back to the comparison, or to the route a fight was started from.
    pub fn stop_watch(&mut self) {
        let Some(kind) = self.mirror.watch_kind() else {
            return;
        };
        self.drop_watch();
        self.screen = match kind {
            Kind::Run => Screen::ChallengeOver,
            Kind::Fight | Kind::Practice => Screen::Route,
        };
    }

    /// Gives the session back what it held of the player's run.
    pub(super) fn drop_watch(&mut self) {
        let Some(mine) = self.mirror.end_watch() else {
            return;
        };
        self.flow.replace_run(mine.run);
        self.seed = mine.seed;
        self.bout.restore(mine.fight);
        self.record = mine.record;
        self.flow.forget_picks();
        self.error = None;
        self.bout.close();
    }

    fn bot_acts(&mut self, bot: &mut Bot) -> Result<(), String> {
        if self.screen == Screen::Fight {
            let (Some(g), Some(brain)) = (self.bout.game(), &mut bot.fight) else {
                return Ok(());
            };
            match brain.next(g) {
                Some(Move::Step) => self.next(),
                Some(Move::Act(i)) => self.apply(i),
                None => {
                    if let Some((outcome, life)) = brain.end(g) {
                        bot.fight = None;
                        if self.mirror.watch_kind() == Some(Kind::Fight) {
                            self.stop_watch();
                        } else {
                            self.finish_run(outcome, life);
                        }
                    }
                }
            }
            return Ok(());
        }
        let choice = match bot.shown.take() {
            Some(choice) => choice,
            None => {
                let Some(run) = self.flow.run() else {
                    return Ok(());
                };
                let choice = bot.brain.choose(&self.content, run)?;
                if self.flow.highlight(&choice) {
                    bot.shown = Some(choice);
                    return Ok(());
                }
                choice
            }
        };
        self.make(bot, choice)
    }

    fn make(&mut self, bot: &mut Bot, choice: Choice) -> Result<(), String> {
        match choice {
            Choice::Equip(ids) => {
                if let Some(run) = self.flow.run_in_progress() {
                    run.equip(&self.content, &ids)?;
                }
            }
            Choice::StartOn(id) => {
                if let Some(run) = self.flow.run_in_progress() {
                    run.start_on(&id)?;
                }
            }
            Choice::Raise(stat) => {
                if let Some(run) = self.flow.run_in_progress() {
                    run.raise(&self.content, stat)?;
                }
            }
            Choice::Node(node) => self.watch_node(bot, node),
            Choice::Take(_) => self.take_rewards(),
            Choice::TakeRelic => self.take_chest_relic(),
            Choice::LeaveChest => self.leave_chest(),
            Choice::BuyCard(slot) => self.buy_slot(slot),
            Choice::BuyRelic => self.buy_relic(),
            Choice::BuyRemoval(_) => self.take_card(),
            Choice::LeaveReminder => self.leave_shop(),
            Choice::Upgrade(_) => self.take_upgrade(),
            Choice::TakeGear(_) => self.take_gear(),
            Choice::BuyGear => self.buy_gear(),
            choice @ (Choice::Branch(..)
            | Choice::Wear(_)
            | Choice::TakeOff(_)
            | Choice::SellGear(_)) => {
                if let Some(run) = self.flow.run_in_progress() {
                    choice.apply(&self.content, run)?;
                }
            }
            Choice::Rest => self.rest(),
            Choice::Prepare => self.prepare(),
            Choice::RestCard(_) | Choice::RestSwap(_) | Choice::EventCard(_) => self.take_card(),
            Choice::RestBack => self.card_back(),
            Choice::LeaveRest => self.leave_rest(),
            Choice::EventChoice(i) => self.choose_event(i),
            Choice::LeaveEvent => self.leave_event(),
        }
        Ok(())
    }

    /// A fight starts at once, the powers equipped already: no powers screen.
    fn watch_node(&mut self, bot: &mut Bot, node: NodeRef) {
        let Some(run) = self.flow.run() else { return };
        let kind = run.map.node(node).map(|n| n.kind);
        if kind.is_some_and(NodeKind::fights) {
            bot.fight = Some(bot.brain.fight(run, node));
            self.enter_fight(node);
        } else {
            self.pick_node(node);
        }
    }
}
