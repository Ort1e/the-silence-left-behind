//! The patch notes: the numbered releases of the repository's `CHANGELOG.md`, built into the game. The notes are in
//! English only (`docs/DECISIONS.md`); `## Unreleased` isn't shown. A release with `### ` categories may open with a
//! `- ` bullet above the first one: its summary.

mod section;

pub use section::{is_heading, section};

use std::cmp::Ordering;
use std::sync::OnceLock;

/// The changelog as written: the releaser (`crates/releaser`) turns its Unreleased section into the version it releases.
pub const TEXT: &str = include_str!("../../../../CHANGELOG.md");

/// One `## <version> - <date>` section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The release's name: a first line written `*Name*` under its heading.
    pub name: Option<String>,
    /// Its heading without the `## `: the version and the date, with the name between them.
    pub title: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A `### ` category of a release.
    Heading(String),
    /// A paragraph.
    Text(String),
    /// A list item.
    Item(String),
}

impl Line {
    pub fn text(&self) -> &str {
        match self {
            Line::Heading(s) | Line::Text(s) | Line::Item(s) => s,
        }
    }
}

/// The releases of the game's changelog, newest first.
pub fn releases() -> &'static [Release] {
    static ALL: OnceLock<Vec<Release>> = OnceLock::new();
    ALL.get_or_init(|| parse(TEXT))
}

/// The numbered releases of a changelog, newest first; the text above the first one and Unreleased are left out.
pub fn parse(text: &str) -> Vec<Release> {
    let mut out: Vec<Release> = Vec::new();
    // In a numbered section; after a blank line.
    let (mut open, mut blank) = (false, true);
    for raw in text.lines() {
        if let Some(heading) = raw.strip_prefix("## ") {
            let heading = heading.trim();
            let version = heading.split(" - ").next().unwrap_or_default().trim();
            open = version.starts_with(|c: char| c.is_ascii_digit());
            blank = true;
            if open {
                out.push(Release {
                    version: version.to_owned(),
                    name: None,
                    title: heading.to_owned(),
                    lines: Vec::new(),
                });
            }
            continue;
        }
        let Some(release) = out.last_mut().filter(|_| open) else {
            continue;
        };
        let line = raw.trim();
        let lines = &mut release.lines;
        if lines.is_empty()
            && let Some(name) = name_line(line)
        {
            release.title = release.title.replacen(
                &release.version,
                &format!("{} · {name}", release.version),
                1,
            );
            release.name = Some(name);
            blank = true;
            continue;
        }
        if let Some(heading) = line.strip_prefix("### ") {
            lines.push(Line::Heading(plain(heading)));
            // What follows is never the rest of the heading.
            blank = true;
            continue;
        }
        if let Some(item) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            lines.push(Line::Item(plain(item)));
        } else if let Some(Line::Text(s) | Line::Item(s)) = lines.last_mut().filter(|_| !blank) {
            // The same paragraph or item, on the next line.
            if !line.is_empty() {
                s.push(' ');
                s.push_str(&plain(line));
            }
        } else if !line.is_empty() {
            lines.push(Line::Text(plain(line)));
        }
        blank = line.is_empty();
    }
    out.iter_mut().for_each(summarize);
    out.sort_by(|a, b| compare(&b.version, &a.version));
    out
}

/// In a release with categories, a first bullet above the first `### ` describes the whole release: a paragraph
/// shown under the title, before the categories.
fn summarize(release: &mut Release) {
    let has_categories = release.lines.iter().any(|l| matches!(l, Line::Heading(_)));
    if has_categories && let Some(Line::Item(s)) = release.lines.first() {
        release.lines[0] = Line::Text(s.clone());
    }
}

/// `*Name*`, and nothing else on the line.
fn name_line(line: &str) -> Option<String> {
    let name = line.strip_prefix('*')?.strip_suffix('*')?;
    let bare = !name.is_empty() && !name.starts_with([' ', '*']) && !name.contains('*');
    bare.then(|| plain(name))
}

/// A version with its release's name, if it has one: "1.5.0 · The Curtain Rises".
pub fn label(all: &[Release], version: &str) -> String {
    match all.iter().find(|r| r.version == version) {
        Some(Release { name: Some(n), .. }) => format!("{version} · {n}"),
        _ => version.to_owned(),
    }
}

/// Without the marks of Markdown: the screen writes plain text.
fn plain(s: &str) -> String {
    s.replace("**", "").replace('`', "")
}

/// The releases after `seen` up to `current`, newest first.
pub fn since<'a>(all: &'a [Release], seen: &str, current: &str) -> Vec<&'a Release> {
    let wanted = |r: &&Release| {
        compare(&r.version, seen) == Ordering::Greater
            && compare(&r.version, current) != Ordering::Greater
    };
    all.iter().filter(wanted).collect()
}

/// Versions compared number by number: 1.10 comes after 1.9. What isn't a number counts as 0.
pub fn compare(a: &str, b: &str) -> Ordering {
    let numbers = |s: &str| -> Vec<u64> {
        let s = s.trim().trim_start_matches('v');
        let s = s.split(['-', '+']).next().unwrap_or_default();
        s.split('.').map(|n| n.parse().unwrap_or(0)).collect()
    };
    let (a, b) = (numbers(a), numbers(b));
    let n = a.len().max(b.len());
    let at = |v: &[u64], i: usize| v.get(i).copied().unwrap_or(0);
    (0..n)
        .map(|i| at(&a, i).cmp(&at(&b, i)))
        .find(|o| o.is_ne())
        .unwrap_or(Ordering::Equal)
}

/// What one page shows: a release, or the part of it that fits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page<'a> {
    pub release: &'a Release,
    pub lines: &'a [Line],
}

/// The releases cut in pages of about `rows` rows of `width` characters; a release starts a page, and a heading
/// stays with the line under it.
pub fn pages<'a>(releases: &[&'a Release], width: usize, rows: usize) -> Vec<Page<'a>> {
    // The title and the gap under it; a gap between two lines.
    const TITLE: usize = 2;
    let cost = |l: &Line| l.text().chars().count().div_ceil(width.max(1)).max(1) + 1;
    let mut out = Vec::new();
    for r in releases {
        let mut start = 0;
        let mut used = TITLE;
        for (i, l) in r.lines.iter().enumerate() {
            // A heading needs room for the line under it too.
            let under = match l {
                Line::Heading(_) => r.lines.get(i + 1).map_or(0, cost),
                _ => 0,
            };
            let after_heading = matches!(r.lines[..i].last(), Some(Line::Heading(_)));
            if i > start && !after_heading && used + cost(l) + under > rows {
                out.push(Page {
                    release: r,
                    lines: &r.lines[start..i],
                });
                start = i;
                used = TITLE;
            }
            used += cost(l);
        }
        out.push(Page {
            release: r,
            lines: &r.lines[start..],
        });
    }
    out
}

#[cfg(test)]
mod tests;
