//! The fight a scenario starts from: the starter against its enemy, emptied, then its board placed.

use crate::card::Kind;
use crate::game::{FieldMonster, FieldSpellTrap, LogEntry, Side};
use crate::scenario::{Cards, Scenario, Side as Named};
use crate::{CardId, Content, Game, Setup, Who, fight_with};

/// The half-turn a board card was set in: before the fight, so a set trap works from the fight's first turn
/// (`battle/traps.rs` refuses one set in the current half-turn).
const BEFORE: u32 = u32::MAX;

/// Serials of board monsters, far above those the fight gives.
const SERIALS: u32 = 1_000_000;

pub fn card(g: &Game, id: &str) -> Result<CardId, String> {
    g.reg
        .find(id)
        .ok_or_else(|| format!("unknown card id `{id}`"))
}

/// A place a board puts cards in, and the kinds of card that can be there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Zone {
    /// `monsters`, `defense` and `face_down`.
    Monsters,
    /// Face-up in the spell/trap zones: a continuous spell (an equip goes in `equips`, on its monster).
    Spells,
    /// Set in the spell/trap zones: a trap or a quick-play spell.
    Set,
    Equips,
    Field,
    Hand,
    Deck,
    Extra,
    Graveyard,
    Banished,
}

impl Zone {
    pub fn fits(self, kind: Kind) -> bool {
        match self {
            Zone::Monsters => kind.is_monster(),
            Zone::Spells => kind == Kind::ContinuousSpell,
            Zone::Set => matches!(kind, Kind::Trap | Kind::QuickSpell),
            Zone::Equips => kind == Kind::EquipSpell,
            Zone::Field => kind == Kind::FieldSpell,
            Zone::Hand | Zone::Deck => !kind.is_vestige(),
            Zone::Extra => kind.is_vestige(),
            Zone::Graveyard | Zone::Banished => true,
        }
    }

    /// As an error names it.
    fn what(self) -> &'static str {
        match self {
            Zone::Monsters => "the monster zones",
            Zone::Spells => "`spells` (face-up)",
            Zone::Set => "`set` (face-down)",
            Zone::Equips => "`equips`",
            Zone::Field => "the field zone",
            Zone::Hand => "the hand",
            Zone::Deck => "the deck",
            Zone::Extra => "the Vestiges",
            Zone::Graveyard => "the graveyard",
            Zone::Banished => "the banished cards",
        }
    }
}

fn cards(g: &Game, ids: &[String]) -> Result<Vec<CardId>, String> {
    ids.iter().map(|id| card(g, id)).collect()
}

/// The cards of a board row, refused when one can't be there (a trap among the monsters, a spell in the field
/// zone): the fight would start from a board the game never reaches.
fn row(g: &Game, ids: &[String], zone: Zone) -> Result<Vec<CardId>, String> {
    let cs = cards(g, ids)?;
    for (&c, id) in cs.iter().zip(ids) {
        let kind = g.reg.get(c).kind;
        if !zone.fits(kind) {
            let what = zone.what();
            return Err(format!("`{id}` ({kind:?}) can't be placed in {what}"));
        }
    }
    Ok(cs)
}

/// The content with the scenario's own cards and relics (`test_cards`, `test_relics`), if it has some.
pub fn content(c: &Content, s: &Scenario) -> Result<Content, String> {
    let mut c = c.clone();
    for d in &s.test_cards {
        let id = c.cards.insert(d.clone())?;
        c.card_source.insert(id, "scenario".into());
    }
    if !s.test_relics.is_empty() {
        let a = c.archetypes.iter_mut().find(|a| a.id == s.class);
        let a = a.ok_or(format!("unknown class '{}'", s.class))?;
        a.relics.extend(s.test_relics.iter().cloned());
    }
    Ok(c)
}

/// The fight with the scenario's board in place, and no enemy pools but its `enemy_turn`.
pub fn start(c: &Content, s: &Scenario) -> Result<Game, String> {
    start_with(c, s, false)
}

