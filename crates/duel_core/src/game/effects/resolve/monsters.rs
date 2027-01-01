//! Monster actions: summons, materials, and removal.

use crate::card::{Action, CardId, Filter, Zones};
use crate::game::{Deed, LogEntry};
use crate::game::{Game, How, Pile, Resolution, Target, Who, Zone};

impl Game {
    /// `SpecialSummonFromDeck` / `FromGraveyard`: the matching card of `pile` is special summoned.
    pub(super) fn summon_from_pile(
        &mut self,
        r: &Resolution,
        pile: Pile,
        f: &Filter,
        choice: Option<CardId>,
    ) {
        let w = r.who;
        // The zone may have been taken since the activation (a curse drawn meanwhile): the card stays in its pile.
        if self.side(w).free_monster_zone().is_some()
            && let Some(i) = self.find(w, pile, f, choice)
        {
            let (c, from) = self.take(w, pile, i);
            self.summon(w, c, How::Special, from);
        }
    }

    /// `CortegeSummonFromGraveyard` and its eased words (`summon`): the picked Cortege, its materials banished from
    /// your graveyard.
    pub(super) fn cortege_summon_from_graveyard(
        &mut self,
        choice: Option<CardId>,
        summon: &Action,
    ) {
        let Some(cortege) = choice else { return };
        if self.board.player.free_monster_zone().is_none() {
            return;
        }
        let Some(materials) = self.graveyard_cortege_materials(cortege, summon) else {
            return;
        };
        let mut idx: Vec<usize> = materials
            .into_iter()
            .filter_map(|(banished, i)| (!banished).then_some(i))
            .collect();
        idx.sort_unstable_by(|a, b| b.cmp(a));
        let gone: Vec<CardId> = idx
            .into_iter()
            .map(|i| self.banish_graveyard_card(Who::Player, i, true))
            .collect();
        if let Some(pos) = self
            .board
            .player
            .vestiges
            .iter()
            .position(|&c| c == cortege)
        {
            let (cortege, from) = self.take(Who::Player, Pile::Extra, pos);
            self.summon(Who::Player, cortege, How::Special, from);
            self.on_cortege_summon(Who::Player);
        }
        // Unlike a cost, after the summon: the materials' effects wait for the Cortege.
        self.graveyard_banished(Who::Player, &gone);
    }

    /// `TargetTurnAtk`: the monster `choice`, if it is on the field, gains ATK this turn.
    pub(super) fn boost_target(&mut self, w: Who, choice: Option<CardId>, amount: i32) {
        let monsters = self.side_mut(w).monsters.iter_mut().flatten();
        if let Some(m) = monsters.filter(|m| Some(m.card) == choice).last() {
            m.turn_boost += amount;
        }
    }

    /// `MustNormalSummon`: your effect's card must be normal summoned.
    pub(super) fn must_normal_summon(&mut self, w: Who, card: Option<CardId>) {
        if let Some(c) = card
            && w == Who::Player
        {
            self.board.player.must_summon.push(c);
        }
    }

    /// `SpecialSummonSelf`: your effect's card leaves your hand for a free monster zone.
    pub(super) fn special_summon_self(&mut self, r: &Resolution, card: Option<CardId>) {
        let w = r.who;
        // Without a zone, `summon` would lose the card.
        if w == Who::Player
            && self.board.player.free_monster_zone().is_some()
            && let Some(i) = self.board.player.hand.iter().position(|&h| Some(h) == card)
        {
            let (c, from) = self.take(w, Pile::Hand, i);
            self.summon(w, c, How::Special, from);
        }
    }

    /// `AttachBanished`: the matching banished card becomes material of the monster in `zone`.
    pub(super) fn attach_banished(
        &mut self,
        w: Who,
        zone: Option<usize>,
        f: &Filter,
        choice: Option<CardId>,
    ) {
        if let Some(z) = zone
            && self.side(w).monsters[z].is_some()
            && let Some(i) = self.find(w, Pile::Banished, f, choice)
        {
            let (c, from) = self.take(w, Pile::Banished, i);
            self.attach(w, z, c, from);
            self.note(LogEntry::Card {
                who: w,
                deed: Deed::Attach,
                card: c,
            });
        }
    }

    /// `DestroyCards`: the opponent's cards hit (`pick`, or the AI's choice) are destroyed.
    pub(super) fn destroy_cards(&mut self, w: Who, pick: Option<Target>, zones: Zones, count: u8) {
        for z in self.hits(w, pick, zones, count) {
            self.destroy_zone(w.other(), z);
        }
    }

    /// `DestroyAll`: every one of the opponent's cards in `zones` is destroyed.
    pub(super) fn destroy_all(&mut self, w: Who, zones: Zones) {
        for z in self.zones_held(w.other(), zones) {
            self.destroy_zone(w.other(), z);
        }
    }

    /// `BanishCards`: the opponent's card hit is banished.
    pub(super) fn banish_cards(&mut self, w: Who, pick: Option<Target>, zones: Zones) {
        for z in self.hits(w, pick, zones, 1) {
            self.banish_zone(w.other(), z);
        }
    }

    /// `ReturnToHand`: the opponent's card hit returns to the hand.
    pub(super) fn return_cards(&mut self, w: Who, pick: Option<Target>, zones: Zones) {
        for z in self.hits(w, pick, zones, 1) {
            self.return_to_hand(w, z);
        }
    }

    /// `DestroySelf`: the effect's own monster is destroyed.
    pub(super) fn destroy_self(&mut self, w: Who, zone: Option<usize>) {
        if let Some(z) = zone {
            self.destroy_zone(w, Zone::Monster(z));
        }
    }

    /// `HalveAttackerAtk`: the picked enemy monster's ATK is halved.
    pub(super) fn halve_attacker(&mut self, w: Who, pick: Option<Target>) {
        if let Some(Target::EnemyMonster(z)) = pick {
            self.halve_atk(w.other(), z);
        }
    }

    /// `ReturnAttackerOrHalve`: the picked enemy monster returns to the hand up to level `max`, else its ATK
    /// is halved.
    pub(super) fn return_attacker_or_halve(&mut self, w: Who, pick: Option<Target>, max: u8) {
        if let Some(Target::EnemyMonster(z)) = pick
            && let Some(m) = self.side(w.other()).monsters[z].as_ref()
        {
            if self.card(m.card).level <= max {
                self.return_to_hand(w, Zone::Monster(z));
            } else {
                self.halve_atk(w.other(), z);
            }
        }
    }

    /// `HalveOpponentAtk`: the opponent's strongest monster's ATK is halved.
    pub(super) fn halve_opponent_atk(&mut self, w: Who) {
        if let Some(z) = self.strongest(w.other()) {
            self.halve_atk(w.other(), z);
        }
    }
}
