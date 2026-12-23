//! The syntax of a phrase: text with `{values}`, `<imperative|infinitive>`, `[n:one|many]`, `[card:masculine|feminine]`.
//! The two sides of a choice hold text and values only, and can be empty.

use crate::lang::keys::pieces;

/// A part of a phrase, its values not filled yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Part<'a> {
    Text(&'a str),
    /// The imperative, the infinitive.
    Mood(&'a str, &'a str),
    /// On a value: its first side (one, masculine), its second (many, feminine).
    Choice(&'a str, &'a str, &'a str),
}

pub(super) fn parts(phrase: &str) -> Result<Vec<Part<'_>>, String> {
    let mut out = Vec::new();
    let mut rest = phrase;
    while let Some(at) = rest.find(['<', '[']) {
        out.push(Part::Text(text(&rest[..at])?));
        let (mood, close) = (rest[at..].starts_with('<'), &rest[at + 1..]);
        let end = if mood { '>' } else { ']' };
        let not_closed = || format!("has '{}' without its '{end}'", &rest[at..]);
        let (inside, after) = close.split_once(end).ok_or_else(not_closed)?;
        let (by, sides) = match inside.split_once(':') {
            Some(named) if !mood => named,
            None if !mood => return Err(format!("has '[{inside}]' without a value and ':'")),
            _ => ("", inside),
        };
        let (first, second) = sides
            .split_once('|')
            .ok_or_else(|| format!("has '{inside}' without a '|'"))?;
        let (first, second) = (text(first)?, text(second)?);
        out.push(match mood {
            true => Part::Mood(first, second),
            false => Part::Choice(by, first, second),
        });
        rest = after;
    }
    out.push(Part::Text(text(rest)?));
    Ok(out)
}

/// Text with values and nothing else.
fn text(part: &str) -> Result<&str, String> {
    let mut plain = pieces(part).into_iter().map(|(t, _)| t);
    match plain.any(|t| t.contains(['<', '>', '[', ']', '|', '{', '}'])) {
        true => Err(format!("has a bracket too many in '{part}'")),
        false => Ok(part),
    }
}
