//! The keys of a table of sentences (`<lang>/text.ron`, `<lang>/describe.ron`) against what is written, and the
//! `{values}` of a sentence.

use super::Texts;
use std::collections::BTreeSet;

/// A key as declared: its name, and its values (`V`: what is known of each).
pub struct Key<V: 'static> {
    pub group: &'static str,
    pub name: &'static str,
    pub values: &'static [V],
}

/// What is wrong in the table of `file`: a key missing or unknown, and for each key what `wrong` says of its sentence.
pub fn check<V>(
    file: &str,
    table: &Texts,
    keys: &[&Key<V>],
    wrong: impl Fn(&Key<V>, &str) -> Vec<String>,
) -> Vec<String> {
    let mut out = Vec::new();
    for k in keys {
        match table.get(k.group, k.name) {
            Some(sentence) => {
                let found = wrong(k, sentence).into_iter();
                out.extend(found.map(|w| format!("{file}: {}.{} {w}", k.group, k.name)));
            }
            None => out.push(format!("{file}: {}.{} is missing", k.group, k.name)),
        }
    }
    let known: BTreeSet<_> = keys.iter().map(|k| (k.group, k.name)).collect();
    let unknown = table.keys().filter(|k| !known.contains(k));
    out.extend(unknown.map(|(g, n)| format!("{file}: {g}.{n} is unknown")));
    out
}

/// The pieces of a sentence: text, then the name of a value, and so on; a lone `{` is text.
pub(super) fn pieces(sentence: &str) -> Vec<(&str, Option<&str>)> {
    let mut out = Vec::new();
    let mut rest = sentence;
    while let Some((before, (name, after))) = rest
        .split_once('{')
        .and_then(|(b, r)| Some((b, r.split_once('}')?)))
    {
        out.push((before, Some(name)));
        rest = after;
    }
    out.push((rest, None));
    out
}

/// The names of the values of a sentence.
pub fn placeholders(sentence: &str) -> BTreeSet<&str> {
    pieces(sentence)
        .into_iter()
        .filter_map(|(_, v)| v)
        .collect()
}

/// The sentence with its values; a value is never read again.
pub fn fill(sentence: &str, value: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    for (text, name) in pieces(sentence) {
        out.push_str(text);
        let Some(name) = name else { continue };
        match value(name) {
            Some(v) => out.push_str(&v),
            None => out.push_str(&format!("{{{name}}}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lone_brace_is_text() {
        assert_eq!(fill("a { b", |_| None), "a { b");
    }
}
