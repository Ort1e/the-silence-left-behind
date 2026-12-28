//! The words of the fight's log, in English: each `LogEntry` of the engine as one line.

use crate::Lang;
use crate::card::{Action, CardId};
use crate::game::{
    Back, Deed, Fate, Game, LogEntry, Note, Outcome, Public, RelicDid, Shortage, Who,
};

impl Game {
    /// What happened, in English, one line each.
    pub fn log(&self) -> Vec<String> {
        self.log_lines().map(str::to_owned).collect()
    }

    /// The same lines, without a copy: each one is worded once, when first read. `lines_logged()` counts them.
    pub fn log_lines(&self) -> impl DoubleEndedIterator<Item = &str> + ExactSizeIterator {
        let noted = self.noted().iter();
        noted.map(|n| n.said.get_or_init(|| self.wording(&n.entry)).as_str())
    }

    fn card_name(&self, c: CardId) -> &str {
        self.reg.name(c)
    }

    fn power_words(&self, id: &str) -> String {
        self.reg.languages.power_name(Lang::En, id).to_owned()
    }

    fn enemy_words(&self, id: &str) -> String {
        self.reg.languages.enemy_name(Lang::En, id).to_owned()
    }

    pub(super) fn public_words(&self, p: Public) -> &str {
        match p {
            Public::Card(c) => self.card_name(c),
            Public::FaceDown => "a face-down monster",
            Public::EmptyZone => "an empty zone",
        }
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one exhaustive match: a line per log entry"
    )]
    fn wording(&self, e: &LogEntry) -> String {
        match e {
            LogEntry::FightBegins { enemy, life } => {
                format!("Fight against {} ({life} LP).", self.enemy_words(enemy))
            }
            LogEntry::VersusBegins {
                a,
                a_life,
                b,
                b_life,
            } => format!(
                "Versus: {} ({a_life} LP, \"You\") against {} ({b_life} LP, \"Enemy\").",
                self.enemy_words(a),
                self.enemy_words(b)
            ),
            LogEntry::StartsHurt { life } => {
                format!("You start at {life} LP (damage from earlier fights).")
            }
            LogEntry::YouGoFirst => {
                "You go first (no draw and no battle phase on the first turn).".into()
            }
            LogEntry::EnemyGoesFirst => {
                "The enemy goes first (no battle phase on the first turn).".into()
            }
            LogEntry::GoesFirst { who } => format!(
                "{} goes first (no battle phase on the first turn).",
                label(*who)
            ),
            LogEntry::YourTurn { turn } => format!("--- Your turn {turn} ---"),
            LogEntry::SideTurn { who, turn } => {
                let name = if *who == Who::Enemy {
                    "Enemy"
                } else {
                    "Side A"
                };
                format!("--- {name} turn {turn} ---")
            }
            LogEntry::LastActNow => "Enemy: the last act begins at once.".into(),
            LogEntry::NextAct { who } => format!("{}: the next act begins.", label(*who)),
            LogEntry::BoardPlaced => "--- The scenario's board is in place ---".into(),
            LogEntry::Ended(Outcome::Lost) => "You lost the fight.".into(),
            LogEntry::Ended(Outcome::Won) => "You won the fight!".into(),
            LogEntry::Damage { who, amount, left } => {
                format!("{} {amount} damage ({left} LP left).", verb(*who, "take"))
            }
            LogEntry::LifePaid { who, amount, left } => {
                format!("{} {amount} LP ({left} LP left).", verb(*who, "pay"))
            }
            LogEntry::Recovers { who, gain } => format!("{} {gain} LP.", verb(*who, "recover")),
            LogEntry::Fatigue { why, count } => {
                let why = match why {
                    Shortage::EmptyDeck => "Empty deck!",
                    Shortage::NothingToBanish => "Nothing to banish!",
                    Shortage::NothingToMill => "Nothing to mill!",
                    Shortage::OutOfTime => "Out of time!",
                };
                format!("{why} Fatigue counter is now {count}.")
            }
            LogEntry::Mulligan => "No monster to summon: you draw a new hand.".into(),
            LogEntry::DiscardDownTo { limit } => {
                format!("End of turn: discard down to {limit} cards.")
            }
            LogEntry::FirstPower { power } => {
                format!("Your first power: {}.", self.power_words(power))
            }
            LogEntry::NextPower { power } => format!("Next power: {}.", self.power_words(power)),
            LogEntry::UsesPower { power } => {
                format!("You use the power {}.", self.power_words(power))
            }
            LogEntry::Card { who, deed, card } => self.deed(*who, *deed, *card),
            LogEntry::SetsCard { who } => format!("{} a card.", verb(*who, "set")),
            LogEntry::SetsMonster { who } => {
                format!("{} a monster face-down.", verb(*who, "set"))
            }
            LogEntry::SetsFromPool { who } => {
                format!("{} a card from the pool.", verb(*who, "set"))
            }
            LogEntry::Trap { who, card } => {
                format!("{} {}.", verb(*who, "activate"), self.card_name(*card))
            }
            LogEntry::Resolves {
                number,
                who,
                card,
                negated,
            } => self.link_words(*number, *who, *card, *negated),
            LogEntry::Equips { who, equip, card } => format!(
                "{} {} to {}.",
                verb(*who, "equip"),
                self.card_name(*equip),
                self.card_name(*card)
            ),
            LogEntry::Recycled { who, count } => format!(
                "{} {count} banished card(s) into the deck.",
                verb(*who, "shuffle")
            ),
            LogEntry::Chose {
                caster,
                option,
                pick,
            } => {
                let what = match (option.as_ref(), pick) {
                    (Action::Burn(n), _) => format!("take {n} damage"),
                    (a, Some(c)) => format!("{} for {}", action_name(a), self.card_name(*c)),
                    (a, None) => action_name(a),
                };
                let chooser = if *caster == Who::Enemy {
                    "You choose"
                } else {
                    "The enemy chooses"
                };
                format!("{chooser}: {what}.")
            }
            LogEntry::Attacks { who, card, target } => {
                let (who, name) = (label(*who), self.card_name(*card));
                match target {
                    None => format!("{who}: {name} attacks directly."),
                    Some(t) => format!("{who}: {name} attacks {}.", self.public_words(*t)),
                }
            }
            LogEntry::Side { who, card, fate } => self.fate(*who, *card, *fate),
            LogEntry::About { card, note } => self.about(*card, *note),
            LogEntry::Returns { who, card, to } => {
                let place = match to {
                    Back::Pool => "the pool",
                    Back::Extra => "the Vestiges",
                    Back::Hand => "the hand",
                };
                let name = self.public_words(*card);
                format!("{}: {name} returns to {place}.", label(*who))
            }
            LogEntry::Held {
                card,
                this_turn,
                turns,
            } => {
                let name = self.public_words(*card);
                if *this_turn && *turns > 1 {
                    format!("{name} can't attack this turn nor in the next {turns} turns.")
                } else if *this_turn {
                    format!("{name} can't attack this turn nor next turn.")
                } else {
                    format!("{name} can't attack next turn.")
                }
            }
            LogEntry::Protects {
                who,
                protector,
                card,
            } => format!(
                "{}: {} protects {}.",
                label(*who),
                self.card_name(*protector),
                self.public_words(*card)
            ),
            LogEntry::Detaches {
                who,
                card,
                material,
            } => format!(
                "{}: {} detaches {} instead of being destroyed.",
                label(*who),
                self.card_name(*card),
                self.card_name(*material)
            ),
            LogEntry::Unequips { who, card, equip } => format!(
                "{}: {} loses {} instead of being destroyed.",
                label(*who),
                self.card_name(*card),
                self.card_name(*equip)
            ),
            LogEntry::ReturnBoost {
                source,
                card,
                amount,
            } => format!(
                "{}: {} gains {amount} ATK this turn.",
                self.card_name(*source),
                self.card_name(*card)
            ),
            LogEntry::AttackNegated => "The attack is negated.".into(),
            LogEntry::NoLongerHappens => "It no longer happens.".into(),
            LogEntry::Relic { relic, did } => self.relic_did(relic, did),
        }
    }

    fn link_words(&self, number: usize, who: Who, card: Option<CardId>, negated: bool) -> String {
        let name = card.map_or("the power", |c| self.card_name(c));
        if negated {
            format!("Chain {number}: {name} is cancelled.")
        } else {
            format!("Chain {number}: {} {name}.", verb(who, "resolve"))
        }
    }

    fn deed(&self, who: Who, deed: Deed, card: CardId) -> String {
        let n = self.card_name(card);
        let v = |word| verb(who, word);
        match deed {
            Deed::Activate => format!("{} {n}.", v("activate")),
            Deed::ActivateEffect => format!("{} {n}'s effect.", v("activate")),
            Deed::Tribute => format!("{} {n}.", v("tribute")),
            Deed::Banish => format!("{} {n}.", v("banish")),
            Deed::Detach => format!("{} {n}.", v("detach")),
            Deed::DiscardAsCost => format!("{} {n} as the cost.", v("discard")),
            Deed::ShuffleBack => format!("{} banished {n} into the deck.", v("shuffle")),
            Deed::Attach => format!("{} {n} as material.", v("attach")),
            Deed::AddToHand => format!("{} {n} to the hand.", v("add")),
            Deed::AddBanishedToHand => format!("{} banished {n} to the hand.", v("add")),
            Deed::SetFromDeck => format!("{} {n} from the deck.", v("set")),
            Deed::SetFromGraveyard => format!("{} {n} from the graveyard.", v("set")),
            Deed::SendFromDeck => format!("{} {n} from the deck to the graveyard.", v("send")),
            Deed::SendFromPool => format!("{} {n} from the pool to the graveyard.", v("send")),
            Deed::Keep => format!("{} {n} for later.", v("keep")),
            Deed::BanishFromDeck => format!("{} {n} from the deck.", v("banish")),
            Deed::BanishFromPool => format!("{} {n} from the pool.", v("banish")),
            Deed::BanishFromGraveyard { as_material } => {
                let how = if as_material { " as material" } else { "" };
                format!("{} {n} from the graveyard{how}.", v("banish"))
            }
            Deed::AccordSummon => format!("{} {n}!", v("accord summon")),
            Deed::CortegeSummon => format!("{} {n}!", v("cortege summon")),
            Deed::EffigySummon => format!("{} {n}!", v("effigy summon")),
            Deed::Amalgamate => format!("{} its materials into {n}!", v("amalgamate")),
        }
    }

    fn fate(&self, who: Who, card: CardId, fate: Fate) -> String {
        let (who, n) = (label(who), self.card_name(card));
        match fate {
            Fate::Summoned { tag_in, defense } => {
                let how = if tag_in { "tags in" } else { "is summoned" };
                let position = if defense { " in defense" } else { "" };
                format!("{who}: {n} {how}{position}.")
            }
            Fate::Switches { attack } => {
                let to = if attack { "attack" } else { "defense" };
                format!("{who}: {n} switches to {to} position.")
            }
            Fate::Emerges => format!("{who}: {n} emerges."),
            Fate::TurnsUp => format!("{who}: {n} turns face-up."),
            Fate::TurnedDown => format!("{who}: {n} is turned face-down."),
            Fate::Destroyed { banished } => {
                let end = if banished { " and banished" } else { "" };
                format!("{who}: {n} is destroyed{end}.")
            }
            Fate::Banished => format!("{who}: {n} is banished."),
            Fate::TagsOut => format!("{who}: {n} tags out."),
            Fate::Tributed => format!("{who}: {n} is tributed."),
            Fate::Replaced => format!("{who}: {n} is replaced."),
            Fate::AlreadyInPlay => format!("{who}: {n} is already in play."),
            Fate::UsedAsMaterial => format!("{who}: {n} is used as material."),
            Fate::UsedFromPool => format!("{who}: {n} is used from the pool."),
        }
    }

    fn about(&self, card: CardId, note: Note) -> String {
        let n = self.card_name(card);
        match note {
            Note::AttackPrice => format!("{n}: attacking has a price."),
            Note::AttackerDestroyed => format!("{n}: the attacker is destroyed."),
            Note::NegatesAttack => format!("{n} negates the attack."),
            Note::CannotAttackThisTurn => format!("{n} can't attack this turn."),
            Note::AtkHalved => format!("{n}'s ATK is halved."),
            Note::Gains(v) => format!("{n} gains {v} ATK this turn."),
            Note::Burns => format!("{n} burns."),
            Note::Acts => format!("{n} acts."),
            Note::Taken { from_pool } => {
                let from = if from_pool { "pool" } else { "deck" };
                format!("{n} banished from the {from}.")
            }
            Note::Milled { from_pool } => {
                let from = if from_pool { "pool" } else { "deck" };
                format!("{n} milled from the {from}.")
            }
            Note::LeftGraveyard => format!("{n} banished from the graveyard."),
            Note::SameSpot => format!("{n}: same spot as always."),
            Note::EffectNegated => format!("The effect of {n} is negated."),
            Note::Negated => format!("{n} is negated while it is face-up."),
            Note::NegatesActivation => format!("Enemy's {n} negates the activation."),
            Note::UsedInEnemyTurn => format!("You use {n} during the enemy's turn."),
            Note::NotUsed => format!("You don't use {n}'s effect."),
            Note::YouChooseCost => format!("You choose what pays {n}'s cost."),
            Note::Picked => format!("You pick {n}."),
            Note::Drawn => format!("You draw {n}."),
            Note::YouDiscard => format!("You discard {n}."),
            Note::Eroded => format!("Eroded {n}."),
        }
    }

    fn relic_did(&self, id: &str, did: &RelicDid) -> String {
        let relic = self.reg.languages.relic_name(Lang::En, id);
        match did {
            RelicDid::Weakens(amount) => format!(
                "{relic}: enemy monsters have {amount} less ATK until the end of the enemy's first turn."
            ),
            RelicDid::Sends { cards, banished } => {
                let names: Vec<&str> = cards.iter().map(|&c| self.card_name(c)).collect();
                let place = if *banished {
                    "are banished"
                } else {
                    "go to the graveyard"
                };
                format!("{relic}: {} {place}.", names.join(" and "))
            }
            RelicDid::Heals { gain, left } => {
                format!("{relic}: you recover {gain} LP ({left} LP).")
            }
            RelicDid::LessDamage(less) => format!("{relic}: {less} less battle damage."),
            RelicDid::Draws(count) => format!("{relic}: draw {count}."),
            RelicDid::Burns(amount) => format!("{relic}: {amount} damage."),
            RelicDid::Sets(card) => format!("{relic}: {} is set.", self.card_name(*card)),
            RelicDid::LessLife(less) => format!("{relic}: the enemy starts with {less} less LP."),
            RelicDid::Boosts { card, amount } => {
                let n = self.card_name(*card);
                format!("{relic}: {n} gains {amount} ATK this turn.")
            }
            RelicDid::Energizes {
                amount,
                energy,
                max,
            } => format!("{relic}: +{amount} power energy ({energy}/{max})."),
        }
    }
}

/// "You take" / "Enemy takes".
fn verb(w: Who, v: &str) -> String {
    match w {
        Who::Player => format!("You {v}"),
        Who::Enemy if v.ends_with("sh") => format!("Enemy {v}es"),
        Who::Enemy => format!("Enemy {v}s"),
    }
}

fn label(w: Who) -> &'static str {
    match w {
        Who::Player => "You",
        Who::Enemy => "Enemy",
    }
}

/// An action's variant name.
fn action_name(a: &Action) -> String {
    let debug = format!("{a:?}");
    debug
        .split(['(', ' ', '{'])
        .next()
        .unwrap_or_default()
        .to_owned()
}
