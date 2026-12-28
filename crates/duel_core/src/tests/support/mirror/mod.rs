//! The mirror: both sides of a fight, changed only by its events.

use crate::card::Trigger;
use crate::game::{Phase, Zone};
use crate::tests::*;

mod checks;
mod side;

use side::MirrorSide;

#[derive(Debug, Clone, PartialEq)]
pub(in crate::tests) struct Mirror {
    player: MirrorSide,
    enemy: MirrorSide,
    energy: u32,
    power: usize,
    turns: (u32, u32),
    phase: Phase,
    outcome: Option<Outcome>,
    log: usize,
    /// Activated cards and attackers: what can be negated.
    declared: Vec<CardId>,
}

impl Mirror {
    /// What the engine holds now.
    fn of(g: &Game) -> Mirror {
        Mirror {
            player: MirrorSide::of(g, Who::Player),
            enemy: MirrorSide::of(g, Who::Enemy),
            energy: g.board.player.energy,
            power: g.power,
            turns: (g.turn, g.enemy_ai.turns),
            phase: g.phase(),
            outcome: g.outcome,
            log: g.log().len(),
            declared: vec![],
        }
    }

    pub(in crate::tests) fn assert_same(&self, g: &Game, when: &str) {
        let mut engine = Mirror {
            declared: self.declared.clone(),
            ..Mirror::of(g)
        };
        // A spell waits there for its discard cost.
        if let Some(Prompt::DiscardCost {
            card,
            trigger: Trigger::OnActivate,
            ..
        }) = &g.queue.prompt
        {
            engine.player.played.push(*card);
        }
        // Or for its link to resolve.
        engine.player.played.extend(g.in_play(Who::Player));
        assert_eq!(*self, engine, "{when}");
    }

    /// The fight before its first event: full decks, empty field.
    pub(in crate::tests) fn start(c: &Content, g: &Game, setup: &Setup) -> Mirror {
        let starter = &c.archetype("dirgewrought").unwrap().starter;
        let (mut deck, mut extra) = (c.expand(&starter.main), c.expand(&starter.extra));
        for id in &setup.add {
            let card = c.cards.find(id).unwrap();
            let pile = if c.cards.get(card).kind.is_vestige() {
                &mut extra
            } else {
                &mut deck
            };
            pile.push(card);
        }
        deck.sort_unstable();
        let side = |deck, extra, life| MirrorSide {
            deck,
            hand: vec![],
            graveyard: vec![],
            banished: vec![],
            extra,
            monsters: vec![None; g.rules.zones],
            spell_traps: vec![None; g.rules.zones],
            field_spell: None,
            played: vec![],
            life,
            fatigue: 0,
        };
        Mirror {
            player: side(
                deck,
                extra,
                setup.player_life.unwrap_or(g.rules.player_life_points),
            ),
            enemy: side(vec![], vec![], g.enemy_ai.def.life_points),
            energy: 0,
            power: 0,
            turns: (0, 0),
            phase: Phase::Start,
            outcome: None,
            log: 0,
            declared: vec![],
        }
    }

    fn side(&mut self, w: Who) -> &mut MirrorSide {
        match w {
            Who::Player => &mut self.player,
            Who::Enemy => &mut self.enemy,
        }
    }

    pub(in crate::tests) fn read(&mut self, g: &Game, e: &GameEvent) {
        match *e {
            GameEvent::Moved {
                card,
                from,
                to,
                face_down,
            } => {
                let d = g.card(card);
                self.side(from.who).take(from.spot, card);
                self.side(to.who)
                    .put(to.spot, card, face_down, (d.atk, d.def));
            }
            GameEvent::TurnedUp {
                who, zone, card, ..
            } => self.turned(who, zone, card, false),
            GameEvent::TurnedDown { who, zone, card } => {
                self.turned(who, zone, card, true);
                let (m, d) = (self.side(who).monsters[zone].as_mut(), g.card(card));
                let m = m.expect("a monster");
                (m.atk, m.def, m.held, m.negated) = (d.atk, d.def, false, false);
            }
            // Positions aren't mirrored: the mirror keeps cards, not how they sit.
            GameEvent::PositionChanged { .. } => {}
            GameEvent::Equipped {
                who,
                spell_trap,
                monster,
            } => {
                assert!(self.side(who).monsters[monster].is_some());
                let st = self.side(who).spell_traps[spell_trap].as_mut();
                st.expect("an equip spell").equipped_to = Some(monster);
            }
            GameEvent::LifeChanged { who, from, to, .. } => {
                assert_eq!(self.side(who).life, from);
                self.side(who).life = to;
            }
            GameEvent::Fatigue { who, count } => self.side(who).fatigue = count,
            GameEvent::Counters { who, zone, count } => self.set_counters(who, zone, count),
            GameEvent::StatsChanged {
                who,
                zone,
                atk,
                def,
                cannot_attack,
                negated,
            } => {
                let m = self.side(who).monsters[zone].as_mut().expect("a monster");
                (m.atk, m.def, m.held, m.negated) = (atk, def, cannot_attack, negated);
            }
            GameEvent::Energy { to } => self.energy = to,
            GameEvent::PowerChanged { slot } => self.power = slot,
            GameEvent::TurnStarted {
                who: Who::Player,
                turn,
            } => self.turns.0 = turn,
            GameEvent::TurnStarted {
                who: Who::Enemy,
                turn,
            } => self.turns.1 = turn,
            // A banner, not state.
            GameEvent::ActBegan { .. } => {}
            GameEvent::PhaseStarted { phase, .. } => self.phase = phase,
            GameEvent::Logged(i) => {
                assert_eq!(i, self.log);
                self.log += 1;
            }
            GameEvent::Ended(o) => self.outcome = Some(o),
            // Nothing to hold, but what they are about must be there.
            GameEvent::Attack {
                who, zone, target, ..
            } => self.check_attack(who, zone, target),
            GameEvent::Strike { who, zone, .. } => self.check_strike(who, zone),
            GameEvent::Activated { card, place, .. } => self.check_activated(card, place),
            // Each link's card is where its number is told to go.
            GameEvent::Chain { ref links, .. } => self.check_marks(links),
            // A trap negating an attack: the attacker declared it. An effect negated (`by: None`) needs no attack.
            GameEvent::Negated {
                card, by: Some(_), ..
            } => assert!(self.declared.contains(&card), "{e:?}"),
            GameEvent::Negated { by: None, .. }
            | GameEvent::Shuffled { .. }
            | GameEvent::SameSpot { .. } => {}
        }
    }

    fn turned(&mut self, who: Who, zone: usize, card: CardId, down: bool) {
        let m = self.side(who).monsters[zone].as_mut().expect("a monster");
        assert_eq!((m.card, m.face_down), (card, !down));
        m.face_down = down;
    }

    fn set_counters(&mut self, who: Who, zone: Zone, count: u32) {
        let side = self.side(who);
        let st = match zone {
            Zone::SpellTrap(z) => side.spell_traps[z].as_mut(),
            Zone::Field => side.field_spell.as_mut(),
            Zone::Monster(_) => None,
        };
        st.expect("a counter spell").counters = count;
    }
}
