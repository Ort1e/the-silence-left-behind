//! The tags, the races and the nouns of a language, as written.

use super::{Forms, Gendered, Nouns};
use crate::lang::written::Written;

impl Nouns {
    pub(crate) fn written(&self, out: &mut Written) {
        let Nouns { tags, races, nouns } = self;
        for (what, group) in [("nouns.tag", tags), ("nouns.race", races)] {
            for (id, Forms { one, many }) in group {
                out.add(what, &format!("{id}.one"), one);
                out.add(what, &format!("{id}.many"), many);
            }
        }
        for (id, noun) in nouns {
            // The gender is the language's own: English has none to compare.
            let Gendered {
                one,
                many,
                feminine: _,
            } = noun;
            out.add("nouns.noun", &format!("{id}.one"), one);
            out.add("nouns.noun", &format!("{id}.many"), many);
        }
    }
}
