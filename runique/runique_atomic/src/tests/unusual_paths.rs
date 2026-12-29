//! Links, read-only files, folders in the way, two spellings of one path.
use std::{fs, io};

#[cfg(unix)]
use super::laid_out_files::mode;
use super::{
    TempDir,
    laid_out_files::{BACKUP, PATH, TEMP, already_exists, bytes, read, write},
};
use crate::batch::batch_items::AtomicBuilder;

// `sub/../a.txt` is `a.txt` again: the second entry sees the first one's file
// as its original. Undone in the order of insertion, that content would be put
// back as if it had been there before the batch.
#[cfg(unix)]
#[test]
fn two_spellings_of_one_path_in_a_modify_batch_are_undone_to_nothing() {
    let dir = TempDir::new();
    fs::create_dir(dir.join("sub")).unwrap();
    fs::create_dir(dir.join("blocked")).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join("a.txt"), bytes("first"), false)
        .unwrap()
        .add(dir.join("sub/../a.txt"), bytes("second"), false)
        .unwrap()
        .add(dir.join("blocked"), bytes("new"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert_eq!(dir.entries(), ["blocked", "sub"]);
}

#[cfg(unix)]
#[test]
fn a_symlink_at_the_path_is_replaced_and_its_target_left_alone() {
    let dir = TempDir::new();
    write(&dir.join("target.txt"), "target");
    std::os::unix::fs::symlink(dir.join("target.txt"), dir.join("link.txt")).unwrap();

    AtomicBuilder::modify()
        .add(dir.join("link.txt"), bytes("new"), false)
        .unwrap()
        .start()
        .unwrap();

    let link = fs::symlink_metadata(dir.join("link.txt")).unwrap();
    assert!(!link.file_type().is_symlink());
    assert_eq!(read(&dir.join("link.txt")), "new");
    assert_eq!(read(&dir.join("target.txt")), "target");
    assert_eq!(dir.entries(), ["link.txt", "target.txt"]);
}

#[cfg(unix)]
#[test]
fn a_symlink_at_the_path_comes_back_after_a_rollback() {
    let dir = TempDir::new();
    write(&dir.join("target.txt"), "target");
    std::os::unix::fs::symlink(dir.join("target.txt"), dir.join("link.txt")).unwrap();
    fs::create_dir(dir.join("blocked")).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join("link.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("blocked"), bytes("new"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    let link = fs::symlink_metadata(dir.join("link.txt")).unwrap();
    assert!(link.file_type().is_symlink());
    assert_eq!(read(&dir.join("link.txt")), "target");
    assert_eq!(read(&dir.join("target.txt")), "target");
    assert_eq!(dir.entries(), ["blocked", "link.txt", "target.txt"]);
}

#[cfg(unix)]
#[test]
fn a_read_only_original_comes_back_read_only() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    write(&dir.join("a.txt"), "before");
    fs::set_permissions(dir.join("a.txt"), fs::Permissions::from_mode(0o444)).unwrap();
    fs::create_dir(dir.join("blocked")).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join("a.txt"), bytes("after"), false)
        .unwrap()
        .add(dir.join("blocked"), bytes("new"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert_eq!(read(&dir.join("a.txt")), "before");
    assert_eq!(mode(&dir.join("a.txt")), 0o444);
    assert_eq!(dir.entries(), ["a.txt", "blocked"]);
}

#[cfg(unix)]
#[test]
fn a_private_file_replacing_an_ordinary_one_ends_up_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    write(&dir.join(".env"), "old");
    fs::set_permissions(dir.join(".env"), fs::Permissions::from_mode(0o644)).unwrap();

    AtomicBuilder::modify()
        .add(dir.join(".env"), bytes("new"), true)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join(".env")), "new");
    assert_eq!(mode(&dir.join(".env")), 0o600);
    assert_eq!(dir.entries(), [".env"]);
}

