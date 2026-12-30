//! What a fight used of the card language: each action resolved and each cost paid, with the card it came from.
//! Nothing is kept unless a caller `watch`es (the docs generator, to say which scenarios test which part of the
//! language); the fight itself never reads it, so games stay the same.

use std::cell::RefCell;

/// One use: the kind (`Action` or `Cost`), the variant's name, and the card id it came from (if any).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Use {
    pub kind: &'static str,
    pub variant: String,
    pub card: Option<String>,
}

thread_local! {
    static USED: RefCell<Option<Vec<Use>>> = const { RefCell::new(None) };
}

/// The variant's name of an enum value, from its `Debug` form: `SearchDeck(..)` -> `SearchDeck`.
pub fn variant_name(debug: &str) -> String {
    debug
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// The word a once-per-turn limit of `e` goes by: its trigger, or its action if it is continuous.
pub fn limit_word(e: &crate::card::Effect) -> String {
    let debug = match e.trigger {
        crate::card::Trigger::Continuous => format!("{:?}", e.action),
        t => format!("{t:?}"),
    };
    variant_name(&debug)
}

/// Runs `f` and gives what it used, on this thread.
pub fn watch<R>(f: impl FnOnce() -> R) -> (R, Vec<Use>) {
    let outer = USED.with(|u| u.borrow_mut().replace(Vec::new()));
    let r = f();
    let mut used = USED
        .with(|u| std::mem::replace(&mut *u.borrow_mut(), outer))
        .unwrap_or_default();
    used.sort();
    used.dedup();
    (r, used)
}

/// Notes that the action `a` of card `card` took effect (a continuous, replacement or trap action read where it
/// applies), if someone is watching.
pub(crate) fn applied(reg: &crate::Registry, card: crate::CardId, a: &crate::card::Action) {
    note(
        "Action",
        || format!("{a:?}"),
        || Some(reg.get(card).id.clone()),
    );
}

/// Notes that the word `variant` of card `card` took effect where the engine reads it outside the resolution of an
/// action (a quick graveyard effect, a negation, a protection), if someone is watching.
pub(crate) fn named(reg: &crate::Registry, card: crate::CardId, kind: &'static str, variant: &str) {
    note(
        kind,
        || variant.to_owned(),
        || Some(reg.get(card).id.clone()),
    );
}

/// Notes a use, if someone is watching.
pub(crate) fn note(
    kind: &'static str,
    debug: impl FnOnce() -> String,
    card: impl FnOnce() -> Option<String>,
) {
    USED.with(|u| {
        if let Some(v) = u.borrow_mut().as_mut() {
            v.push(Use {
                kind,
                variant: variant_name(&debug()),
                card: card(),
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_variant_name_is_the_debug_form_up_to_its_fields() {
        assert_eq!(variant_name("SearchDeck(..)"), "SearchDeck");
        assert_eq!(variant_name("Damage { amount: 3 }"), "Damage");
        assert_eq!(variant_name("Plain"), "Plain");
        assert_eq!(variant_name(""), "");
    }

    #[test]
    fn nothing_is_kept_unless_someone_watches() {
        note("Action", || "Draw(1)".to_owned(), || None);
        let (_, used) = watch(|| ());
        assert!(used.is_empty());
    }

    #[test]
    fn a_watch_gives_the_uses_sorted_and_once_and_nests() {
        let card = || Some("c".to_owned());
        let ((_, inner), outer) = watch(|| {
            note("Cost", || "Pay(2)".to_owned(), card);
            let seen = watch(|| note("Action", || "Draw(1)".to_owned(), card));
            note("Action", || "Draw(1)".to_owned(), card);
            note("Action", || "Draw(1)".to_owned(), card);
            seen
        });
        assert_eq!(inner.len(), 1);
        assert_eq!(inner[0].variant, "Draw");
        // The inner watch took its own uses: the outer has its cost and one (deduplicated) Draw.
        let kinds: Vec<_> = outer.iter().map(|u| (u.kind, u.variant.as_str())).collect();
        assert_eq!(kinds, [("Action", "Draw"), ("Cost", "Pay")]);
    }
}
