use std::fs;

use super::*;
use crate::{test_support::test_dir, translation::tf};

fn invalid(raw: &str) -> String {
    tf(
        runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
        &[raw],
    )
}

#[test]
fn a_relative_folder_is_kept_without_its_trailing_slash() {
    assert_eq!(checked_upload_relative(""), Ok(String::new()));
    assert_eq!(checked_upload_relative("avatars"), Ok("avatars".into()));
    assert_eq!(checked_upload_relative("a/b"), Ok("a/b".into()));
    assert_eq!(checked_upload_relative("a/b/"), Ok("a/b".into()));
    assert_eq!(checked_upload_relative("a/b.c"), Ok("a/b.c".into()));
    assert_eq!(checked_upload_relative("a/.hidden"), Ok("a/.hidden".into()));
}

#[test]
fn a_backslash_or_a_colon_is_refused_alone() {
    for raw in ["a\\b", "\\", "media:x", "x:y", ":", "C:\\outside", "a/b:c"] {
        assert_eq!(checked_upload_relative(raw), Err(invalid(raw)), "{raw:?}");
    }
}

#[test]
fn an_empty_or_dot_segment_is_refused() {
    for raw in [
        ".", "..", "/", "//", "/abs", "../x", "a/../b", "a/./b", "a//b", "a/b//", "a/..", "./a",
        "a/b/./",
    ] {
        assert_eq!(checked_upload_relative(raw), Err(invalid(raw)), "{raw:?}");
    }
}

fn root() -> PathBuf {
    fs::canonicalize(test_dir("safe_dir")).unwrap()
}

#[tokio::test]
async fn a_missing_folder_is_created_and_an_existing_one_is_kept() {
    let root = root();
    let target = root.join("docs").join("2026");
    assert_eq!(
        ensure_safe_upload_dir(&root, &target).await,
        Ok(target.clone())
    );
    assert!(target.is_dir(), "created, parents included");
    fs::write(target.join("keep.txt"), b"x").unwrap();
    assert_eq!(
        ensure_safe_upload_dir(&root, &target).await,
        Ok(target.clone())
    );
    assert!(
        target.join("keep.txt").exists(),
        "an existing folder is left alone"
    );
    assert_eq!(ensure_safe_upload_dir(&root, &root).await, Ok(root.clone()));
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn a_file_where_a_folder_should_be_is_refused() {
    let root = root();
    let file = root.join("docs");
    fs::write(&file, b"not a folder").unwrap();
    let expected = tf(
        runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
        &[file.display()],
    );
    assert_eq!(
        ensure_safe_upload_dir(&root, &file).await,
        Err(expected.clone())
    );
    assert_eq!(
        ensure_safe_upload_dir(&root, &file.join("sub")).await,
        Err(expected),
        "a folder below a file"
    );
    assert_eq!(fs::read(&file).unwrap(), b"not a folder", "left as it was");
    assert!(!file.join("sub").exists());
    let _ = fs::remove_dir_all(&root);
}

#[cfg(unix)]
#[tokio::test]
async fn a_link_where_a_folder_should_be_is_refused_inside_or_outside_the_root() {
    use std::os::unix::fs::symlink;

    let root = root();
    let outside = test_dir("safe_dir_outside");
    let inside = root.join("real");
    fs::create_dir_all(&inside).unwrap();
    for (name, target) in [("out", &outside), ("in", &inside)] {
        let link = root.join(name);
        symlink(target, &link).unwrap();
        assert_eq!(
            ensure_safe_upload_dir(&root, &link).await,
            Err(tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
                &[link.display()],
            )),
            "{name}"
        );
    }
    assert!(
        fs::read_dir(&outside).unwrap().next().is_none(),
        "nothing written through the link"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&outside);
}

#[tokio::test]
async fn a_destination_outside_the_root_or_climbing_out_of_it_is_refused() {
    let root = root();
    let elsewhere = test_dir("safe_dir_elsewhere");
    assert_eq!(
        ensure_safe_upload_dir(&root, &elsewhere).await,
        Err(tf(
            runique_i18n::keys::framework::forms::error::UPLOAD_ESCAPES_ROOT,
            &[elsewhere.display()],
        ))
    );
    let climbing = root.join("..");
    // On Windows `root` is a verbatim `\\?\` path, whose `join` resolves
    // `..` itself: the function is handed the parent, outside the root.
    #[cfg(windows)]
    let refusal = runique_i18n::keys::framework::forms::error::UPLOAD_ESCAPES_ROOT;
    #[cfg(not(windows))]
    let refusal = runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID;
    assert_eq!(
        ensure_safe_upload_dir(&root, &climbing).await,
        Err(tf(refusal, &[climbing.display()]))
    );
    assert!(
        fs::read_dir(&root).unwrap().next().is_none(),
        "nothing created"
    );
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&elsewhere);
}
