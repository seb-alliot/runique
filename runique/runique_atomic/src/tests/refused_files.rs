//! The files a batch refuses to take, and those a repair refuses to touch.
use std::{fs, io, path::PathBuf};

use super::{
    TempDir, cut_journal,
    laid_out_files::{BACKUP, PATH, TEMP, already_exists, bytes, item, lay_out, read, write},
};
use crate::{
    batch::batch_items::{ActionAtomic, AtomicBuilder},
    journal::recover_from,
    step::waiting,
};

// The names the batch works under: a file of the batch carrying one would be
// taken for the temp file or the backup of another, and removed with it.
#[test]
fn a_file_under_a_name_the_batch_keeps_for_itself_is_refused() {
    let dir = TempDir::new();
    for name in [
        "a.txt.runique-tmp",
        "a.txt.runique-bak",
        ".runique-journal",
        ".runique-journal.runique-tmp",
        "sub/b.runique-bak",
    ] {
        let outcome = AtomicBuilder::modify().add(dir.join(name), bytes("x"), false);
        assert!(
            matches!(outcome, Err(error) if error.kind() == io::ErrorKind::InvalidInput),
            "{name}"
        );
    }
    assert!(dir.entries().is_empty());
}

#[test]
fn a_path_that_names_no_file_is_refused() {
    let dir = TempDir::new();
    for path in [PathBuf::new(), PathBuf::from("/"), dir.join("..")] {
        let outcome = AtomicBuilder::create().add(path.clone(), bytes("x"), false);
        assert!(
            matches!(outcome, Err(error) if error.kind() == io::ErrorKind::InvalidInput),
            "{path:?}"
        );
    }
}

// Close to a kept name, but not one: these are ordinary files.
#[test]
fn a_name_that_only_looks_like_a_kept_one_is_an_ordinary_file() {
    let dir = TempDir::new();
    let names = [
        "runique-tmp",
        "a.runique-tmp.txt",
        "a.runique-bakery",
        "runique-journal",
    ];
    let mut batch = AtomicBuilder::create();
    for name in names {
        batch = batch.add(dir.join(name), bytes(name), false).unwrap();
    }

    batch.start().unwrap();

    for name in names {
        assert_eq!(read(&dir.join(name)), name);
    }
}

// Nothing was there before the batch, and what is there now is not what the
// batch was placing: someone put a file there since the cut. The repair stops
// and touches nothing; once that file is out of the way, it goes through.
#[test]
fn a_file_the_batch_did_not_place_stops_the_repair() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("theirs"), Some("new"), None);
    cut_journal(dir.path(), false, &[(PATH, false)], &[]);
    let before = dir.entries();

    let error = recover_from(dir.path()).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains(PATH), "{error}");
    assert_eq!(read(&dir.join(PATH)), "theirs");
    assert_eq!(dir.entries(), before);

    fs::rename(dir.join(PATH), dir.join("theirs.txt")).unwrap();
    assert!(recover_from(dir.path()).unwrap());
    assert_eq!(dir.entries(), ["theirs.txt"]);
}

// The file is neither the new content nor what its backup holds: it was edited
// since the cut. Putting the backup back would lose the edit, dropping the
// backup would lose the original: the repair stops and touches nothing.
#[test]
fn a_file_edited_since_the_cut_stops_the_repair() {
    let dir = TempDir::new();
    write(&dir.join("first.txt"), "new first");
    write(&dir.join("first.txt.runique-tmp"), "new first");
    write(&dir.join("first.txt.runique-bak"), "original first");
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("edited by hand"), Some("new"), Some("original"));
    cut_journal(dir.path(), false, &[("first.txt", true), (PATH, true)], &[]);
    let before = dir.entries();

    let error = recover_from(dir.path()).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains(PATH), "{error}");
    assert_eq!(read(&dir.join(PATH)), "edited by hand");
    assert_eq!(read(&dir.join(BACKUP)), "original");
    assert_eq!(
        read(&dir.join("first.txt")),
        "new first",
        "not even the first"
    );
    assert_eq!(dir.entries(), before);
}

