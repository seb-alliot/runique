//! What a power cut leaves on the disk, and the batch that comes next.
use std::{fs, io};

use super::{
    TempDir,
    laid_out_files::{BACKUP, PATH, TEMP, already_exists, bytes, item, lay_out, read, write},
};
use crate::batch::batch_items::{AtomicBuilder, SourceItems};

// A cut can't be triggered from a test, but what it leaves on disk can be laid
// out by hand: each test starts from such a state and runs a batch again.

const MB: usize = 1024 * 1024;

// 10 MB of a 20 MB temp file were written when the power went. `path` was not
// reached yet. Without a journal the batch can't tell that file is its own:
// the next one is refused, and nothing is removed.
#[test]
fn after_a_cut_in_a_half_written_temp_file_the_next_batch_is_refused() {
    for creating in [true, false] {
        let dir = TempDir::new();
        let content = vec![7u8; 20 * MB];
        fs::write(dir.join(TEMP), &content[..10 * MB]).unwrap();
        if !creating {
            write(&dir.join(PATH), "original");
        }
        let before = dir.entries();

        let batch = if creating {
            AtomicBuilder::create()
        } else {
            AtomicBuilder::modify()
        };
        let error = batch
            .add(dir.join(PATH), SourceItems::Bytes(content.clone()), false)
            .unwrap()
            .start()
            .unwrap_err();

        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert!(error.to_string().contains(TEMP), "{error}");
        assert_eq!(fs::read(dir.join(TEMP)).unwrap().len(), 10 * MB);
        assert_eq!(dir.entries(), before);
    }
}

// The cut came while the temp file was being written: the file itself was
// never touched, whatever the size.
#[test]
fn after_a_cut_in_a_half_written_temp_file_the_original_is_whole() {
    let dir = TempDir::new();
    let original = vec![1u8; 20 * MB];
    fs::write(dir.join(PATH), &original).unwrap();
    fs::write(dir.join(TEMP), vec![2u8; 10 * MB]).unwrap();

    assert!(fs::read(dir.join(PATH)).unwrap() == original);
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

// Three files to create, the cut after the first was placed: the first is on
// disk with its temp file, the second has its temp file only. Without a
// journal a creation is not resumed: the next batch is refused and leaves all
// of it as it found it.
#[test]
fn after_a_cut_between_two_placements_a_creation_is_not_resumed() {
    let dir = TempDir::new();
    write(&dir.join("a.bin"), "a");
    fs::hard_link(dir.join("a.bin"), dir.join("a.bin.runique-tmp")).unwrap();
    write(&dir.join("b.bin.runique-tmp"), "b");

    let error = AtomicBuilder::create()
        .add(dir.join("a.bin"), bytes("a"), false)
        .unwrap()
        .add(dir.join("b.bin"), bytes("b"), false)
        .unwrap()
        .add(dir.join("c.bin"), bytes("c"), false)
        .unwrap()
        .start()
        .unwrap_err();

    assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
    assert!(error.to_string().contains("a.bin"), "{error}");
    assert_eq!(read(&dir.join("a.bin")), "a");
    assert_eq!(
        dir.entries(),
        ["a.bin", "a.bin.runique-tmp", "b.bin.runique-tmp"]
    );
}

// A replacement cut at each of its three moments: the backup just made, the
// original taken away, the new content placed. Each time a backup is left, and
// each time the next batch is refused without touching anything.
#[test]
fn after_a_cut_in_a_replacement_the_next_batch_is_refused() {
    for at_path in [Some("original"), None, Some("new")] {
        let dir = TempDir::new();
        let cut = item(&dir, bytes("new"));
        lay_out(&cut, at_path, Some("new"), Some("original"));
        let before = dir.entries();

        let outcome = AtomicBuilder::modify()
            .add(dir.join(PATH), bytes("newer"), false)
            .unwrap()
            .start();

        assert!(already_exists(outcome), "{at_path:?}");
        assert_eq!(read(&dir.join(BACKUP)), "original", "{at_path:?}");
        assert_eq!(read(&dir.join(TEMP)), "new", "{at_path:?}");
        assert_eq!(dir.join(PATH).exists(), at_path.is_some());
        if let Some(text) = at_path {
            assert_eq!(read(&dir.join(PATH)), text);
        }
        assert_eq!(dir.entries(), before, "{at_path:?}");
    }
}

// The worst moment: the original is in the backup and nothing is at `path`.
// Nothing is lost: put back by hand, and the temp file cleared, the file is
// whole and the batch goes through.
#[test]
fn after_a_cut_the_original_can_be_put_back_from_the_backup_by_hand() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, None, Some("new"), Some("original"));

    fs::rename(dir.join(BACKUP), dir.join(PATH)).unwrap();
    fs::remove_file(dir.join(TEMP)).unwrap();
    assert_eq!(read(&dir.join(PATH)), "original");

    AtomicBuilder::modify()
        .add(dir.join(PATH), bytes("newer"), false)
        .unwrap()
        .start()
        .unwrap();
    assert_eq!(read(&dir.join(PATH)), "newer");
    assert_eq!(dir.entries(), [PATH]);
}

// The cut came during the final cleanup: the backup is gone, a temp file is
// left. Without a journal, that temp file stops the next batch too.
#[test]
fn after_a_cut_in_the_cleanup_the_leftover_temp_file_stops_the_next_batch() {
    let dir = TempDir::new();
    let cut = item(&dir, bytes("new"));
    lay_out(&cut, Some("new"), Some("new"), None);

    let outcome = AtomicBuilder::modify()
        .add(dir.join(PATH), bytes("newer"), false)
        .unwrap()
        .start();

    assert!(already_exists(outcome));
    assert_eq!(read(&dir.join(PATH)), "new");
    assert_eq!(dir.entries(), [PATH, TEMP]);
}

// On a disk without hard links the file is copied, and a cut can leave half of
// it at `path`: 10 MB of 20. A creation refuses to touch it; a modification
// takes it for the original and replaces it with the whole file.
#[test]
fn after_a_cut_in_a_copy_the_half_written_file_is_never_taken_for_a_whole_one() {
    let content = vec![9u8; 20 * MB];

    let dir = TempDir::new();
    fs::write(dir.join(PATH), &content[..10 * MB]).unwrap();
    let outcome = AtomicBuilder::create()
        .add(dir.join(PATH), SourceItems::Bytes(content.clone()), false)
        .unwrap()
        .start();
    assert!(already_exists(outcome));
    assert_eq!(fs::read(dir.join(PATH)).unwrap().len(), 10 * MB);
    assert_eq!(dir.entries(), [PATH]);

    AtomicBuilder::modify()
        .add(dir.join(PATH), SourceItems::Bytes(content.clone()), false)
        .unwrap()
        .start()
        .unwrap();
    assert!(fs::read(dir.join(PATH)).unwrap() == content);
    assert_eq!(dir.entries(), [PATH]);
}
