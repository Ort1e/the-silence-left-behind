//! What happened in the fight, as data: a front end plays these events instead of reading the log.
//! Recorded only in stepping mode, so simulations pay nothing. `tests/events/` rebuilds the
//! fight from them: a card moved without an event fails it.

use crate::card::CardId;
use crate::game::Noted;
use crate::game::{Game, Outcome, Phase, Who, Zone};

/// Where a card is, or goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Place {
    pub who: Who,
    pub spot: Spot,
}

/// An index is the card's position before it leaves (`from`) or once it has arrived (`to`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    /// No position: the order of a deck is hidden.
    Deck,
    Hand(usize),
    Graveyard(usize),
    Banished(usize),
    Extra(usize),
    Monster(usize),
    SpellTrap(usize),
    /// The field zone.
    Field,
    /// An Effigy material under the monster in `zone`.
    Attached {
        zone: usize,
        index: usize,
    },
    /// Held while its costs are paid or its effect resolves.
    Played,
    /// Out of the fight: the enemy's card pool.
    Outside,
}

/// One link of a chain as told: its number is its place in the list, from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkMark {
    pub who: Who,
    /// `None`: your power.
    pub card: Option<CardId>,
    /// Where the card is now (a power: nowhere).
    pub spot: Option<Spot>,
    pub negated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameEvent {
    /// `face_down`: it arrives set. The card is always the real one: a front end hides
    /// the enemy's set cards and the decks itself.
    Moved {
        card: CardId,
        from: Place,
        to: Place,
        face_down: bool,
    },
    Shuffled {
        who: Who,
    },
    /// The face-down monster in `zone` turns face-up. Its ATK and DEF start at the printed values.
    TurnedUp {
        who: Who,
        zone: usize,
        card: CardId,
        attack_position: bool,
    },
    /// The face-up monster in `zone` is turned face-down, in defense position: it loses all that affected it.
    /// Its ATK and DEF are the printed ones again.
    TurnedDown {
        who: Who,
        zone: usize,
        card: CardId,
    },
    /// The face-up monster in `zone` is now in attack position or, not, in defense position.
    PositionChanged {
        who: Who,
        zone: usize,
        attack_position: bool,
    },
    /// The equip spell in `spell_trap` goes on the monster in zone `monster`.
    Equipped {
        who: Who,
        spell_trap: usize,
        monster: usize,
    },
    /// `target: None` = direct attack. `defender`: the monster attacked, unless it is face-down.
    Attack {
        who: Who,
        zone: usize,
        target: Option<usize>,
        attacker: CardId,
        defender: Option<CardId>,
    },
    /// The attack declared last goes through: damage and destruction follow.
    Strike {
        who: Who,
        zone: usize,
        target: Option<usize>,
    },
    /// A card (or a power: `card: None`) is activated. `place`: where the card is then.
    Activated {
        who: Who,
        card: Option<CardId>,
        place: Option<Place>,
    },
    /// The links of a chain that has had two or more, each time one is added or about to resolve (`resolving`: the last
    /// one); empty once it is over. A chain of one link is never told.
    Chain {
        links: Vec<LinkMark>,
        resolving: bool,
    },
    /// The effect of this card, or its attack, doesn't happen. `by`: the monster that negates it
    /// with nothing activated (a trap tells its own activation).
    Negated {
        card: CardId,
        by: Option<CardId>,
    },
    LifeChanged {
        who: Who,
        from: i32,
        to: i32,
        /// Paid as a cost: not damage.
        paid: bool,
    },
    /// A draw from an empty deck: the counter is now `count`.
    Fatigue {
        who: Who,
        count: u32,
    },
    Counters {
        who: Who,
        zone: Zone,
        count: u32,
    },
    /// Shown ATK / DEF of a monster, and whether it is kept from attacking. One that arrives starts
    /// at its printed values, free to attack.
    StatsChanged {
        who: Who,
        zone: usize,
        atk: i32,
        def: i32,
        cannot_attack: bool,
        /// Its effects are negated.
        negated: bool,
    },
    /// The player's power energy is now `to`.
    Energy {
        to: u32,
    },
    /// The active power is now the one in this slot of the loadout.
    PowerChanged {
        slot: usize,
    },
    TurnStarted {
        who: Who,
        turn: u32,
    },
    /// `who`'s life fell to a threshold of its `acts_at_life`: act number `act` (the second act is 2) begins.
    ActBegan {
        who: Who,
        act: u32,
    },
    /// `who`'s turn entered `phase`.
    PhaseStarted {
        who: Who,
        phase: Phase,
    },
    /// The enemy's fixed card activates from its usual zone (`fixed_zone`): nothing moves.
    SameSpot {
        who: Who,
    },
    /// Line `index` of the log was noted.
    Logged(usize),
    Ended(Outcome),
}

