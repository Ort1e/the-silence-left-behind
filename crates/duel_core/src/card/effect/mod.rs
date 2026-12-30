//! Effects: when they happen (`Trigger`), what they cost and what they do (`Action`).

mod action;
mod catalogue;
mod cost;
mod trigger;

pub use action::Action;
pub use catalogue::{Variant, VariantField};
pub use cost::Cost;
pub use trigger::{ALL, CounterSource, Emerge, Trigger, Zones};

use serde::{Deserialize, Serialize, de::Error as _};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Effect {
    pub trigger: Trigger,
    pub action: Action,
    /// One use a turn for all copies of the card, each effect of a card on its own. An effect you decline isn't
    /// used; one that is negated is.
    #[serde(default)]
    pub once_per_turn: bool,
    /// The card's effects of this kind can be used only once in the whole fight.
    #[serde(default)]
    pub once_per_fight: bool,
    /// Quick, enemy only: all of the side's effects marked so share one use a turn (the first to answer spends it).
    #[serde(default)]
    pub shared_answer: bool,
    #[serde(default)]
    pub cost: Option<Cost>,
    /// A trigger that always happens ("must"); without it the player chooses ("you can").
    #[serde(default)]
    pub mandatory: bool,
    /// Only while your life is this or less, read as the effect resolves, before any of its actions. A target it
    /// lacks doesn't stop the card's other actions.
    #[serde(default)]
    pub if_life_at_most: Option<i32>,
}

/// What the data writes for one effect: `action: X`, or `actions: [X, Y]` for several on the same trigger.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectDef {
    trigger: Trigger,
    #[serde(default, deserialize_with = "some")]
    action: Option<Action>,
    #[serde(default)]
    actions: Vec<Action>,
    #[serde(default)]
    once_per_turn: bool,
    #[serde(default)]
    once_per_fight: bool,
    #[serde(default)]
    shared_answer: bool,
    #[serde(default)]
    cost: Option<Cost>,
    #[serde(default)]
    mandatory: bool,
    #[serde(default)]
    if_life_at_most: Option<i32>,
}

/// A present field is `Some`, without writing `Some(...)` in the data.
fn some<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Action>, D::Error> {
    Action::deserialize(d).map(Some)
}

/// Reads a card's `effects`. A list in `actions:` becomes one effect per action, in order, all with the same
/// trigger. The cost and the use limits stay on the first one only (paid and spent once); the life condition and
/// `mandatory` are copied, they gate each action.
pub(crate) fn effects_list<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Vec<Effect>, D::Error> {
    let defs = Vec::<EffectDef>::deserialize(d)?;
    let mut out = Vec::new();
    for def in defs {
        let actions: Vec<Action> = match def.action {
            Some(_) if !def.actions.is_empty() => {
                return Err(D::Error::custom(
                    "an effect has `action` or `actions`, not both",
                ));
            }
            Some(a) => vec![a],
            None if def.actions.is_empty() => {
                return Err(D::Error::custom("an effect needs `action` or `actions`"));
            }
            None => def.actions,
        };
        for (i, action) in actions.into_iter().enumerate() {
            let first = i == 0;
            out.push(Effect {
                trigger: def.trigger,
                action,
                once_per_turn: first && def.once_per_turn,
                once_per_fight: first && def.once_per_fight,
                shared_answer: first && def.shared_answer,
                cost: if first { def.cost.clone() } else { None },
                mandatory: def.mandatory,
                if_life_at_most: def.if_life_at_most,
            });
        }
    }
    Ok(out)
}
