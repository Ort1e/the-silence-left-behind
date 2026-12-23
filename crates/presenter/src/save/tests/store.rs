use super::*;
use crate::save::store::file_from;
use std::path::PathBuf;

#[test]
fn what_is_written_is_read_back() {
    let dir = Folder::new("back");
    let mut k = Keeper::open(dir.store());
    assert!(k.notice.is_none() && k.save.progress.revealed.is_empty());
    assert!(dir.text().is_none(), "opening writes nothing");
    for id in ["rb_one", "gl_two"] {
        k.save.progress.revealed.insert(id.to_owned());
        k.write();
    }
    assert!(k.notice.is_none(), "{:?}", k.notice);
    let back = Keeper::open(dir.store());
    assert_eq!(back.save.progress.revealed, k.save.progress.revealed);
    assert_eq!(
        std::fs::read_dir(dir.file().parent().expect("a folder"))
            .expect("read")
            .count(),
        1
    );
}

#[test]
fn an_older_save_misses_fields_and_a_later_one_has_more() {
    for text in [
        "(version: 1)",
        "(version: 1, colour: \"red\", progress: (gain: 2))",
    ] {
        let dir = Folder::new("fields");
        dir.put(text);
        let k = Keeper::open(dir.store());
        assert!(k.notice.is_none() && k.can_write(), "{text}");
    }
}

#[test]
fn a_damaged_save_is_kept_aside() {
    let cut = "(version: 1, revealed: [\"a\"";
    let no_version = "(revealed: [])";
    let not_text: &[u8] = &[0xff, 0x00, 0xfe];
    for bytes in [b"", cut.as_bytes(), no_version.as_bytes(), not_text] {
        let dir = Folder::new("damaged");
        dir.put(bytes);
        let mut k = Keeper::open(dir.store());
        assert!(k.notice.is_some() && k.can_write());
        let aside = std::fs::read(dir.file().with_extension("bad.ron")).expect("kept");
        assert_eq!(aside, bytes);
        k.write();
        assert!(Keeper::open(dir.store()).notice.is_none());
    }
}

/// A run from another version of the game must not take the progress with it.
#[test]
fn a_run_that_can_not_be_read_is_dropped_alone() {
    let dir = Folder::new("bad-run");
    dir.put("(version: 1, progress: (revealed: [\"a\"]), run: Some((seed: 3)))");
    let k = Keeper::open(dir.store());
    assert!(k.notice.is_some() && k.can_write() && k.save.run.is_none());
    assert!(k.save.progress.revealed.contains("a"));
}

#[test]
fn a_newer_save_stays_as_it_is() {
    let dir = Folder::new("newer");
    let text = "(version: 3, revealed: {\"a\": 1})";
    dir.put(text);
    let mut k = Keeper::open(dir.store());
    assert!(k.notice.is_some() && !k.can_write());
    k.write();
    assert_eq!(dir.text().as_deref(), Some(text));
}

#[test]
fn a_place_that_can_not_be_written_gives_a_notice() {
    let dir = Folder::new("blocked");
    // A file where the folder should be.
    std::fs::write(&dir.0, "here first").expect("written");
    let store = Store::File(dir.0.join("save.ron"));
    let mut k = Keeper::open(store);
    k.write();
    assert!(k.notice.is_some());
    std::fs::remove_file(&dir.0).expect("removed");
    let mut k = Keeper::open(Store::Browser);
    k.write();
    assert!(k.notice.is_some(), "no browser here");
}

#[test]
fn the_file_is_in_the_users_data_folder() {
    fn with(vars: &[(&str, &str)], windows: bool) -> Option<PathBuf> {
        let find = |name: &str| {
            let found = vars.iter().find(|(n, _)| *n == name);
            found.map(|(_, v)| PathBuf::from(v))
        };
        file_from(find, windows)
    }
    let path = |s: &str| Some(PathBuf::from(s));
    let home = ("HOME", "/home/me");
    let name = "the-silence-left-behind/save.ron";
    assert_eq!(
        with(&[home], false),
        path(&format!("/home/me/.local/share/{name}"))
    );
    assert_eq!(
        with(&[home, ("XDG_DATA_HOME", "/data")], false),
        path(&format!("/data/{name}"))
    );
    assert_eq!(
        with(&[home, ("XDG_DATA_HOME", "")], false),
        path(&format!("/home/me/.local/share/{name}"))
    );
    assert_eq!(
        with(&[("APPDATA", "/roaming"), home], true),
        path(&format!("/roaming/{name}"))
    );
    assert_eq!(
        with(
            &[home, ("THE_SILENCE_LEFT_BEHIND_SAVE", "/tmp/s.ron")],
            false
        ),
        path("/tmp/s.ron")
    );
    assert_eq!(with(&[], false), None);
    assert_eq!(with(&[home], true), None);
}
