//! Each step of a file with each action, on a disk laid out by hand.
use std::{fs, io};

use super::{
    TempDir,
    laid_out_files::{
        BACKUP, PATH, TEMP, already_exists, bytes, item, lay_out, read, refused, write,
    },
};
use crate::{
    action::rollback,
    batch::batch_items::{ActionAtomic, AtomicBuilder, AtomicStep, ItemsPath, SourceItems},
    step::{done, placed, prepared, replaced, waiting},
};

// ── Waiting ──────────────────────────────────────────────────────────────────

#[test]
fn waiting_writes_the_temp_file_for_create_and_for_modify() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));

        assert!(matches!(
            waiting::run(&action, &item),
            Ok(AtomicStep::Prepared)
        ));
        assert_eq!(read(&item.temp_path), "new");
        assert_eq!(dir.entries(), [TEMP]);
    }
}

#[test]
fn waiting_has_nothing_to_undo() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("mine"), None, None);

    assert!(matches!(
        waiting::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert_eq!(read(&item.path), "mine");
    assert_eq!(dir.entries(), [PATH]);
}

#[test]
fn waiting_refuses_to_start_over_a_leftover_backup() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, None, None, Some("stale"));

        assert!(already_exists(waiting::run(&action, &item)));
        assert_eq!(read(&item.backup_path), "stale");
        assert_eq!(dir.entries(), [BACKUP]);
    }
}

#[test]
fn waiting_links_a_file_source_without_touching_it() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        write(&dir.join("staged"), "upload");
        let item = item(&dir, SourceItems::File(dir.join("staged")));

        assert!(matches!(
            waiting::run(&action, &item),
            Ok(AtomicStep::Prepared)
        ));
        assert_eq!(read(&item.temp_path), "upload");
        assert_eq!(read(&dir.join("staged")), "upload");
        assert_eq!(dir.entries(), [TEMP, "staged"]);
    }
}

// ── Prepared ─────────────────────────────────────────────────────────────────

#[test]
fn prepared_create_places_the_file_and_keeps_the_temp_file() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, None, Some("new"), None);

    assert!(matches!(
        prepared::run(&ActionAtomic::Create, &item),
        Ok(AtomicStep::Placed)
    ));
    assert_eq!(read(&item.path), "new");
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

#[test]
fn prepared_create_never_overwrites() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("mine"), Some("new"), None);

    assert!(already_exists(prepared::run(&ActionAtomic::Create, &item)));
    assert_eq!(read(&item.path), "mine");
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

#[test]
fn prepared_modify_keeps_the_original_as_a_backup() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("old"), Some("new"), None);

    assert!(matches!(
        prepared::run(&ActionAtomic::Modify, &item),
        Ok(AtomicStep::Replaced)
    ));
    assert_eq!(read(&item.path), "new");
    assert_eq!(read(&item.backup_path), "old");
    assert_eq!(dir.entries(), [PATH, BACKUP, TEMP]);
}

#[test]
fn prepared_modify_without_an_original_only_places() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, None, Some("new"), None);

    assert!(matches!(
        prepared::run(&ActionAtomic::Modify, &item),
        Ok(AtomicStep::Placed)
    ));
    assert_eq!(read(&item.path), "new");
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

#[test]
fn prepared_rollback_only_drops_the_temp_file_when_nothing_moved() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("mine"), Some("new"), None);

    assert!(matches!(
        prepared::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert_eq!(read(&item.path), "mine");
    assert_eq!(dir.entries(), [PATH]);
}

// `replace` stopped right after the backup: the original may still be at
// `path`, or already gone.
#[test]
fn prepared_rollback_puts_the_original_back_after_an_interrupted_replace() {
    for original_still_there in [true, false] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(
            &item,
            original_still_there.then_some("old"),
            Some("new"),
            Some("old"),
        );

        assert!(matches!(
            prepared::run(&ActionAtomic::Rollback, &item),
            Ok(AtomicStep::Waiting)
        ));
        assert_eq!(read(&item.path), "old");
        assert_eq!(dir.entries(), [PATH]);
    }
}

// ── Placed ───────────────────────────────────────────────────────────────────

#[test]
fn placed_is_done_without_touching_the_disk() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, Some("new"), Some("new"), None);

        assert!(matches!(placed::run(&action, &item), Ok(AtomicStep::Done)));
        assert_eq!(dir.entries(), [PATH, TEMP]);
    }
}

