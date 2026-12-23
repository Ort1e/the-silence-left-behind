//! The credits' data that lives in a file: the authors of the icons (`assets/CREDITS.md`, the table's
//! Author column), so the screen can't fall behind the licence file.

const FILE: &str = include_str!("../assets/CREDITS.md");

/// The distinct authors of the icons, in alphabetical order.
pub fn icon_authors() -> Vec<&'static str> {
    let mut authors: Vec<&str> = FILE
        .lines()
        .filter(|l| l.starts_with("| `"))
        .filter_map(|l| l.split('|').nth(2))
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    authors.sort_unstable();
    authors.dedup();
    authors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_authors_are_read_from_the_table() {
        let authors = icon_authors();
        for name in ["Lorc", "Delapouite", "Faithtoken"] {
            assert!(authors.contains(&name), "{name} missing from {authors:?}");
        }
        assert!(authors.iter().all(|a| !a.contains(' ') && !a.contains('`')));
    }
}