// A file sits where a directory is needed: the directories made for the other
// files of the batch are taken away again.
#[test]
fn a_batch_that_cannot_create_its_directories_changes_nothing() {
    let dir = TempDir::new();
    write(&dir.join("blocker"), "a file");

    let outcome = AtomicBuilder::create()
        .add(dir.join("made/a.txt"), bytes("a"), false)
        .unwrap()
        .add(dir.join("blocker/sub/b.txt"), bytes("b"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert_eq!(read(&dir.join("blocker")), "a file");
    assert_eq!(dir.entries(), ["blocker"]);
}

#[test]
fn a_directory_squatting_the_temp_path_stops_the_batch() {
    let dir = TempDir::new();
    write(&dir.join(PATH), "mine");
    fs::create_dir(dir.join(TEMP)).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join(PATH), bytes("new"), false)
        .unwrap()
        .start();

    assert!(outcome.is_err());
    assert_eq!(read(&dir.join(PATH)), "mine");
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

#[test]
fn a_directory_squatting_the_backup_path_stops_the_batch() {
    let dir = TempDir::new();
    write(&dir.join(PATH), "mine");
    fs::create_dir(dir.join(BACKUP)).unwrap();

    let outcome = AtomicBuilder::modify()
        .add(dir.join(PATH), bytes("new"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join(PATH)), "mine");
    assert_eq!(dir.entries(), [PATH, BACKUP]);
}

#[test]
fn a_create_batch_run_twice_refuses_the_second_time() {
    let dir = TempDir::new();
    let batch = |text| {
        AtomicBuilder::create()
            .add(dir.join("a.txt"), bytes(text), false)
            .unwrap()
            .start()
    };

    batch("first").unwrap();
    assert!(already_exists(batch("second")));

    assert_eq!(read(&dir.join("a.txt")), "first");
    assert_eq!(dir.entries(), ["a.txt"]);
}

#[test]
fn a_modify_batch_can_run_again_and_again() {
    let dir = TempDir::new();
    for text in ["one", "two", "three"] {
        AtomicBuilder::modify()
            .add(dir.join("a.txt"), bytes(text), false)
            .unwrap()
            .start()
            .unwrap();
        assert_eq!(read(&dir.join("a.txt")), text);
        assert_eq!(dir.entries(), ["a.txt"]);
    }
}

#[test]
fn an_empty_file_under_an_odd_name_is_written_as_it_is() {
    let dir = TempDir::new();
    AtomicBuilder::create()
        .add(dir.join("dossier été/fichier à moi.txt"), bytes(""), false)
        .unwrap()
        .start()
        .unwrap();

    assert_eq!(read(&dir.join("dossier été/fichier à moi.txt")), "");
    assert_eq!(
        dir.entries(),
        ["dossier été", "dossier été/fichier à moi.txt"]
    );
}

#[test]
fn a_large_create_batch_failing_on_its_last_file_leaves_nothing() {
    let dir = TempDir::new();
    write(&dir.join("taken.txt"), "mine");
    let mut batch = AtomicBuilder::create();
    for index in 0..30 {
        let name = format!("d{index}/sub/f{index}.txt");
        batch = batch.add(dir.join(&name), bytes("x"), false).unwrap();
    }

    let outcome = batch
        .add(dir.join("taken.txt"), bytes("theirs"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join("taken.txt")), "mine");
    assert_eq!(dir.entries(), ["taken.txt"]);
}

#[test]
fn a_failure_names_the_file_it_happened_on() {
    let dir = TempDir::new();
    write(&dir.join("taken.txt"), "mine");

    let error = AtomicBuilder::create()
        .add(dir.join("new.txt"), bytes("new"), false)
        .unwrap()
        .add(dir.join("taken.txt"), bytes("theirs"), false)
        .unwrap()
        .start()
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    let message = error.to_string();
    assert!(message.contains("taken.txt"), "{message}");
    assert!(!message.contains("new.txt"), "{message}");
}
