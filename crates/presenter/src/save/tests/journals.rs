use super::*;

/// A write refused (a full storage) is tried again without the journals: the progress is kept.
#[test]
fn a_failed_write_is_tried_again_without_the_journals() {
    let dir = Folder::new("small");
    let mut k = Keeper::open(Store::Small(dir.file(), 4000));
    k.save.progress.revealed.insert("rb_one".to_owned());
    k.save.journal.line("x".repeat(5000));
    k.write();
    assert!(k.notice.is_none(), "{:?}", k.notice);
    let back = Keeper::open(dir.store());
    assert!(back.save.progress.revealed.contains("rb_one"));
    assert!(back.save.journal.is_empty() && back.save.last_journal.is_none());
    k.save.journal = Journal::default();
    k.save.progress.revealed.insert("x".repeat(5000));
    k.write();
    assert!(matches!(k.notice, Some(Notice::WriteFailed { .. })));
}

/// The saved run's journal is the last one when the run can't be read, and a save without journals reads.
#[test]
fn an_unreadable_run_keeps_its_journal() {
    let dir = Folder::new("journal-lost");
    dir.put(
        "(version: 2, progress: (), run: Some((seed: 3)), \
         journal: (sections: [(title: \"Floor 1\", lines: [\"Took a card.\"])]))",
    );
    let k = Keeper::open(dir.store());
    assert!(k.save.run.is_none() && k.save.journal.is_empty());
    let last = k.save.last_journal.expect("archived");
    assert_eq!(last.sections[0].lines.len(), 2, "{last:?}");
}
