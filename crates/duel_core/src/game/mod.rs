//! One fight: the player's side against an enemy with card pools.
//!
//! The engine is UI-agnostic: a front end asks for `legal_actions()`, shows
//! them, and calls `apply()` with the one the player picked. Everything that
//! happens is noted in the log (`report/log.rs`), and worded by `describe`.

use crate::card::Registry;
use crate::content::{EnemyDef, PowerDef, Rules};
use crate::rng::Rng;

mod access;
mod battle;
mod chain;
mod effects;
mod enemy;
mod parts;
mod player;
mod report;
mod state;

use chain::{Answered, Chain, ChainLink, LinkKind, Occasion, Opening};
use effects::combinations;
pub use enemy::PoolAi;
pub(crate) use parts::{Board, Queue};
use report::Recorder;
pub(crate) use report::{Back, Deed, Fate, LogEntry, Note, Noted, Public, RelicDid, Shortage};
pub use report::{GameEvent, LinkMark, Place, Spot};
pub use state::*;

#[derive(Clone)]
pub struct Game {
    /// Engine numbers from `data/rules.ron` (zones, hand size, life points, fatigue).
    pub(crate) rules: Rules,
    pub(crate) reg: Registry,
    /// The player's side and the enemy's.
    pub(crate) board: Board,
    /// The enemy: its definition and where it is in its pools.
    pub(crate) enemy_ai: PoolAi,
    /// Set in a versus fight: the pools of another enemy play the player side.
    pub(crate) player_ai: Option<PoolAi>,
    /// The player's turn number (1 = the player's first turn).
    pub(crate) turn: u32,
    pub(crate) player_first: bool,
    /// A lookahead copy (the planner's): its log is never read, so none is kept.
    pub(crate) quiet: bool,
    pub(crate) outcome: Option<Outcome>,
    /// Turns already finished in this fight, both sides. 0 = the fight's first turn.
    half_turn: u32,
    /// The phase of the current turn. In the battle phase there is no main phase 2: no more summons or cards.
    phase: Phase,
    rng: Rng,
    /// Picked costs, waiting triggers and steps, the open prompt and response window.
    pub(crate) queue: Queue,
    /// The power loadout and the active slot.
    pub(crate) powers: Vec<PowerDef>,
    pub(crate) power: usize,
    /// A power was just used: the player picks the next one before anything else.
    pub(crate) choosing_power: bool,
    /// You ended your turn over the hand limit: only discards are legal until the hand is down to it, then the
    /// turn ends.
    pub(crate) discarding: bool,
    /// Steps run one `step()` at a time (see `PlayerSetup::stepping`).
    pub(crate) stepping: bool,
    /// The card the last thing that happened was about, for the screen's highlight.
    pub(crate) focus: Option<(Who, Zone)>,
    /// ATK of the last monster destroyed, as it was on the field (bonuses included): what an effect about "the
    /// monster just destroyed" reads. Example: Spilled Oath burns half of it
    /// (`battle/a_destroyed_monster_counts_its_bonuses`).
    last_destroyed_atk: i32,
    /// The side and zone of the last declared attacker: a trap answering an attack acts on it, with its ATK of the
    /// moment. Example: Reckoning reflects it (`responses/an_answer_to_an_attack_reads_the_attacker`).
    attacking: Option<(Who, usize)>,
    /// Serials of the declared attacker and of its target: a response that replaced either one stops the attack.
    attack_serials: (u32, Option<u32>),
    /// The last serial given to a monster coming onto the field.
    serials: u32,
    /// The log, and what happened for the front end (stepping mode).
    recorder: Recorder,
}

