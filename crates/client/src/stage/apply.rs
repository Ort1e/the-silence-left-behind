//! One event, shown.

use super::{
    Card, CardView, Effect, EventView, Place, Spot, Spots, Stage, Table, Target, Who, Zone,
};
use presenter::CardId;

impl<L: Spots> Stage<L> {
    /// Changes what is shown. `g`: the fight, maybe further on (for what cards say).
    pub fn apply<'a>(&mut self, g: impl Into<Table<'a>>, e: &EventView) -> Vec<Effect<L>> {
        let g = g.into();
        if let EventView::TurnStarted { .. } = e {
            self.telling = None;
        }
        if let Some(t) = g.told(e) {
            self.telling = Some(t);
        }
        match e {
            EventView::Moved {
                card,
                from,
                to,
                face_down,
            } => self.moved(g, *card, (*from, *to), *face_down),
            EventView::Attack { .. }
            | EventView::Strike { .. }
            | EventView::Activated { .. }
            | EventView::Negated { .. } => self.clash(g, e),
            EventView::Chain {
                resolving: true,
                links,
            } => {
                if let Some(link) = links.last() {
                    self.resolving_link(g, link);
                }
                self.progress(e)
            }
            EventView::LifeChanged { .. }
            | EventView::Counters { .. }
            | EventView::StatsChanged { .. }
            | EventView::TurnedUp { .. }
            | EventView::TurnedDown { .. }
            | EventView::PositionChanged { .. } => self.changed(g, e),
            _ => self.progress(e),
        }
    }

    fn moved(
        &mut self,
        g: Table,
        card: Option<CardId>,
        (from, to): (Place, Place),
        face_down: bool,
    ) -> Vec<Effect<L>> {
        if to.spot == Spot::Played {
            self.unfeature();
        }
        let start = self.rect(from);
        let taken = self.take(from, card);
        self.count(from, -1);
        self.count(to, 1);
        // In a pile, or under a monster: not a card of the board anymore.
        let gone = match to.spot {
            Spot::Monster(_) | Spot::SpellTrap(_) | Spot::Field | Spot::Played => false,
            Spot::Hand(_) => to.who == Who::Enemy,
            _ => true,
        };
        if gone {
            if let Spot::Attached { .. } = to.spot
                && let Some(m) = self.monster(to.who, to.spot)
            {
                m.view.materials += 1;
            }
            let view = match (card, taken) {
                (Some(c), t) => CardView {
                    // It leaves as it lay.
                    attack_position: t.is_none_or(|t| t.view.attack_position),
                    ..g.card_view(c)
                },
                (None, Some(t)) => t.view,
                (None, None) => CardView::hidden(None),
            };
            return vec![Effect::Fly {
                view,
                from: start,
                to: self.rect(to),
                fade: matches!(to.spot, Spot::Banished(_) | Spot::Outside),
            }];
        }
        let view = arrived(g, card, to, face_down);
        let card = match taken {
            Some(t) => Card { view, ..t },
            None => {
                self.next_id += 1;
                Card {
                    id: self.next_id,
                    view,
                    born: start,
                }
            }
        };
        let side = self.side_mut(to.who);
        match to.spot {
            Spot::Hand(i) => side.hand.insert(i.min(side.hand.len()), card),
            Spot::Played => side.played.push(card),
            Spot::Monster(z) => match side.monsters.get_mut(z) {
                Some(slot) => *slot = Some(card),
                None => missing_zone::<L>("monster", z),
            },
            Spot::SpellTrap(z) => match side.spell_traps.get_mut(z) {
                Some(slot) => *slot = Some(card),
                None => missing_zone::<L>("spell", z),
            },
            Spot::Field => side.field_spell = Some(card),
            _ => {}
        }
        vec![]
    }

    /// Takes the card shown at `p`, if there is one.
    fn take(&mut self, p: Place, card: Option<CardId>) -> Option<Card<L>> {
        if let Spot::Attached { .. } = p.spot {
            // The monster itself may leave next.
            let m = self.monster(p.who, p.spot)?;
            m.view.materials = m.view.materials.saturating_sub(1);
            return None;
        }
        let s = self.side_mut(p.who);
        match p.spot {
            Spot::Hand(i) if i < s.hand.len() => Some(s.hand.remove(i)),
            Spot::Monster(z) => s.monsters.get_mut(z)?.take(),
            Spot::SpellTrap(z) => s.spell_traps.get_mut(z)?.take(),
            Spot::Field => s.field_spell.take(),
            Spot::Played => {
                let i = s.played.iter().position(|c| c.view.card == card)?;
                Some(s.played.remove(i))
            }
            _ => None,
        }
    }

    fn monster(&mut self, who: Who, spot: Spot) -> Option<&mut Card<L>> {
        match spot {
            Spot::Monster(z) | Spot::Attached { zone: z, .. } => {
                self.side_mut(who).monsters.get_mut(z)?.as_mut()
            }
            _ => None,
        }
    }

    /// Attacks, strikes, and what is activated or negated.
    fn clash(&mut self, g: Table, e: &EventView) -> Vec<Effect<L>> {
        match *e {
            EventView::Attack {
                who, zone, target, ..
            } => {
                self.attacker = Some(Place {
                    who,
                    spot: Spot::Monster(zone),
                });
                self.activated = None;
                self.way(who, zone, target)
                    .map(|(id, way)| Effect::Attack { id, way })
                    .into_iter()
                    .collect()
            }
            EventView::Strike { who, zone, target } => {
                let hit = target
                    .and_then(|t| self.card(Target::Field(who.other(), Zone::Monster(t))))
                    .map(|c| Effect::Shake { id: c.id });
                self.way(who, zone, target)
                    .map(|(id, way)| Effect::Strike { id, way })
                    .into_iter()
                    .chain(hit)
                    .collect()
            }
            EventView::Activated {
                card: Some(card),
                place: Some(p),
                ..
            } => {
                self.activated = Some(p);
                self.activated(g, card, p)
            }
            EventView::Negated { card, .. } => {
                let from = [self.activated, self.attacker];
                let mut from = from.into_iter().flatten();
                let found = from.find_map(|p| self.shown_at(p, card));
                let found = found.or_else(|| self.find(card));
                let at = found.map_or(self.layout.middle(), |(_, at)| at);
                vec![Effect::Negated {
                    id: found.map(|(id, _)| id),
                    at,
                }]
            }
            _ => vec![],
        }
    }

    /// Life, counters, stats and positions of what is shown.
    fn changed(&mut self, g: Table, e: &EventView) -> Vec<Effect<L>> {
        match *e {
            EventView::LifeChanged { who, from, to, .. } => {
                self.side_mut(who).life = to;
                vec![Effect::Life {
                    who,
                    delta: to - from,
                }]
            }
            EventView::Counters { who, zone, count } => {
                let side = self.side_mut(who);
                let shown = match zone {
                    Zone::SpellTrap(z) => side.spell_traps.get_mut(z).and_then(Option::as_mut),
                    Zone::Field => side.field_spell.as_mut(),
                    Zone::Monster(_) => None,
                };
                if let Some(c) = shown {
                    c.view.counters = count;
                }
                vec![]
            }
            EventView::StatsChanged {
                who,
                zone,
                atk,
                def,
                cannot_attack,
                negated,
            } => {
                let Some(m) = self.monster(who, Spot::Monster(zone)) else {
                    return vec![];
                };
                m.view.atk = Some(atk);
                m.view.def = m.view.def.map(|_| def);
                m.view.cannot_attack = cannot_attack;
                m.view.negated = negated;
                vec![]
            }
            EventView::TurnedUp {
                who,
                zone,
                card,
                attack_position,
            } => {
                let Some(m) = self.monster(who, Spot::Monster(zone)) else {
                    return vec![];
                };
                m.view = CardView {
                    attack_position,
                    // A monster turned face-down kept them.
                    materials: m.view.materials,
                    ..g.card_view(card)
                };
                vec![Effect::Pulse { id: m.id }]
            }
            EventView::TurnedDown { who, zone, card } => {
                let Some(m) = self.monster(who, Spot::Monster(zone)) else {
                    return vec![];
                };
                m.view = g.turned_down_view(card, who, m.view.materials);
                vec![Effect::Pulse { id: m.id }]
            }
            EventView::PositionChanged {
                who,
                zone,
                attack_position,
            } => {
                let Some(m) = self.monster(who, Spot::Monster(zone)) else {
                    return vec![];
                };
                m.view.attack_position = attack_position;
                vec![Effect::Pulse { id: m.id }]
            }
            _ => vec![],
        }
    }

    /// The turn, the phase, the log and the end.
    fn progress(&mut self, e: &EventView) -> Vec<Effect<L>> {
        match *e {
            EventView::TurnStarted { who, turn } => {
                self.turn = Some(who);
                vec![Effect::Turn { who, turn }]
            }
            EventView::ActBegan { who, act } => vec![Effect::Act { who, act }],
            EventView::PhaseStarted { phase, .. } => {
                self.phase = Some(phase);
                vec![]
            }
            EventView::Logged(i) => {
                self.log = i + 1;
                vec![]
            }
            EventView::SameSpot { who } => vec![Effect::SameSpot { who }],
            EventView::Chain {
                ref links,
                resolving,
            } => {
                self.chain.clone_from(links);
                self.resolving = resolving;
                vec![]
            }
            EventView::Ended(o) => {
                self.outcome = Some(o);
                vec![]
            }
            _ => vec![],
        }
    }

    /// The card of an attacker, and how far its target is.
    fn way(&self, who: Who, zone: usize, target: Option<usize>) -> Option<(u32, L::Point)> {
        let id = self.card(Target::Field(who, Zone::Monster(zone)))?.id;
        let at = |who, z| {
            let spot = Spot::Monster(z);
            L::center(self.rect(Place { who, spot }))
        };
        let to = match target {
            Some(t) => at(who.other(), t),
            None => self.layout.life_at(who.other()),
        };
        Some((id, to - at(who, zone)))
    }

    /// A card on the board, by what it is: its id and where it is.
    /// `card`, if it is the one shown at `p`.
    fn shown_at(&self, p: Place, card: CardId) -> Option<(u32, L::Point)> {
        let s = self.side(p.who);
        let there = match p.spot {
            Spot::Monster(z) => s.monsters.get(z)?.as_ref(),
            Spot::SpellTrap(z) => s.spell_traps.get(z)?.as_ref(),
            Spot::Field => s.field_spell.as_ref(),
            Spot::Played => s.played.iter().find(|c| c.view.card == Some(card)),
            _ => None,
        }?;
        let is = there.view.card == Some(card);
        is.then(|| (there.id, L::center(self.rect(p))))
    }

    fn find(&self, card: CardId) -> Option<(u32, L::Point)> {
        for who in [Who::Player, Who::Enemy] {
            let s = self.side(who);
            let played = s.played.iter().map(|c| (Spot::Played, c));
            let spells = s.spell_traps.iter().enumerate();
            let spells = spells.filter_map(|(i, c)| Some((Spot::SpellTrap(i), c.as_ref()?)));
            let monsters = s.monsters.iter().enumerate();
            let monsters = monsters.filter_map(|(i, c)| Some((Spot::Monster(i), c.as_ref()?)));
            let field = s.field_spell.iter().map(|c| (Spot::Field, c));
            let mut all = played.chain(spells).chain(field).chain(monsters);
            if let Some((spot, c)) = all.find(|(_, c)| c.view.card == Some(card)) {
                return Some((c.id, L::center(self.rect(Place { who, spot }))));
            }
        }
        None
    }
}

/// A card that has just arrived: printed numbers, and its position if it is still there.
fn arrived(g: Table, card: Option<CardId>, to: Place, face_down: bool) -> CardView {
    let s = g.side_view(to.who);
    let now = match to.spot {
        Spot::Monster(z) => s.monsters.into_iter().nth(z).flatten(),
        Spot::SpellTrap(z) => s.spell_traps.into_iter().nth(z).flatten(),
        Spot::Field => s.field_spell,
        _ => None,
    };
    let now = now.filter(|v| v.card == card && v.face_down == face_down);
    let Some(c) = card else {
        return now.unwrap_or_else(|| CardView::hidden(None));
    };
    CardView {
        face_down,
        attack_position: now.as_ref().is_none_or(|v| v.attack_position),
        hint: now.and_then(|v| v.hint),
        ..g.card_view(c)
    }
}

/// A move to a zone the board doesn't have: the card is not shown (a bug's message, for the log).
fn missing_zone<L: Spots>(kind: &str, z: usize) {
    L::warn(&format!("no {kind} zone {z}: card not shown"));
}