/// `start`, for a front end: `stepping` runs the enemy turn a step at a time and records the events to show.
pub fn start_with(c: &Content, s: &Scenario, stepping: bool) -> Result<Game, String> {
    let owned;
    let c = if s.test_cards.is_empty() && s.test_relics.is_empty() {
        c
    } else {
        owned = content(c, s)?;
        &owned
    };
    let setup = Setup {
        player_first: Some(s.first == Named::Player),
        powers: s.powers.clone(),
        branches: s.branches.clone(),
        relics: s.relics.clone(),
        gear: s.gear.clone(),
        enemy_gear: s.enemy_gear.clone(),
        before_chest: s.before_chest,
        pools_before_chest: None,
        enemy_rank: s.enemy_rank,
        stepping,
        ..Setup::default()
    };
    let mut g = fight_with(c, &s.class, &s.against, s.seed, &setup)?;
    let pools = s.enemy_pools.clone().unwrap_or_else(|| {
        [
            s.enemy_turn.clone(),
            s.enemy_turn.clone(),
            s.enemy_turn.clone(),
        ]
    });
    for p in &pools {
        for id in p
            .monsters
            .iter()
            .chain(&p.spells)
            .chain(&p.traps)
            .chain(&p.opening)
        {
            card(&g, id)?;
        }
    }
    g.enemy_ai.def_mut().pools = pools;
    if let Some(rotation) = s.enemy_rotation {
        g.enemy_ai.def_mut().rotation = rotation;
    }
    if s.enemy_last_act_at_once {
        g.enemy_ai.def_mut().last_act_at_once = true;
    }
    if s.opening {
        if s.board != crate::scenario::Board::default() {
            return Err("`opening: true` keeps the fight as dealt: leave `board` out".into());
        }
        return Ok(g);
    }
    // A clean start: whatever the enemy's real first turn did (`first: Enemy`) is undone, life and fatigue included.
    g.board.player.life_points = g.board.player.max_life;
    g.board.enemy.life_points = g.enemy_ai.def.life_points;
    g.board.player.fatigue = 0;
    g.board.enemy.fatigue = 0;
    let z = g.rules.zones;
    for side in [&mut g.board.player, &mut g.board.enemy] {
        side.monsters = vec![None; z];
        side.spell_traps = vec![None; z];
        side.field_spell = None;
        side.hand.clear();
        side.graveyard.clear();
        side.banished.clear();
    }
    place(&mut g, Who::Player, &s.board.player)?;
    place(&mut g, Who::Enemy, &s.board.enemy)?;
    // In the log, what came before is the fight the board replaced.
    g.log_mut().push(LogEntry::BoardPlaced.into());
    // A stepping fight waits on the enemy's first turn: it is played out, unseen, and so are the events of the fight the
    // board replaced.
    while g.busy() {
        g.step();
    }
    let _ = g.take_events();
    Ok(g)
}

fn place(g: &mut Game, w: Who, c: &Cards) -> Result<(), String> {
    let zones = g.rules.zones;
    let monsters = monster_rows(g, c)?;
    let spell_traps: Vec<(CardId, bool)> = row(g, &c.spells, Zone::Spells)?
        .into_iter()
        .map(|s| (s, false))
        .chain(row(g, &c.set, Zone::Set)?.into_iter().map(|s| (s, true)))
        .collect();
    let worn = worn_equips(g, c, &monsters)?;
    if monsters.len() > zones || spell_traps.len() + worn.len() > zones {
        return Err(format!("more cards than the {zones} zones of a row"));
    }
    let hand = row(g, &c.hand, Zone::Hand)?;
    let graveyard = cards(g, &c.graveyard)?;
    let banished = cards(g, &c.banished)?;
    let field = c.field.as_slice();
    let field = row(g, field, Zone::Field)?.first().copied();
    let extra = c
        .extra
        .as_ref()
        .map(|e| row(g, e, Zone::Extra))
        .transpose()?;
    let deck = c.deck.as_ref().map(|d| row(g, d, Zone::Deck)).transpose()?;
    let side = match w {
        Who::Player => &mut g.board.player,
        Who::Enemy => &mut g.board.enemy,
    };
    side.hand = hand;
    side.graveyard = graveyard;
    side.banished = banished;
    lay_monsters(side, w, monsters);
    lay_spells(side, spell_traps, worn, field);
    if let Some(e) = extra {
        side.vestiges = e;
    }
    if let Some(d) = deck {
        side.deck = d;
    }
    if let Some(lp) = c.life {
        side.life_points = lp;
    }
    if let Some(e) = c.energy {
        side.energy = e;
    }
    after_placing(g, w, c)
}

/// The board's monsters, in zone order: (card, in attack, face-down).
fn monster_rows(g: &mut Game, c: &Cards) -> Result<Vec<(CardId, bool, bool)>, String> {
    let attack = row(g, &c.monsters, Zone::Monsters)?.into_iter();
    let mut out: Vec<(CardId, bool, bool)> = attack.map(|m| (m, true, false)).collect();
    let defense = row(g, &c.defense, Zone::Monsters)?.into_iter();
    out.extend(defense.map(|m| (m, false, false)));
    let face_down = row(g, &c.face_down, Zone::Monsters)?.into_iter();
    out.extend(face_down.map(|m| (m, false, true)));
    Ok(out)
}