impl Game {
    /// `setup.player_first`: who takes the first turn. `None` picks at random from the seed
    /// (the first fight of a run); later fights alternate.
    pub fn new(
        rules: Rules,
        reg: Registry,
        enemy_def: EnemyDef,
        seed: u64,
        setup: PlayerSetup,
    ) -> Self {
        let player_first = setup.player_first;
        let last_pool = setup.last_pool;
        let pool_turns = setup.pool_turns;
        let (rank_attack, pools_early) = (setup.enemy_attack, setup.pools_early);
        let first_power = setup.first_power;
        let mut g = Self::blank(rules, reg, enemy_def, seed, setup);
        g.enemy_ai.last_pool = last_pool;
        g.enemy_ai.rank_attack = rank_attack;
        g.enemy_ai.pools_early = pools_early;
        if let Some(n) = pool_turns {
            g.enemy_ai.pool_turns = n;
        }
        g.shuffle_deck(Who::Player);
        g.note(LogEntry::FightBegins {
            enemy: g.enemy_ai.def.id.clone(),
            life: g.board.enemy.life_points,
        });
        if g.board.player.life_points < g.board.player.max_life {
            g.note(LogEntry::StartsHurt {
                life: g.board.player.life_points,
            });
        }
        g.place_start_field(Who::Enemy);
        g.start_relics(Who::Player);
        // From here on, what a side has answers what happens to it.
        g.board.player.perks.live = true;
        g.board.enemy.perks.live = true;
        for _ in 0..g.rules.opening_hand {
            g.draw(Who::Player);
        }
        g.mulligan();
        g.player_first = player_first.unwrap_or_else(|| g.rng.below(2) == 0);
        if !g.powers.is_empty() {
            // The draw is kept even when a power is asked for: the seed's stream doesn't change.
            let random = g.rng.below(g.powers.len());
            g.power = first_power
                .filter(|&s| s < g.powers.len())
                .unwrap_or(random);
            g.note(LogEntry::FirstPower {
                power: g.powers[g.power].id.clone(),
            });
            g.emit(GameEvent::PowerChanged { slot: g.power });
        }
        if g.player_first {
            g.note(LogEntry::YouGoFirst);
            g.turn = 1;
            g.note(LogEntry::YourTurn { turn: 1 });
            g.emit(GameEvent::TurnStarted {
                who: Who::Player,
                turn: 1,
            });
            g.enter_phase(Who::Player, Phase::Start);
            g.gain_energy();
            g.first_turn_relics();
            g.enter_phase(Who::Player, Phase::Main);
            // What the opening hand set off (a card that summons itself when drawn).
            g.settle();
        } else {
            g.note(LogEntry::EnemyGoesFirst);
            g.queue.steps.push_back(QueuedStep::Begin(Who::Enemy));
            g.run_steps();
        }
        g.sync_stats();
        g
    }

    /// A fight with nothing played yet: sides, no log, no turn.
    fn blank(
        rules: Rules,
        reg: Registry,
        enemy_def: EnemyDef,
        seed: u64,
        setup: PlayerSetup,
    ) -> Self {
        Game {
            board: Board {
                player: Side {
                    deck: setup.deck,
                    vestiges: setup.extra,
                    max_life: setup.max_life.unwrap_or(rules.player_life_points),
                    energy: if setup.powers.is_empty() {
                        0
                    } else {
                        setup.energy.min(rules.energy.max)
                    },
                    perks: Perks {
                        owned: setup.relics,
                        ..Perks::default()
                    },
                    ..Side::new(
                        setup.life_points.unwrap_or(rules.player_life_points),
                        rules.zones,
                    )
                },
                enemy: Side {
                    perks: Perks {
                        owned: setup.enemy_perks,
                        ..Perks::default()
                    },
                    ..Side::new(enemy_def.life_points, rules.zones)
                },
            },
            player_ai: None,
            enemy_ai: PoolAi::new(enemy_def),
            rules,
            reg,
            turn: 0,
            player_first: true,
            quiet: false,
            outcome: None,
            half_turn: 0,
            phase: Phase::Start,
            rng: Rng::new(seed),
            queue: Queue::default(),
            powers: setup.powers,
            power: 0,
            choosing_power: false,
            discarding: false,
            stepping: setup.stepping,
            focus: None,
            last_destroyed_atk: 0,
            attacking: None,
            attack_serials: (0, None),
            serials: 0,
            recorder: Recorder::default(),
        }
    }

    /// The active power, if the loadout isn't empty.
    pub fn current_power(&self) -> Option<&PowerDef> {
        self.powers.get(self.power)
    }

    /// Enemy steps are waiting for `step()` (stepping mode only): no player action until then.
    pub fn busy(&self) -> bool {
        self.queue.window.is_none()
            && self.queue.prompt.is_none()
            && self.outcome.is_none()
            && !self.queue.steps.is_empty()
    }

    /// Is an effect still to resolve: a chain that waits for its answers, or is under way?
    pub fn resolving(&self) -> bool {
        self.queue.chain.is_some()
    }

    /// Stepping mode: runs queued enemy steps until one shows something (an event or a
    /// response window). Steps that do nothing (an empty zone's attack) don't cost a beat.
    pub fn step(&mut self) {
        let before = self.recorded();
        while self.busy() {
            let Some(s) = self.queue.steps.pop_front() else {
                return;
            };
            self.run_step(s);
            if self.showed(before) || self.queue.window.is_some() || self.queue.prompt.is_some() {
                return;
            }
        }
    }

    /// The phase of the current turn.
    pub fn phase(&self) -> Phase {
        self.phase
    }

    /// `w`'s turn enters `phase` (a new turn always enters its start).
    pub(in crate::game) fn enter_phase(&mut self, w: Who, phase: Phase) {
        if phase != self.phase || phase == Phase::Start {
            self.phase = phase;
            self.emit(GameEvent::PhaseStarted { who: w, phase });
        }
    }

    /// No battle phase on the first turn of the fight.
    fn battle_phase_allowed(&self) -> bool {
        self.half_turn > 0
    }
}
