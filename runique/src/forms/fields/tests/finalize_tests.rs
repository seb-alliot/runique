use crate::config::StaticConfig;
use std::fs;

use super::*;
use std::path::Path;

use crate::{
    config::static_files::TestMedia,
    forms::{fields::MediaField, traits::form_field::FormField},
    test_support::test_dir,
};

/// `finalize` prepares the relative path, while publication is a separate
/// step that can be rolled back if the database write fails.
#[tokio::test]
async fn finalize_prepares_but_does_not_publish_staged_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = test_dir("media");
    // Where `parse_multipart` stages an upload.
    let staging = media.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    let staged = staging.join("photo.png");
    fs::write(&staged, b"data").unwrap();

    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }

    let mut f = FileField::any("doc");
    f.base.value = staged.to_string_lossy().to_string();

    f.finalize().await.expect("finalize should succeed");

    assert_eq!(f.base.value, "photo.png", "valeur normalisée en relatif");
    assert!(staged.exists(), "finalize leaves the file staged");
    assert!(!media.join("photo.png").exists(), "not yet published");

    f.publish_uploads()
        .await
        .expect("publication should succeed");
    assert!(
        media.join("photo.png").exists(),
        "published under media_root"
    );
    assert!(!staged.exists(), "staged link removed after publication");

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&media);
}

/// A publication that fails (here a file where the folder should be) tells
/// the visitor a plain sentence: no server path, no OS error.
#[tokio::test]
async fn a_failed_publication_shows_no_server_detail() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = test_dir("media");
    let staging = media.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    let staged = staging.join("photo.png");
    fs::write(&staged, b"data").unwrap();
    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }
    fs::write(media.join("avatar"), b"not a folder").unwrap();
    let mut f = FileField::any("avatar").upload_to_env();
    f.base.value = staged.to_string_lossy().to_string();
    let error = match f.finalize().await {
        Err(error) => error,
        Ok(()) => f.publish_uploads().await.unwrap_err(),
    };
    assert_eq!(
        error,
        crate::translation::t(runique_i18n::keys::framework::forms::error::UPLOAD_FAILED)
    );
    assert!(!error.contains(media.to_str().unwrap()), "{error}");

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&media);
}

/// Stages `photo.png`, prepares and publishes it, then returns its stored
/// value and media root.
async fn finalize_staged(mut field: FileField) -> (String, std::path::PathBuf) {
    let media = test_dir("media");
    let staging = media.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    let staged = staging.join("photo.png");
    fs::write(&staged, b"data").unwrap();
    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }
    field.base.value = staged.to_string_lossy().to_string();
    field.finalize().await.expect("finalize should succeed");
    field
        .publish_uploads()
        .await
        .expect("publication should succeed");
    field.complete_uploads().await;
    crate::config::static_files::restore_media_root();
    (field.base.value, media)
}

/// `upload_to_env` is a subdirectory named after the field, under
/// MEDIA_ROOT, not MEDIA_ROOT nested into itself, which would also put
/// the server's absolute path into the stored value and the public URL.
#[tokio::test]
async fn upload_to_env_commits_under_a_folder_named_after_the_field() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let (stored, media) = finalize_staged(FileField::any("avatar").upload_to_env()).await;
    assert_eq!(stored, "avatar/photo.png");
    assert!(media.join("avatar/photo.png").exists());
    let _ = fs::remove_dir_all(&media);
}

/// `upload_to(&StaticConfig)` is the root of MEDIA_ROOT.
#[tokio::test]
async fn upload_to_static_config_commits_at_the_media_root() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let config = StaticConfig::from_env();
    let (stored, media) = finalize_staged(FileField::any("doc").upload_to(&config)).await;
    assert_eq!(stored, "photo.png");
    assert!(media.join("photo.png").exists());
    let _ = fs::remove_dir_all(&media);
}

