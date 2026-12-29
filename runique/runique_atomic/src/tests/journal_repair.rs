//! The journal: written, removed, and read back after a cut.
use std::{fs, io};

use super::{
    TempDir, cut_journal,
    laid_out_files::{PATH, bytes, item, lay_out, read, write},
};
use crate::{batch::batch_items::AtomicBuilder, journal::recover_from};

#[test]
fn a_batch_with_a_journal_leaves_none_once_it_is_done() {
    let dir = TempDir::new();
    write(&dir.join("old.txt"), "before");

    AtomicBuilder::modify()
        .journal(dir.path())
        .add(dir.join("old.txt"), bytes("after"), false)
        .unwrap()
        .add(dir.join("sub/new.txt"), bytes("new"), false)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("old.txt")), "after");
    assert_eq!(dir.entries(), ["old.txt", "sub", "sub/new.txt"]);
    assert!(!recover_from(dir.path()).unwrap());
}

// The journal's folder does not exist yet: it is created with the batch, and
// goes with it when the batch is undone. (A path that climbs with `..` is
// refused by the journal, once the folders are made.)
#[test]
fn a_batch_with_a_journal_leaves_none_once_it_is_undone() {
    let dir = TempDir::new();

    let outcome = AtomicBuilder::create()
        .journal(dir.join("project"))
        .add(
            dir.join("project/src/main.rs"),
            bytes("fn main() {}"),
            false,
        )
        .unwrap()
        .add(
            dir.join("project/src/../src/main.rs"),
            bytes("fn main() {}"),
            false,
        )
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert!(dir.entries().is_empty());
}

// The folders above the journal's own had to be made too: they are undone
// with the batch while it runs, and a batch that succeeds keeps them.
#[test]
fn a_journal_folder_several_levels_down_is_created_with_its_parents() {
    let dir = TempDir::new();

    AtomicBuilder::create()
        .journal(dir.join("apps/blog/migration"))
        .add(
            dir.join("apps/blog/migration/Cargo.toml"),
            bytes("x"),
            false,
        )
        .unwrap()
        .start()
        .unwrap();
    assert_eq!(
        dir.entries(),
        [
            "apps",
            "apps/blog",
            "apps/blog/migration",
            "apps/blog/migration/Cargo.toml"
        ]
    );

    let outcome = AtomicBuilder::create()
        .journal(dir.join("other/deep/migration"))
        .add(dir.join("other/deep/migration/a.txt"), bytes("a"), false)
        .unwrap()
        .add(
            dir.join("other/deep/migration/sub/../a.txt"),
            bytes("a"),
            false,
        )
        .unwrap()
        .start();
    assert!(outcome.is_err());
    assert!(!dir.join("other").exists());
}

#[test]
fn a_journal_in_a_folder_the_batch_creates_is_removed_from_it() {
    let dir = TempDir::new();

    AtomicBuilder::create()
        .journal(dir.join("project"))
        .add(
            dir.join("project/src/main.rs"),
            bytes("fn main() {}"),
            false,
        )
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(
        dir.entries(),
        ["project", "project/src", "project/src/main.rs"]
    );
}

// A path outside the journal's folder could not be found again from another
// working directory: the batch is refused before it touches anything.
#[test]
fn a_file_outside_the_journal_s_folder_is_refused() {
    let dir = TempDir::new();

    let error = AtomicBuilder::create()
        .journal(dir.join("inner"))
        .add(dir.join("outer.txt"), bytes("x"), false)
        .unwrap()
        .start()
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
    assert!(dir.entries().is_empty());
}

#[test]
fn an_empty_batch_writes_no_journal() {
    let dir = TempDir::new();
    AtomicBuilder::modify().journal(dir.path()).start().unwrap();
    assert!(dir.entries().is_empty());
}

#[test]
fn without_a_journal_there_is_nothing_to_repair() {
    let dir = TempDir::new();
    write(&dir.join(PATH), "mine");

    assert!(!recover_from(dir.path()).unwrap());
    assert!(!recover_from(&dir.join("missing")).unwrap());

    assert_eq!(dir.entries(), [PATH]);
}

