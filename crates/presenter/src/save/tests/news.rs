use super::*;

/// The patch notes of three releases.
fn notes() -> Vec<crate::changelog::Release> {
    crate::changelog::parse("## 1.10.0 - c\n\n- c\n\n## 1.9.0 - b\n\n- b\n\n## 1.0.0 - a\n\n- a\n")
}

fn news(k: &mut Keeper, all: &[crate::changelog::Release], current: &str) -> Vec<String> {
    let shown = k.news_in(all, current);
    shown.iter().map(|r| r.version.clone()).collect()
}

#[test]
fn the_patch_notes_show_once_after_an_update() {
    let all = notes();
    let dir = Folder::new("news");
    // A 1.0.0 save has no version seen.
    dir.put("(version: 2, language: Fr)");
    let mut k = Keeper::open(dir.store());
    assert_eq!(news(&mut k, &all, "1.10.0"), ["1.10.0", "1.9.0"]);
    k.saw("1.10.0");
    k.write();
    let mut k = Keeper::open(dir.store());
    assert!(news(&mut k, &all, "1.10.0").is_empty(), "once");
    // An older game on the same save shows nothing and doesn't lower it.
    assert!(news(&mut k, &all, "1.9.0").is_empty());
    k.saw("1.9.0");
    assert_eq!(k.save.seen_version.as_deref(), Some("1.10.0"));
    k.reset();
    assert_eq!(
        Keeper::open(dir.store()).save.seen_version.as_deref(),
        Some("1.10.0"),
        "kept by a reset"
    );
}

#[test]
fn no_patch_notes_without_a_save_to_update() {
    let all = notes();
    // No save yet: nothing to tell, and the next update tells what is new from this one.
    let dir = Folder::new("news-none");
    let mut k = Keeper::open(dir.store());
    assert!(news(&mut k, &all, "1.9.0").is_empty());
    k.write();
    let mut k = Keeper::open(dir.store());
    assert_eq!(news(&mut k, &all, "1.10.0"), ["1.10.0"]);
    // A damaged save, set aside: a new one.
    let dir = Folder::new("news-damaged");
    dir.put("(version: 2, progress: (");
    let mut k = Keeper::open(dir.store());
    assert!(news(&mut k, &all, "1.10.0").is_empty());
    // Locked: a save that can't be read, a newer one.
    let mut k = Keeper::open(Store::Browser);
    assert!(news(&mut k, &all, "1.10.0").is_empty());
    let dir = Folder::new("news-newer");
    dir.put("(version: 99)");
    let mut k = Keeper::open(dir.store());
    assert!(news(&mut k, &all, "1.10.0").is_empty());
    // A save whose run can't be read keeps the version it saw.
    let dir = Folder::new("news-run");
    dir.put("(version: 2, progress: (), seen_version: Some(\"1.9.0\"), run: Some((seed: 3)))");
    let mut k = Keeper::open(dir.store());
    assert_eq!(news(&mut k, &all, "1.10.0"), ["1.10.0"]);
}

/// The long-press hint is shown once: the save remembers it, an older save hasn't seen it.
#[test]
fn the_touch_hint_is_due_once() {
    use crate::Session;
    let content = duel_core::Content::load_default().expect("data/ loads");
    let dir = Folder::new("touch-hint");
    dir.put("(version: 2, settings: (volume: 30))");
    let mut s = Session::new(content.clone(), None);
    s.keep_in(dir.store());
    assert!(s.touch_hint_due());
    s.saw_touch_hint();
    assert!(!s.touch_hint_due());
    let mut back = Session::new(content, None);
    back.keep_in(dir.store());
    assert!(!back.touch_hint_due() && back.settings().volume == 30);
}