// A journal is a file on the disk like any other: one naming a path that
// climbs out of its folder, an absolute one, or one of the batch's own names
// is refused whole, and nothing it names is touched.
#[test]
fn a_journal_naming_a_path_outside_its_folder_is_refused() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("project")).unwrap();
    write(&dir.join("victim.txt"), "theirs");
    write(&dir.join("victim.txt.runique-tmp"), "theirs");
    let absolute = dir.join("victim.txt");
    // The files a journal names, then the folders.
    type Named<'a> = (&'a [(&'a str, bool)], &'a [&'a str]);
    let cases: [Named; 5] = [
        (&[("../victim.txt", false)], &[]),
        (&[(absolute.to_str().unwrap(), false)], &[]),
        (&[("file.txt.runique-bak", false)], &[]),
        (&[("sub/../../victim.txt", false)], &[]),
        (&[("file.txt", false)], &[".."]),
    ];
    for (files, dirs) in cases {
        cut_journal(&dir.join("project"), false, files, dirs);

        let error = recover_from(&dir.join("project")).unwrap_err();

        assert_eq!(
            error.kind(),
            io::ErrorKind::InvalidData,
            "{files:?} {dirs:?}"
        );
        assert_eq!(read(&dir.join("victim.txt")), "theirs", "{files:?}");
        assert!(dir.join("victim.txt.runique-tmp").exists(), "{files:?}");
        assert!(dir.join("project").is_dir(), "{files:?} {dirs:?}");
    }
}

// A folder of the project was replaced by a symlink to somewhere else: the
// file the journal names is no longer in the project, and is left alone.
#[cfg(unix)]
#[test]
fn a_symlinked_folder_does_not_lead_a_repair_out_of_the_project() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("project")).unwrap();
    fs::create_dir(dir.join("outside")).unwrap();
    write(&dir.join("outside/file.txt"), "theirs");
    write(&dir.join("outside/file.txt.runique-tmp"), "theirs");
    std::os::unix::fs::symlink(dir.join("outside"), dir.join("project/src")).unwrap();
    cut_journal(&dir.join("project"), false, &[("src/file.txt", false)], &[]);

    let error = recover_from(&dir.join("project")).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(read(&dir.join("outside/file.txt")), "theirs");
    assert!(dir.join("outside/file.txt.runique-tmp").exists());
}

// The batch itself, while it runs, only ever removes what it created: a file
// that was there, a folder that was there, a folder it made but someone else
// filled.
#[test]
fn a_batch_undone_removes_only_what_it_created() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("kept")).unwrap();
    write(&dir.join("kept/theirs.txt"), "theirs");
    write(&dir.join("taken.txt"), "mine");

    let outcome = AtomicBuilder::create()
        .journal(dir.path())
        .add(dir.join("kept/new.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("made/deep/new.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("taken.txt"), bytes("theirs"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("kept/theirs.txt")), "theirs");
    assert_eq!(read(&dir.join("taken.txt")), "mine");
    assert_eq!(dir.entries(), ["kept", "kept/theirs.txt", "taken.txt"]);
}

// A temp file is the batch's own name: one that is already there when the
// batch starts was not made by it, and is neither written over nor removed.
#[test]
fn waiting_refuses_to_start_over_a_leftover_temp_file() {
    for action in [ActionAtomic::Create, ActionAtomic::Modify] {
        let dir = TempDir::new();
        let item = item(&dir, bytes("new"));
        lay_out(&item, None, Some("theirs"), None);

        assert!(already_exists(waiting::run(&action, &item)));
        assert_eq!(read(&item.temp_path), "theirs");
        assert_eq!(dir.entries(), [TEMP]);
    }
}

// Someone made `x.runique-tmp` by hand, with no batch in progress: the batch
// on `x` is refused, and names the file that is in the way.
#[test]
fn a_temp_file_made_by_hand_is_never_removed() {
    let dir = TempDir::new();
    write(&dir.join("notes.txt"), "notes");
    write(&dir.join("notes.txt.runique-tmp"), "a file of the user's");

    let error = AtomicBuilder::modify()
        .add(dir.join("other.txt"), bytes("other"), false)
        .unwrap()
        .add(dir.join("notes.txt"), bytes("new notes"), false)
        .unwrap()
        .start()
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert!(
        error.to_string().contains("notes.txt.runique-tmp"),
        "{error}"
    );
    assert_eq!(read(&dir.join("notes.txt")), "notes");
    assert_eq!(
        read(&dir.join("notes.txt.runique-tmp")),
        "a file of the user's"
    );
    assert_eq!(dir.entries(), ["notes.txt", "notes.txt.runique-tmp"]);
}