impl GameEvent {
    /// Is it worth a beat of the enemy's turn? The others go with what comes next.
    fn shows(&self) -> bool {
        !matches!(
            self,
            GameEvent::Logged(_)
                | GameEvent::Shuffled { .. }
                | GameEvent::Energy { .. }
                | GameEvent::StatsChanged { .. }
                | GameEvent::Counters { .. }
                | GameEvent::PhaseStarted { .. }
                | GameEvent::Chain { .. }
        )
    }
}

/// What is shown of a monster beside its card: ATK, DEF, kept from attacking, negated.
type Shown = (i32, i32, bool, bool);

/// The fight's log, the events not taken yet, and what was last told for each monster zone (player, enemy).
#[derive(Debug, Clone, Default)]
pub(in crate::game) struct Recorder {
    /// What happened, one entry per line.
    pub(in crate::game) log: Vec<Noted>,
    events: Vec<GameEvent>,
    told: [Vec<Option<Shown>>; 2],
}

impl Recorder {
    fn told(&mut self, w: Who, zone: usize) -> &mut Option<Shown> {
        let side = &mut self.told[usize::from(w == Who::Enemy)];
        if side.len() <= zone {
            side.resize(zone + 1, None);
        }
        &mut side[zone]
    }
}

impl Game {
    /// The events since the last call, oldest first (empty unless `stepping`).
    pub fn take_events(&mut self) -> Vec<GameEvent> {
        std::mem::take(&mut self.recorder.events)
    }

    pub(in crate::game) fn recorded(&self) -> usize {
        self.recorder.events.len()
    }

    /// Did something to show happen since `recorded()` was `before`?
    pub(in crate::game) fn showed(&self, before: usize) -> bool {
        self.recorder.events[before..].iter().any(GameEvent::shows)
    }

    pub(in crate::game) fn emit(&mut self, e: GameEvent) {
        if self.stepping {
            self.recorder.events.push(e);
        }
    }

    /// `w`'s `card` moves, face up.
    pub(in crate::game) fn emit_move(&mut self, w: Who, card: CardId, from: Spot, to: Spot) {
        self.emit_faced(w, card, [from, to], false);
        self.gear_on_move(w, card, from, to);
    }

    /// `w`'s `card` moves, face down.
    pub(in crate::game) fn emit_move_down(&mut self, w: Who, card: CardId, from: Spot, to: Spot) {
        self.emit_faced(w, card, [from, to], true);
    }

    fn emit_faced(&mut self, w: Who, card: CardId, [from, to]: [Spot; 2], face_down: bool) {
        if !self.stepping {
            return;
        }
        if let Spot::Monster(z) = to {
            self.told_printed(w, z, card);
        }
        let place = |spot| Place { who: w, spot };
        self.emit(GameEvent::Moved {
            card,
            from: place(from),
            to: place(to),
            face_down,
        });
    }

    /// A front end shows `card`'s printed ATK and DEF from now on.
    pub(in crate::game) fn told_printed(&mut self, w: Who, zone: usize, card: CardId) {
        let d = self.card(card);
        let printed = (d.atk, d.def, false, false);
        *self.recorder.told(w, zone) = Some(printed);
    }

    pub(in crate::game) fn emit_activated(&mut self, w: Who, card: CardId, spot: Spot) {
        self.emit(GameEvent::Activated {
            who: w,
            card: Some(card),
            place: Some(Place { who: w, spot }),
        });
    }

    /// Reports the monsters whose shown ATK, DEF or hold changed since the last call: they come
    /// from many places, so they are compared rather than reported where they change.
    pub(in crate::game) fn sync_stats(&mut self) {
        if !self.stepping {
            return;
        }
        for who in [Who::Player, Who::Enemy] {
            for zone in 0..self.side(who).monsters.len() {
                // Those of a face-down monster are hidden.
                let Some(m) = &self.side(who).monsters[zone] else {
                    continue;
                };
                let negated = m.negated;
                let held = m.cannot_attack || m.cannot_attack_next > 0;
                if self.face_down(who, zone) {
                    continue;
                }
                let (atk, def) = (self.atk(who, zone), self.def(who, zone));
                let told = self.recorder.told(who, zone);
                if *told != Some((atk, def, held, negated)) {
                    *told = Some((atk, def, held, negated));
                    self.emit(GameEvent::StatsChanged {
                        who,
                        zone,
                        atk,
                        def,
                        cannot_attack: held,
                        negated,
                    });
                }
            }
        }
    }
}
