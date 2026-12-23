//! The mirror: both sides of a fight, changed only by its events.

use crate::card::Trigger;
use crate::game::{Phase, Place, Spot, Zone};
use crate::tests::*;

#[derive(Debug, Clone, PartialEq)]
struct Monster {
    card: CardId,
    face_down: bool,
    materials: Vec<CardId>,
    atk: i32,
    def: i32,
    held: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct SpellTrap {
    card: CardId,
    face_down: bool,
    equipped_to: Option<usize>,
    counters: u32,
}

#[derive(Debug, Clone, PartialEq)]
struct MirrorSide {
    /// Sorted: the order of a deck is hidden.
    deck: Vec<CardId>,
    hand: Vec<CardId>,
    graveyard: Vec<CardId>,
    banished: Vec<CardId>,
    extra: Vec<CardId>,
    monsters: Vec<Option<Monster>>,
    spell_traps: Vec<Option<SpellTrap>>,
    field_spell: Option<SpellTrap>,
    played: Vec<CardId>,
    life: i32,
    fatigue: u32,
}

impl MirrorSide {
    fn of(g: &Game, w: Who) -> MirrorSide {
        let s = g.side(w);
        let mut deck = s.deck.clone();
        deck.sort_unstable();
        let monster = |(z, m): (usize, &Option<FieldMonster>)| {
            m.as_ref().map(|m| Monster {
                card: m.card,
                face_down: m.face_down,
                materials: m.materials.clone(),
                // Hidden while face-down.
                atk: if m.face_down {
                    g.card(m.card).atk
                } else {
                    g.atk(w, z)
                },
                def: if m.face_down {
                    g.card(m.card).def
                } else {
                    g.def(w, z)
                },
                held: !m.face_down && (m.cannot_attack || m.cannot_attack_next > 0),
            })
        };
        let spell_trap = |st: &Option<FieldSpellTrap>| {
            st.as_ref().map(|st| SpellTrap {
                card: st.card,
                face_down: st.face_down,
                equipped_to: st.equipped_to,
                counters: st.counters,
            })
        };
        MirrorSide {
            deck,
            hand: s.hand.clone(),
            graveyard: s.graveyard.clone(),
            banished: s.banished.clone(),
            extra: s.vestiges.clone(),
            monsters: s.monsters.iter().enumerate().map(monster).collect(),
            spell_traps: s.spell_traps.iter().map(spell_trap).collect(),
            field_spell: spell_trap(&s.field_spell),
            played: vec![],
            life: s.life_points,
            fatigue: s.fatigue,
        }
    }

    fn take(&mut self, spot: Spot, card: CardId) {
        let taken = match spot {
            Spot::Deck => {
                let i = self.deck.iter().position(|&c| c == card);
                self.deck.remove(i.expect("the card is in the deck"))
            }
            Spot::Played => {
                let i = self.played.iter().position(|&c| c == card);
                self.played.remove(i.expect("the card is being played"))
            }
            Spot::Hand(i) => self.hand.remove(i),
            Spot::Graveyard(i) => self.graveyard.remove(i),
            Spot::Banished(i) => self.banished.remove(i),
            Spot::Extra(i) => self.extra.remove(i),
            Spot::Monster(z) => {
                let m = self.monsters[z].take().expect("a monster");
                assert!(m.materials.is_empty(), "materials leave first");
                m.card
            }
            Spot::SpellTrap(z) => self.spell_traps[z].take().expect("a spell or trap").card,
            Spot::Field => self.field_spell.take().expect("a field spell").card,
            Spot::Attached { zone, index } => {
                let m = self.monsters[zone].as_mut().expect("an Effigy monster");
                m.materials.remove(index)
            }
            Spot::Outside => card,
        };
        assert_eq!(taken, card, "taken from {spot:?}");
    }

    fn put(&mut self, spot: Spot, card: CardId, face_down: bool, printed: (i32, i32)) {
        let push = |pile: &mut Vec<CardId>, i: usize| {
            assert_eq!(pile.len(), i, "put at {spot:?}");
            pile.push(card);
        };
        match spot {
            Spot::Deck => {
                self.deck.push(card);
                self.deck.sort_unstable();
            }
            Spot::Played => self.played.push(card),
            Spot::Hand(i) => push(&mut self.hand, i),
            Spot::Graveyard(i) => push(&mut self.graveyard, i),
            Spot::Banished(i) => push(&mut self.banished, i),
            Spot::Extra(i) => push(&mut self.extra, i),
            Spot::Monster(z) => {
                let before = self.monsters[z].replace(Monster {
                    card,
                    face_down,
                    materials: vec![],
                    atk: printed.0,
                    def: printed.1,
                    held: false,
                });
                assert_eq!(before, None, "put at {spot:?}");
            }
            Spot::SpellTrap(_) | Spot::Field => {
                let slot = match spot {
                    Spot::SpellTrap(z) => &mut self.spell_traps[z],
                    _ => &mut self.field_spell,
                };
                let before = slot.replace(SpellTrap {
                    card,
                    face_down,
                    equipped_to: None,
                    counters: 0,
                });
                assert_eq!(before, None, "put at {spot:?}");
            }
            Spot::Attached { zone, index } => {
                let m = self.monsters[zone].as_mut().expect("an Effigy monster");
                push(&mut m.materials, index);
            }
            Spot::Outside => {}
        }
    }
}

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
            } => {
                let m = self.side(who).monsters[zone].as_mut().expect("a monster");
                assert_eq!((m.card, m.face_down), (card, true));
                m.face_down = false;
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
            } => {
                let m = self.side(who).monsters[zone].as_mut().expect("a monster");
                (m.atk, m.def, m.held) = (atk, def, cannot_attack);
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
            // A trap negating an attack: the attacker declared it. An effect negated (`by: None`) needs no attack.
            GameEvent::Negated {
                card, by: Some(_), ..
            } => assert!(self.declared.contains(&card), "{e:?}"),
            GameEvent::Negated { by: None, .. }
            | GameEvent::Shuffled { .. }
            | GameEvent::SameSpot { .. } => {}
        }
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

    fn check_attack(&mut self, who: Who, zone: usize, target: Option<usize>) {
        let attacker = self.side(who).monsters[zone].as_ref().expect("a monster");
        let card = attacker.card;
        self.declared.push(card);
        let defender = &self.side(who.other()).monsters;
        assert!(
            target.is_none_or(|t| defender[t].is_some()),
            "{who:?} attacks an empty zone {target:?}"
        );
    }

    fn check_strike(&mut self, who: Who, zone: usize) {
        let m = self.side(who).monsters[zone].as_ref().expect("a monster");
        let card = m.card;
        assert!(
            self.declared.contains(&card),
            "{who:?} strikes without declaring (zone {zone})"
        );
    }

    fn check_activated(&mut self, card: Option<CardId>, place: Option<Place>) {
        let (Some(card), Some(p)) = (card, place) else {
            assert_eq!((card, place), (None, None), "a power has neither");
            return;
        };
        let s = self.side(p.who);
        let there = match p.spot {
            Spot::Played => s.played.last().copied(),
            Spot::Banished(i) => Some(s.banished[i]),
            Spot::Monster(z) => s.monsters[z].as_ref().map(|m| m.card),
            Spot::SpellTrap(z) => s.spell_traps[z].as_ref().map(|st| st.card),
            Spot::Field => s.field_spell.as_ref().map(|st| st.card),
            Spot::Outside => Some(card),
            other => panic!("activated from {other:?}"),
        };
        assert_eq!(there, Some(card), "activated at {p:?}");
        self.declared.push(card);
    }
}