/// A path the client sent as text is never taken for an upload: `fill`
/// ignores it, and neither `validate` nor `finalize` touch that file.
#[tokio::test]
async fn a_path_that_is_not_an_upload_is_never_touched() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = test_dir("media3");
    let outside = test_dir("outside");
    let victim = outside.join("app.db");
    fs::write(&victim, b"server file").unwrap();
    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }
    let path = victim.to_string_lossy().to_string();

    let mut submitted = MediaField::image("avatar");
    submitted.set_submitted_value(&path);
    assert_eq!(submitted.base.value, "", "ignored when submitted");

    // Set by code instead: rejected by validation, but not deleted.
    let mut by_code = MediaField::image("avatar");
    by_code.set_value(&path);
    assert!(!by_code.validate().await);
    assert!(victim.exists(), "a failed validation must not delete it");

    let mut moved = FileField::any("doc");
    moved.base.value = path.clone();
    assert!(moved.finalize().await.is_err(), "not an upload: refused");
    assert!(victim.exists(), "and not moved into MEDIA_ROOT");

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&media);
    let _ = fs::remove_dir_all(&outside);
}

/// A staged upload is still accepted from the request.
#[tokio::test]
async fn a_staged_upload_is_accepted_when_submitted() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = test_dir("media4");
    let staging = media.join(format!(".staging-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&staging).unwrap();
    let staged = staging.join("doc.pdf");
    fs::write(&staged, b"%PDF").unwrap();
    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }

    let mut f = FileField::document("doc");
    f.set_submitted_value(&staged.to_string_lossy());
    assert_eq!(f.base.value, staged.to_string_lossy());

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&media);
}

/// Current-flow case: file already at the media_root root → finalize
/// normalizes it to a relative path without moving it (idempotent).
#[tokio::test]
async fn finalize_without_upload_to_normalizes_in_place() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = test_dir("media2");
    let in_root = media.join("already.png");
    fs::write(&in_root, b"data").unwrap();

    unsafe {
        std::env::set_var("MEDIA_ROOT", media.to_str().unwrap());
    }

    let mut f = FileField::any("doc");
    f.base.value = in_root.to_string_lossy().to_string();

    f.finalize().await.expect("finalize should succeed");

    assert_eq!(f.base.value, "already.png");
    assert!(in_root.exists());

    crate::config::static_files::restore_media_root();
    let _ = fs::remove_dir_all(&media);
}

#[tokio::test]
async fn rollback_removes_new_file_and_preserves_previous_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc");
    field.set_value("old.png");
    field.set_value(&staged);

    field.finalize().await.unwrap();
    assert!(Path::new(&staged).exists());
    assert!(media.root.join("old.png").exists());
    field.publish_uploads().await.unwrap();
    assert!(media.root.join("new.png").exists());
    assert!(media.root.join("old.png").exists());

    field.rollback_uploads().await;
    assert!(!media.root.join("new.png").exists());
    assert!(media.root.join("old.png").exists());
    assert_eq!(field.base.value, "old.png");
}

#[tokio::test]
async fn a_refused_write_never_moves_the_upload() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc");
    field.set_value("old.png");
    field.set_value(&staged);
    assert_eq!(field.upload.prev_value.as_deref(), Some("old.png"));
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);

    let result = crate::forms::fields::upload::transaction::write_with_uploads(&mut forms, async {
        Err(crate::forms::data::save::WriteError::Failed(
            "simulated write failure".to_string(),
        ))
    })
    .await;

    assert!(result.is_err());
    assert!(!media.root.join("new.png").exists());
    assert!(Path::new(&staged).exists(), "left to the staging cleanup");
    assert!(media.root.join("old.png").exists());
    assert_eq!(forms.fields()["doc"].value(), "old.png");
}

/// Once the write committed, the upload is settled: a rollback asked
/// afterwards (a later failure in the handler) neither removes the moved
/// file nor brings the previous value back.
#[tokio::test]
async fn a_completed_upload_is_no_longer_taken_back() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc");
    field.set_value("old.png");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);
    forms.publish_uploads().await.unwrap();
    forms.complete_uploads().await;
    forms.rollback_uploads().await;

    assert!(media.root.join("new.png").exists(), "settled: kept");
    assert_eq!(forms.fields()["doc"].value(), "new.png");
}

#[tokio::test]
async fn the_upload_moves_after_the_write_and_before_the_commit() {
    use sea_orm::TransactionTrait;
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc");
    field.set_value("old.png");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let new = media.root.join("new.png");

    let result = crate::forms::fields::upload::transaction::write_with_uploads(&mut forms, async {
        let txn = db.begin().await?;
        assert!(!new.exists(), "not moved before the write");
        Ok(txn)
    })
    .await;

    assert!(result.is_ok());
    assert!(new.exists());
    assert!(!Path::new(&staged).exists());
    assert!(
        media.root.join("old.png").exists(),
        "the replaced file stays"
    );
    assert_eq!(forms.fields()["doc"].value(), "new.png");
}

