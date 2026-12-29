//! Whole batches, run through the builder's own entry points.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[cfg(unix)]
use super::laid_out_files::mode;
use super::{
    TempDir,
    laid_out_files::{PATH, TEMP, already_exists, bytes, read, write},
};
use crate::batch::batch_items::{AtomicBuilder, SourceItems};

// ── Whole batches ────────────────────────────────────────────────────────────

#[test]
fn a_create_batch_writes_every_file_and_nothing_else() {
    let dir = TempDir::new();
    AtomicBuilder::create()
        .add(dir.join("a.txt"), bytes("a"), false)
        .unwrap()
        .add(dir.join("sub/deep/b.txt"), bytes("b"), false)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("a.txt")), "a");
    assert_eq!(read(&dir.join("sub/deep/b.txt")), "b");
    assert_eq!(
        dir.entries(),
        ["a.txt", "sub", "sub/deep", "sub/deep/b.txt"]
    );
}

#[test]
fn a_create_batch_meeting_an_existing_file_leaves_the_disk_as_it_was() {
    let dir = TempDir::new();
    write(&dir.join("taken.txt"), "mine");

    let outcome = AtomicBuilder::create()
        .add(dir.join("sub/new.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("taken.txt"), bytes("theirs"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("taken.txt")), "mine");
    assert_eq!(dir.entries(), ["taken.txt"]);
}

#[test]
fn a_directory_at_the_path_counts_as_an_existing_file() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("taken")).unwrap();

    let outcome = AtomicBuilder::create()
        .add(dir.join("taken"), bytes("new"), false)
        .unwrap()
        .start();

    // Refused on both, under the name each system gives it.
    let refusal = if cfg!(windows) {
        io::ErrorKind::PermissionDenied
    } else {
        io::ErrorKind::AlreadyExists
    };
    assert_eq!(outcome.unwrap_err().kind(), refusal);
    assert_eq!(dir.entries(), ["taken"]);
}

#[test]
fn a_directory_that_was_already_there_survives_the_rollback() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("keep")).unwrap();
    write(&dir.join("keep/taken.txt"), "mine");

    let outcome = AtomicBuilder::create()
        .add(dir.join("keep/new.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("keep/made/deep.txt"), bytes("deep"), false)
        .unwrap()
        .add(dir.join("keep/taken.txt"), bytes("theirs"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("keep/taken.txt")), "mine");
    assert_eq!(dir.entries(), ["keep", "keep/taken.txt"]);
}

#[test]
fn a_modify_batch_replaces_a_file_and_cleans_up_after_itself() {
    let dir = TempDir::new();
    write(&dir.join("old.txt"), "before");

    AtomicBuilder::modify()
        .add(dir.join("old.txt"), bytes("after"), false)
        .unwrap()
        .add(dir.join("new.txt"), bytes("fresh"), false)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("old.txt")), "after");
    assert_eq!(read(&dir.join("new.txt")), "fresh");
    assert_eq!(dir.entries(), ["new.txt", "old.txt"]);
}

