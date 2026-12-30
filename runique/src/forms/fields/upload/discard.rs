//! Files removed: the staged ones a request leaves, and those a save replaced.
use std::{
    io::ErrorKind,
    path::{Component, Path},
};

use super::path::parse_file_list;
use crate::{
    atomic::remove,
    config::static_files::resolve_media_root,
    forms::{form::Forms, traits::form_field::FormField},
};

/// Whether `path` is a file `parse_multipart` staged for this kind of request:
/// directly inside `{MEDIA_ROOT}/.staging-<uuid>/`. Resolved on disk, so `..`
/// or a symlink can't make another file pass for one.
///
/// A file field's value can also arrive as plain text (urlencoded body, or a
/// multipart part without a filename): only a staged path may ever be read,
/// moved or deleted by the field.
pub(crate) fn is_staged_upload(path: &str) -> bool {
    let (Ok(file), Ok(root)) = (
        std::fs::canonicalize(path),
        std::fs::canonicalize(resolve_media_root()),
    ) else {
        return false;
    };
    let Some(dir) = file.parent() else {
        return false;
    };
    file.is_file()
        && dir.parent() == Some(root.as_path())
        && dir
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.starts_with(".staging-"))
}

/// Deletes uploaded files from disk (cleanup on validation failure)
pub(crate) async fn cleanup_files(files: &[String]) {
    for path in files.iter().filter(|p| is_staged_upload(p)) {
        if let Err(e) = tokio::fs::remove_file(path).await
            && e.kind() != ErrorKind::NotFound
        {
            crate::log::forms::file_not_removed(path, &e);
        }
    }
}

/// Removes the staged `files` of a field that refuses them, and empties it.
pub(crate) async fn refuse_files(
    base: &mut crate::forms::config::field_config::FieldConfig,
    files: &[String],
) {
    cleanup_files(files).await;
    base.value.clear();
}

/// A submitted form that did not reach `finalize`. Removes the staged uploads
/// its file and binary fields still hold, and clears those values. A text
/// field is left as it is, even when its text contains a comma. A path that
/// is not a staged upload (a file already stored) is left on disk and in
/// the field.
pub(crate) async fn discard_staged_uploads(form: &mut Forms) {
    for (_, field) in form.fields_mut() {
        let kind = field.field_type().to_string();
        match kind.as_str() {
            "file" => discard_file_value(field.as_mut()).await,
            "binary" => discard_binary_value(field.as_mut()).await,
            _ => {}
        }
    }
}

async fn discard_file_value(field: &mut dyn FormField) {
    let value = field.value().to_string();
    let parts = parse_file_list(&value);
    let staged: Vec<String> = parts
        .iter()
        .copied()
        .filter(|p| is_staged_upload(p))
        .map(str::to_string)
        .collect();
    if staged.is_empty() {
        return;
    }
    cleanup_files(&staged).await;
    let kept: Vec<&str> = parts
        .into_iter()
        .filter(|part| !staged.iter().any(|staged| staged == *part))
        .collect();
    field.set_value(&kept.join(","));
}

async fn discard_binary_value(field: &mut dyn FormField) {
    let value = field.value().trim().to_string();
    if value.is_empty() || !is_staged_upload(&value) {
        return;
    }
    cleanup_files(std::slice::from_ref(&value)).await;
    field.set_value("");
}

/// Removes the stored file `previous`, a path relative to `MEDIA_ROOT` as the
/// column holds it. Best effort: the write is committed, so a file that is
/// missing, refused or impossible to remove never fails the request.
///
/// The value comes from the database, yet nothing is assumed of it: only a
/// single regular file, really under `MEDIA_ROOT` once resolved on disk and
/// outside staging, is ever removed.
pub(super) async fn remove_replaced(previous: &str) {
    let files = parse_file_list(previous);
    let [file] = files.as_slice() else {
        return;
    };
    let relative = Path::new(file);
    let plain = relative.components().all(|part| match part {
        Component::Normal(name) => !name.to_string_lossy().starts_with(".staging-"),
        Component::Prefix(_) | Component::RootDir | Component::CurDir | Component::ParentDir => {
            false
        }
    });
    let (Some(parent), Some(name)) = (relative.parent(), relative.file_name()) else {
        return;
    };
    if !plain {
        return;
    }
    let Ok(root) = tokio::fs::canonicalize(resolve_media_root()).await else {
        return;
    };
    // Resolved on disk, so a symlinked folder can't lead out of MEDIA_ROOT.
    let Ok(folder) = tokio::fs::canonicalize(root.join(parent)).await else {
        return;
    };
    if !folder.starts_with(&root) {
        return;
    }
    let path = folder.join(name);
    let regular = tokio::fs::symlink_metadata(&path)
        .await
        .is_ok_and(|metadata| metadata.file_type().is_file());
    if regular {
        remove(&path)
            .inspect_err(|error| crate::log::forms::replaced_file_not_removed(error))
            .ok();
    }
}