/// The whole of an update's write, as a request does it: the field never
/// held the stored value, the write hands it back with its transaction.
#[tokio::test]
async fn an_updates_write_removes_the_file_a_replacing_field_took_the_place_of() {
    use sea_orm::TransactionTrait;
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;

    for (replaces, old_stays) in [(true, false), (false, true)] {
        let media = TestMedia::new();
        fs::write(media.root.join("old.png"), b"old bytes").unwrap();
        let staged = media.staged("new.png", b"new bytes");
        let mut field = FileField::any("doc");
        if replaces {
            field = field.replace();
        }
        field.set_value(&staged);
        field.finalize().await.unwrap();

        let mut forms = crate::forms::form::Forms::new("");
        forms.field(&field);
        assert_eq!(forms.awaits_replaced_file(), replaces);
        let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();

        let result =
            crate::forms::fields::upload::transaction::write_replacing_uploads(&mut forms, async {
                let txn = db.begin().await?;
                Ok((txn, vec![("doc".to_string(), "old.png".to_string())]))
            })
            .await;

        assert!(result.is_ok());
        assert!(media.root.join("new.png").exists());
        assert_eq!(
            media.root.join("old.png").exists(),
            old_stays,
            "replaces: {replaces}"
        );
    }
}

/// The write fails: the row still points at the old file, which stays.
#[tokio::test]
async fn a_failed_update_keeps_the_file_a_replacing_field_would_have_removed() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc").replace();
    field.set_value(&staged);
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);

    let result =
        crate::forms::fields::upload::transaction::write_replacing_uploads(&mut forms, async {
            Err(crate::forms::data::save::WriteError::Failed(
                "simulated write failure".to_string(),
            ))
        })
        .await;

    assert!(result.is_err());
    assert!(media.root.join("old.png").exists());
    assert!(!media.root.join("new.png").exists());
}

#[tokio::test]
async fn completion_keeps_the_replaced_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc");
    field.set_value("old.png");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    assert!(media.root.join("old.png").exists());
    field.publish_uploads().await.unwrap();
    assert!(media.root.join("old.png").exists());
    assert!(media.root.join("new.png").exists());
    field.complete_uploads().await;
    assert!(media.root.join("old.png").exists());
    assert!(media.root.join("new.png").exists());
    assert_eq!(field.upload.prev_value, None);
}

// ── `.replace()` ─────────────────────────────────────────────────────────

#[tokio::test]
async fn a_field_that_replaces_removes_the_old_file_once_the_write_committed() {
    use sea_orm::TransactionTrait;
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc").replace();
    field.set_value("old.png");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);
    let db = sea_orm::Database::connect("sqlite::memory:").await.unwrap();
    let (old, new) = (media.root.join("old.png"), media.root.join("new.png"));

    let result = crate::forms::fields::upload::transaction::write_with_uploads(&mut forms, async {
        let txn = db.begin().await?;
        assert!(old.exists(), "kept while the write is open");
        Ok(txn)
    })
    .await;

    assert!(result.is_ok());
    assert!(new.exists());
    assert!(!old.exists(), "removed once committed");
    assert_eq!(forms.fields()["doc"].value(), "new.png");
}

#[tokio::test]
async fn a_refused_write_keeps_the_file_a_replacing_field_holds() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("old.png"), b"old bytes").unwrap();
    let staged = media.staged("new.png", b"new bytes");
    let mut field = FileField::any("doc").replace();
    field.set_value("old.png");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    let mut forms = crate::forms::form::Forms::new("");
    forms.field(&field);
    let result = crate::forms::fields::upload::transaction::write_with_uploads(&mut forms, async {
        Err(crate::forms::data::save::WriteError::Failed(
            "simulated write failure".to_string(),
        ))
    })
    .await;

    assert!(result.is_err());
    assert!(media.root.join("old.png").exists());
    assert!(!media.root.join("new.png").exists());
    assert_eq!(forms.fields()["doc"].value(), "old.png");
}