// A directory can be neither hard-linked nor copied as a file: the backup of
// `b.txt` fails once `a.txt` has already been replaced.
#[cfg(unix)]
#[test]
fn a_modify_batch_failing_halfway_puts_every_original_back() {
    let dir = TempDir::new();
    write(&dir.join("a.txt"), "before");
    fs::create_dir(dir.join("b.txt")).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join("a.txt"), bytes("after"), false)
        .unwrap()
        .add(dir.join("b.txt"), bytes("new"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert_eq!(read(&dir.join("a.txt")), "before");
    assert!(dir.join("b.txt").is_dir());
    assert_eq!(dir.entries(), ["a.txt", "b.txt"]);
}

#[test]
fn a_leftover_backup_stops_the_batch_before_any_file_is_touched() {
    let dir = TempDir::new();
    write(&dir.join("first.txt"), "one");
    write(&dir.join("second.txt"), "two");
    write(&dir.join("second.txt.runique-bak"), "stale");

    let outcome = AtomicBuilder::modify()
        .add(dir.join("first.txt"), bytes("new one"), false)
        .unwrap()
        .add(dir.join("second.txt"), bytes("new two"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("first.txt")), "one");
    assert_eq!(read(&dir.join("second.txt")), "two");
    assert_eq!(read(&dir.join("second.txt.runique-bak")), "stale");
    assert_eq!(
        dir.entries(),
        ["first.txt", "second.txt", "second.txt.runique-bak"]
    );
}

// A temp file left by an interrupted batch may be a hard link to the file
// itself: writing into it would change the file before any backup exists.
#[test]
fn a_stale_temp_file_is_never_written_through() {
    let dir = TempDir::new();
    write(&dir.join(PATH), "current");
    fs::hard_link(dir.join(PATH), dir.join(TEMP)).unwrap();

    let outcome = AtomicBuilder::create()
        .add(dir.join(PATH), bytes("new"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join(PATH)), "current");
}

#[test]
fn the_same_path_twice_is_refused_when_added() {
    let dir = TempDir::new();
    let outcome = AtomicBuilder::create()
        .add(dir.join("a.txt"), bytes("a"), false)
        .unwrap()
        .add(dir.join("a.txt"), bytes("again"), false);

    assert!(already_exists(outcome));
}

// `sub/../a.txt` is `a.txt` on disk but another key in the batch: the second
// one meets the file the first just placed, and the whole batch is undone.
#[test]
fn two_spellings_of_one_path_undo_the_whole_batch() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("sub")).unwrap();

    let outcome = AtomicBuilder::create()
        .add(dir.join("a.txt"), bytes("first"), false)
        .unwrap()
        .add(dir.join("sub/../a.txt"), bytes("second"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(dir.entries(), ["sub"]);
}

#[test]
fn an_empty_batch_does_nothing() {
    let dir = TempDir::new();
    AtomicBuilder::create().start().unwrap();
    AtomicBuilder::modify().start().unwrap();
    assert!(dir.entries().is_empty());
}

#[test]
fn a_file_source_ends_up_at_the_path_and_stays_where_it_was() {
    let dir = TempDir::new();
    write(&dir.join("staged"), "upload");

    AtomicBuilder::modify()
        .add(
            dir.join("final.bin"),
            SourceItems::File(dir.join("staged")),
            false,
        )
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("final.bin")), "upload");
    assert_eq!(read(&dir.join("staged")), "upload");
    assert_eq!(dir.entries(), ["final.bin", "staged"]);
}

#[test]
fn a_file_source_in_a_create_batch_never_overwrites() {
    let dir = TempDir::new();
    write(&dir.join("staged"), "upload");
    write(&dir.join("final.bin"), "mine");

    let outcome = AtomicBuilder::create()
        .add(
            dir.join("final.bin"),
            SourceItems::File(dir.join("staged")),
            false,
        )
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("final.bin")), "mine");
    assert_eq!(read(&dir.join("staged")), "upload");
    assert_eq!(dir.entries(), ["final.bin", "staged"]);
}

#[cfg(unix)]
#[test]
fn a_private_file_is_readable_by_its_owner_only() {
    let dir = TempDir::new();
    AtomicBuilder::create()
        .add(dir.join(".env"), bytes("SECRET_KEY=x"), true)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(mode(&dir.join(".env")), 0o600);
    assert_eq!(dir.entries(), [".env"]);
}

// No parent to create, and the folder to sync is the current one.
#[test]
fn a_file_without_a_parent_folder_is_written_in_the_current_one() {
    struct Cleanup(String);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            for suffix in ["", ".runique-tmp", ".runique-bak"] {
                let _ = fs::remove_file(format!("{}{suffix}", self.0));
            }
        }
    }
    let name = Cleanup(format!("rq_atomic_bare_{}.txt", uuid::Uuid::new_v4()));

    AtomicBuilder::create()
        .add(PathBuf::from(&name.0), bytes("bare"), false)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(Path::new(&name.0)), "bare");
    assert!(!Path::new(&format!("{}.runique-tmp", name.0)).exists());
}
