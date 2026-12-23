//! A section of the changelog as written, for what is published with a release (`crates/releaser`): `parse` keeps
//! the plain text the game shows, not the Markdown.

/// The lines of a section, "Unreleased" or a version (its heading may end with " - date"), blank lines around
/// trimmed; empty if there is no such section.
pub fn section(text: &str, want: &str) -> String {
    let lines: Vec<&str> = text
        .lines()
        .skip_while(|line| !is_heading(line, want))
        .skip(1)
        .take_while(|line| !line.starts_with("## "))
        .collect();
    let blank = |line: &&str| line.trim().is_empty();
    let start = lines.iter().position(|l| !blank(l)).unwrap_or(lines.len());
    let end = lines
        .iter()
        .rposition(|l| !blank(l))
        .map_or(start, |i| i + 1);
    lines[start..end].join("\n")
}

/// Whether `line` is the heading of `want`.
pub fn is_heading(line: &str, want: &str) -> bool {
    line.strip_prefix("## ")
        .and_then(|h| h.strip_prefix(want))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with(" - "))
}