#[tokio::test]
async fn a_field_replaces_inside_its_upload_folder() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::create_dir(media.root.join("docs")).unwrap();
    fs::write(media.root.join("docs/old.pdf"), b"old bytes").unwrap();
    fs::write(media.root.join("old.pdf"), b"another file").unwrap();
    let staged = media.staged("new.pdf", b"new bytes");
    let mut field = FileField::any("doc").upload_to("docs").replace();
    field.set_value("docs/old.pdf");
    field.set_value(&staged);
    field.finalize().await.unwrap();

    field.publish_uploads().await.unwrap();
    field.complete_uploads().await;

    assert_eq!(field.base.value, "docs/new.pdf");
    assert!(media.root.join("docs/new.pdf").exists());
    assert!(!media.root.join("docs/old.pdf").exists());
    assert!(
        media.root.join("old.pdf").exists(),
        "same name, other folder"
    );
}

#[tokio::test]
async fn upload_to_rejects_traversal_absolute_and_windows_paths() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    for upload_to in [
        "../outside",
        "avatars/../../outside",
        "/tmp/outside",
        r"C:\outside",
    ] {
        let staged = media.staged(&format!("{}.png", uuid::Uuid::new_v4()), b"data");
        let mut field = FileField::any("doc").upload_to(upload_to);
        field.base.value = staged;
        assert!(
            field.finalize().await.is_err(),
            "rejected upload_to {upload_to:?}"
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn upload_to_symlink_cannot_escape_media_root() {
    use std::os::unix::fs::symlink;

    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    let outside = test_dir("outside");
    symlink(&outside, media.root.join("avatars")).unwrap();
    let staged = media.staged("photo.png", b"data");
    let mut field = FileField::any("doc").upload_to("avatars");
    field.base.value = staged.clone();
    field.finalize().await.unwrap();
    assert!(field.publish_uploads().await.is_err());
    assert!(!outside.join("photo.png").exists());
    assert!(Path::new(&staged).exists());
    let _ = fs::remove_dir_all(outside);
}

#[tokio::test]
async fn publication_collision_never_overwrites_existing_file() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let media = TestMedia::new();
    fs::write(media.root.join("photo.png"), b"existing").unwrap();
    let staged = media.staged("photo.png", b"uploaded");
    let mut field = FileField::any("doc");
    field.base.value = staged.clone();
    field.finalize().await.unwrap();

    assert!(field.publish_uploads().await.is_err());
    assert_eq!(fs::read(media.root.join("photo.png")).unwrap(), b"existing");
    assert!(Path::new(&staged).exists());
}

/// Current behaviour, not a wish: MEDIA_ROOT is a plain filesystem path.
/// An address put there reaches no other machine; the upload lands in a
/// local folder named after it, relative to the working directory. Written
/// before a startup check exists, so that check has to change this test.
#[tokio::test]
async fn an_address_as_media_root_writes_to_a_local_folder_of_that_name() {
    let _g = crate::config::static_files::MEDIA_ENV_LOCK.lock().await;
    let tag = uuid::Uuid::new_v4();
    let cwd = std::env::current_dir().unwrap();

    let mut roots = vec![(format!("192.0.2.10-{tag}"), format!("192.0.2.10-{tag}"))];
    // Unix only: Windows has no folder named `http:`, a `:` is refused in
    // a name there.
    if cfg!(unix) {
        roots.push((
            format!("http://192.0.2.10/media-{tag}"),
            "http:".to_string(),
        ));
    }
    for (root, top) in roots {
        let top_existed = cwd.join(&top).exists();
        // Staged under MEDIA_ROOT, as `parse_multipart` does.
        let staging = cwd
            .join(&root)
            .join(format!(".staging-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&staging).unwrap();
        let staged = staging.join("photo.png");
        fs::write(&staged, b"data").unwrap();

        unsafe { std::env::set_var("MEDIA_ROOT", &root) };
        let mut f = FileField::any("doc");
        f.base.value = staged.to_string_lossy().to_string();
        let result = f.finalize().await;
        if result.is_ok() {
            f.publish_uploads().await.unwrap();
            f.complete_uploads().await;
        }
        crate::config::static_files::restore_media_root();

        let landed = cwd.join(&root).join("photo.png");
        let written_locally = landed.exists();
        if !top_existed {
            let _ = fs::remove_dir_all(cwd.join(&top));
        }

        assert!(result.is_ok(), "{root}: {result:?}");
        assert_eq!(f.base.value, "photo.png", "{root}");
        assert!(
            written_locally,
            "{root}: expected a local folder under {}",
            cwd.display()
        );
    }
}