// A file that was there before the batch is gone, and no backup holds it:
// not a state a cut leaves. Nothing is touched.
#[test]
fn an_original_that_is_gone_without_a_backup_stops_the_repair() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, None, Some("new"), None);
    cut_journal(dir.path(), false, &[(PATH, true)], &[]);
    let before = dir.entries();

    let error = recover_from(dir.path()).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert_eq!(dir.entries(), before);
}

// A backup next to a file that did not exist before the batch: no batch makes
// one. Removing it could lose something, so the repair stops.
#[test]
fn a_backup_of_a_file_that_was_not_there_stops_the_repair() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("new"), Some("new"), Some("whose?"));
    cut_journal(dir.path(), false, &[(PATH, false)], &[]);
    let before = dir.entries();

    assert!(recover_from(dir.path()).is_err());

    assert_eq!(read(&dir.join(BACKUP)), "whose?");
    assert_eq!(dir.entries(), before);
}

// A file was added in a folder the batch had created: that folder could not
// be taken away with the rest. The repair stops before it removes anything.
#[test]
fn a_file_added_in_a_folder_the_batch_created_stops_the_repair() {
    let dir = TempDir::new();
    fs::create_dir_all(dir.join("made/deep")).unwrap();
    write(&dir.join("made/deep/file.txt"), "new");
    write(&dir.join("made/deep/file.txt.runique-tmp"), "new");
    write(&dir.join("made/notes.md"), "a file of the user's");
    cut_journal(
        dir.path(),
        false,
        &[("made/deep/file.txt", false)],
        &["made", "made/deep"],
    );
    let before = dir.entries();

    let error = recover_from(dir.path()).unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::InvalidData);
    assert!(error.to_string().contains("notes.md"), "{error}");
    assert_eq!(dir.entries(), before);

    fs::rename(dir.join("made/notes.md"), dir.join("notes.md")).unwrap();
    assert!(recover_from(dir.path()).unwrap());
    assert_eq!(dir.entries(), ["notes.md"]);
}

// Two files don't match: both are named, one per line, for the command to show.
#[test]
fn every_file_that_does_not_match_is_listed() {
    let dir = TempDir::new();
    for name in ["a.txt", "b.txt"] {
        write(&dir.join(name), "edited by hand");
        write(&dir.join(&format!("{name}.runique-tmp")), "new");
        write(&dir.join(&format!("{name}.runique-bak")), "original");
    }
    write(&dir.join("c.txt"), "new");
    write(&dir.join("c.txt.runique-tmp"), "new");
    write(&dir.join("c.txt.runique-bak"), "original");
    cut_journal(
        dir.path(),
        false,
        &[("a.txt", true), ("b.txt", true), ("c.txt", true)],
        &[],
    );

    let message = recover_from(dir.path()).unwrap_err().to_string();

    assert_eq!(message.lines().count(), 2, "{message}");
    assert!(
        message.contains("a.txt") && message.contains("b.txt"),
        "{message}"
    );
    assert!(!message.contains("c.txt"), "{message}");
    assert_eq!(read(&dir.join("c.txt")), "new", "nothing was touched");
}

// A file the journal does not know, next to the batch's: not in a folder the
// batch created, it is no business of the repair.
#[test]
fn a_file_the_journal_does_not_know_is_left_where_it_is() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("new"), Some("new"), Some("original"));
    write(&dir.join("by_hand.rs"), "// the developer's");
    cut_journal(dir.path(), false, &[(PATH, true)], &[]);

    assert!(recover_from(dir.path()).unwrap());

    assert_eq!(read(&dir.join(PATH)), "original");
    assert_eq!(read(&dir.join("by_hand.rs")), "// the developer's");
    assert_eq!(dir.entries(), ["by_hand.rs", PATH]);
}

// What a command that only reads the folder asks: is a batch waiting here?
#[test]
fn a_folder_is_interrupted_while_its_journal_is_there() {
    let dir = TempDir::new();
    assert!(!crate::interrupted(dir.path()));
    assert!(!crate::interrupted(&dir.join("missing")));

    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("new"), Some("new"), Some("original"));
    cut_journal(dir.path(), false, &[(PATH, true)], &[]);
    assert!(crate::interrupted(dir.path()));

    assert!(recover_from(dir.path()).unwrap());
    assert!(!crate::interrupted(dir.path()));
}