// A file that was there before the batch, cut at each moment of its
// replacement: not reached yet, backed up, taken away, replaced.
#[test]
fn a_cut_replacement_gives_the_original_back() {
    for (at_path, backup) in [
        (Some("original"), None),
        (Some("original"), Some("original")),
        (None, Some("original")),
        (Some("new"), Some("original")),
    ] {
        let dir = TempDir::new();
        let cut = item(&dir, bytes("new"));
        lay_out(&cut, at_path, Some("new"), backup);
        cut_journal(dir.path(), false, &[(PATH, true)], &[]);

        assert!(recover_from(dir.path()).unwrap());

        assert_eq!(read(&dir.join(PATH)), "original", "{at_path:?} {backup:?}");
        assert_eq!(dir.entries(), [PATH], "{at_path:?} {backup:?}");
    }
}

// A file that was not there before: whatever the batch left is taken away,
// and the folders it had made with it.
#[test]
fn a_cut_creation_leaves_nothing() {
    for (at_path, temp) in [(None, None), (None, Some("ne")), (Some("new"), Some("new"))] {
        let dir = TempDir::new();
        fs::create_dir_all(dir.join("sub/deep")).unwrap();
        for (name, text) in [
            ("sub/deep/file.txt", at_path),
            ("sub/deep/file.txt.runique-tmp", temp),
        ] {
            if let Some(text) = text {
                write(&dir.join(name), text);
            }
        }
        cut_journal(
            dir.path(),
            false,
            &[("sub/deep/file.txt", false)],
            &["sub", "sub/deep"],
        );

        assert!(recover_from(dir.path()).unwrap());

        assert!(dir.entries().is_empty(), "{at_path:?} {temp:?}");
    }
}

// A creation that met a file of the user's and was cut before it could fail:
// that file was there before, the repair leaves it alone.
#[test]
fn a_file_that_was_there_before_a_cut_creation_is_left_alone() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("mine"), Some("new"), None);
    cut_journal(dir.path(), false, &[(PATH, true)], &[]);

    assert!(recover_from(dir.path()).unwrap());

    assert_eq!(read(&dir.join(PATH)), "mine");
    assert_eq!(dir.entries(), [PATH]);
}

// Every file was in place: the new content stays, only what the cleanup had
// not removed yet goes.
#[test]
fn a_cut_cleanup_is_finished_and_keeps_the_new_content() {
    for (temp, backup) in [
        (Some("new"), Some("original")),
        (Some("new"), None),
        (None, None),
    ] {
        let dir = TempDir::new();
        let cut = item(&dir, bytes("new"));
        lay_out(&cut, Some("new"), temp, backup);
        cut_journal(dir.path(), true, &[(PATH, true)], &[]);

        assert!(recover_from(dir.path()).unwrap());

        assert_eq!(read(&dir.join(PATH)), "new");
        assert_eq!(dir.entries(), [PATH], "{temp:?} {backup:?}");
    }
}

// A directory where the placed file is expected: the repair can't remove it.
// The journal stays, and the repair goes through once the way is clear.
#[test]
fn a_repair_that_fails_keeps_the_journal_for_the_next_start() {
    let dir = TempDir::new();
    fs::create_dir(dir.join(PATH)).unwrap();
    cut_journal(dir.path(), false, &[(PATH, false)], &[]);

    assert!(recover_from(dir.path()).is_err());
    assert!(dir.join(".runique-journal").exists());

    fs::remove_dir(dir.join(PATH)).unwrap();
    assert!(recover_from(dir.path()).unwrap());
    assert!(dir.entries().is_empty());
}

#[test]
fn a_journal_that_cannot_be_read_stops_everything_and_touches_nothing() {
    let dir = TempDir::new();
    write(&dir.join(PATH), "mine");
    write(&dir.join(".runique-journal"), "not a journal");

    let error = recover_from(dir.path()).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains(".runique-journal"), "{error}");
    assert_eq!(read(&dir.join(PATH)), "mine");
    assert_eq!(dir.entries(), [".runique-journal", PATH]);
}

// A project moved since the cut: the journal names its files from its own
// folder, so the repair finds them where the folder now is.
#[test]
fn a_journal_is_repaired_wherever_its_folder_is() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("here")).unwrap();
    write(&dir.join("here/file.txt"), "new");
    write(&dir.join("here/file.txt.runique-tmp"), "new");
    write(&dir.join("here/file.txt.runique-bak"), "original");
    cut_journal(&dir.join("here"), false, &[(PATH, true)], &[]);

    fs::rename(dir.join("here"), dir.join("there")).unwrap();
    assert!(recover_from(&dir.join("there")).unwrap());

    assert_eq!(read(&dir.join("there/file.txt")), "original");
    assert_eq!(dir.entries(), ["there", "there/file.txt"]);
}