/// The board's equips, each with the zone of the monster wearing it.
fn worn_equips(
    g: &mut Game,
    c: &Cards,
    monsters: &[(CardId, bool, bool)],
) -> Result<Vec<(CardId, usize)>, String> {
    let equip_ids: Vec<String> = c.equips.iter().map(|(e, _)| e.clone()).collect();
    let equips = row(g, &equip_ids, Zone::Equips)?;
    let mut worn = Vec::new();
    for (e, (_, on)) in equips.iter().zip(&c.equips) {
        let target = card(g, on)?;
        let z = monsters
            .iter()
            .position(|&(m, _, _)| m == target)
            .ok_or_else(|| format!("`{on}`, worn by an equip, isn't among that side's monsters"))?;
        worn.push((*e, z));
    }
    Ok(worn)
}

fn lay_monsters(side: &mut Side, w: Who, monsters: Vec<(CardId, bool, bool)>) {
    for (z, (m, attack, face_down)) in monsters.into_iter().enumerate() {
        let mut fm = FieldMonster::new(m, attack);
        fm.face_down = face_down;
        fm.set_half_turn = BEFORE;
        // Its own serial, as if it came onto the field: a response that replaces it is noticed.
        fm.serial = SERIALS + z as u32 + if w == Who::Player { 0 } else { 100 };
        side.monsters[z] = Some(fm);
    }
}

fn lay_spells(
    side: &mut Side,
    spell_traps: Vec<(CardId, bool)>,
    worn: Vec<(CardId, usize)>,
    field: Option<CardId>,
) {
    let placed = |card, face_down, equipped_to| FieldSpellTrap {
        card,
        face_down,
        set_half_turn: BEFORE,
        equipped_to,
        counters: 0,
        waiting: false,
    };
    let spell_count = spell_traps.len();
    for (z, (s, face_down)) in spell_traps.into_iter().enumerate() {
        side.spell_traps[z] = Some(placed(s, face_down, None));
    }
    for (i, (e, z)) in worn.into_iter().enumerate() {
        side.spell_traps[spell_count + i] = Some(placed(e, false, Some(z)));
    }
    side.field_spell = field.map(|f| placed(f, false, None));
}

/// What a board says of the cards already placed: counters, an Effigy's materials, a monster held.
fn after_placing(g: &mut Game, w: Who, c: &Cards) -> Result<(), String> {
    let counters: Vec<(CardId, &str, u32)> = c
        .counters
        .iter()
        .map(|(id, n)| Ok((card(g, id)?, id.as_str(), *n)))
        .collect::<Result<_, String>>()?;
    let mut materials = Vec::new();
    for (id, list) in &c.materials {
        let effigy = card(g, id)?;
        if g.reg.get(effigy).kind != Kind::Effigy {
            return Err(format!(
                "`{id}` isn't an Effigy: only an Effigy keeps materials"
            ));
        }
        materials.push((effigy, id.as_str(), cards(g, list)?));
    }
    let held: Vec<(CardId, &str)> = c
        .held
        .iter()
        .map(|id| Ok((card(g, id)?, id.as_str())))
        .collect::<Result<_, String>>()?;
    let side = match w {
        Who::Player => &mut g.board.player,
        Who::Enemy => &mut g.board.enemy,
    };
    for (cid, id, n) in counters {
        let spell = side
            .spell_traps
            .iter_mut()
            .flatten()
            .chain(side.field_spell.as_mut());
        let mut spell = spell.filter(|s| s.card == cid);
        let s = spell.next().ok_or(format!(
            "`{id}`, given counters, isn't a face-up spell of that side"
        ))?;
        s.counters = n;
    }
    for (cid, id, list) in materials {
        monster(side, cid, id, "given materials")?.materials = list;
    }
    for (cid, id) in held {
        monster(side, cid, id, "held")?.cannot_attack_next = 1;
    }
    Ok(())
}

/// The first monster `cid` of `side`.
fn monster<'a>(
    side: &'a mut crate::game::Side,
    cid: CardId,
    id: &str,
    what: &str,
) -> Result<&'a mut FieldMonster, String> {
    side.monsters
        .iter_mut()
        .flatten()
        .find(|m| m.card == cid)
        .ok_or(format!("`{id}`, {what}, isn't among that side's monsters"))
}