#[test]
fn placed_rollback_removes_the_file_it_placed() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), None);

    assert!(matches!(
        placed::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert!(dir.entries().is_empty());
}

// ── Replaced ─────────────────────────────────────────────────────────────────

#[test]
fn replaced_modify_is_done_without_touching_the_disk() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), Some("old"));

    assert!(matches!(
        replaced::run(&ActionAtomic::Modify, &item),
        Ok(AtomicStep::Done)
    ));
    assert_eq!(dir.entries(), [PATH, BACKUP, TEMP]);
}

#[test]
fn replaced_rollback_puts_the_original_back() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), Some("old"));

    assert!(matches!(
        replaced::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert_eq!(read(&item.path), "old");
    assert_eq!(dir.entries(), [PATH]);
}

#[test]
fn a_creation_can_never_be_at_replaced() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), Some("old"));

    assert!(refused(replaced::run(&ActionAtomic::Create, &item)));
    assert_eq!(dir.entries(), [PATH, BACKUP, TEMP]);
}

// ── Done ─────────────────────────────────────────────────────────────────────

#[test]
fn done_stays_done_without_touching_the_disk() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, Some("new"), Some("new"), Some("old"));

        assert!(matches!(done::run(&action, &item), Ok(AtomicStep::Done)));
        assert_eq!(dir.entries(), [PATH, BACKUP, TEMP]);
    }
}

#[test]
fn done_finish_removes_the_backup_and_the_temp_file_and_can_run_twice() {
    for backup in [Some("old"), None] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, Some("new"), Some("new"), backup);

        for _ in 0..2 {
            assert!(matches!(
                done::run(&ActionAtomic::Finish, &item),
                Ok(AtomicStep::Done)
            ));
            assert_eq!(read(&item.path), "new");
            assert_eq!(dir.entries(), [PATH]);
        }
    }
}

#[test]
fn done_rollback_puts_the_original_back_when_there_was_one() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), Some("old"));

    assert!(matches!(
        done::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert_eq!(read(&item.path), "old");
    assert_eq!(dir.entries(), [PATH]);
}

#[test]
fn done_rollback_removes_the_file_when_nothing_was_there_before() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("new"), Some("new"), None);

    assert!(matches!(
        done::run(&ActionAtomic::Rollback, &item),
        Ok(AtomicStep::Waiting)
    ));
    assert!(dir.entries().is_empty());
}

// ── Cells that are refused, and a rollback run again ─────────────────────────

#[test]
fn finish_is_refused_before_done() {
    let steps: [fn(&ActionAtomic, &ItemsPath) -> io::Result<AtomicStep>; 4] =
        [waiting::run, prepared::run, placed::run, replaced::run];
    for run in steps {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, Some("new"), Some("new"), Some("old"));

        assert!(refused(run(&ActionAtomic::Finish, &item)));
        assert_eq!(dir.entries(), [PATH, BACKUP, TEMP]);
    }
}

// A restore cut right before its last line leaves the original at `path` and
// the backup still there: running it again must not lose the original.
#[test]
fn a_restore_run_again_keeps_the_original() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    lay_out(&item, Some("old"), None, Some("old"));

    assert!(matches!(rollback::restore(&item), Ok(AtomicStep::Waiting)));
    assert_eq!(read(&item.path), "old");
    assert_eq!(dir.entries(), [PATH]);
}

// A directory at `path`: its backup can't be made. The error is the backup's
// own, not "a file is in the way" from placing the new content over it, and
// no half-made backup is left.
#[cfg(unix)]
#[test]
fn prepared_modify_reports_the_backup_that_failed() {
    let dir = TempDir::new();
    let item = item(&dir, bytes("new"));
    fs::create_dir(&item.path).unwrap();
    write(&item.temp_path, "new");

    let error = prepared::run(&ActionAtomic::Modify, &item).err().unwrap();

    assert_ne!(error.kind(), io::ErrorKind::AlreadyExists);
    assert!(item.path.is_dir());
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

// An empty batch is the everyday case of a command that finds nothing to
// write: it makes no folder for a journal it has no use for.
#[test]
fn an_empty_batch_does_not_even_make_the_journal_s_folder() {
    let dir = TempDir::new();

    AtomicBuilder::create()
        .journal(dir.join("not/made"))
        .start()
        .unwrap();
    AtomicBuilder::modify()
        .journal(dir.join("not/made"))
        .start()
        .unwrap();

    assert!(dir.entries().is_empty());
}
