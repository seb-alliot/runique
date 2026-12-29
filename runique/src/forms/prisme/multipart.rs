//! Multipart request parsing: text field extraction and file uploads to disk.
use std::{collections::HashMap, ffi::OsStr, path::Path};

use axum::{
    extract::{
        Multipart,
        multipart::{Field, MultipartError},
    },
    http::StatusCode,
};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use super::staging::{Lease, sweep_stale_staging};
use crate::{
    aliases::StrVecMap,
    errors::ErrorContext,
    forms::prisme::BodyRefusal,
    security::csrf::{CSRF_TOKEN_KEY, log_refusal, verify_token},
    translation::{t, tf},
};

/// Reads a multipart body: text fields as they are, files written to a
/// `.staging-*` folder under `upload_dir` (their path as the value), each held
/// to `uploaded_file_mb`. No CSRF check and no lease: only the tests use it, the
/// request pipeline uses `parse_multipart_guarded`.
#[cfg(test)]
pub(crate) async fn parse_multipart(
    multipart: Multipart,
    upload_dir: &Path,
    uploaded_file_mb: u64,
    max_text_field_kb: usize,
) -> Result<StrVecMap, BodyRefusal> {
    // The request pipeline holds its staging lease until request completion.
    // Direct callers own the returned file paths; the sweeper grants recent
    // files a bounded grace period because this API cannot return that lease.
    parse_multipart_guarded(
        multipart,
        upload_dir,
        uploaded_file_mb,
        max_text_field_kb,
        None,
    )
    .await
    .map(|(data, _staging)| data)
}

/// `parse_multipart`, with `csrf_session` the session token when the request
/// carries no valid `X-CSRF-Token` header: a file is then written only once a
/// `csrf_token` field matching it has been read, earlier in the body (the
/// framework renders that field before every other). A file before it ends the
/// request with a 403, nothing written.
///
/// On success the second value is the `.staging-*` directory when this body
/// wrote a file. The caller decides how long it lives (`StagingDir` for a
/// request). Error paths delete that directory before returning.
pub(crate) async fn parse_multipart_guarded(
    multipart: Multipart,
    upload_dir: &Path,
    uploaded_file_mb: u64,
    max_text_field_kb: usize,
    csrf_session: Option<&str>,
) -> Result<(StrVecMap, Option<Lease>), BodyRefusal> {
    let mut body = BodyReader {
        upload_dir,
        uploaded_file_mb,
        max_text_bytes: max_text_field_kb.saturating_mul(1024),
        csrf_session,
        csrf_checked: csrf_session.is_none(),
        staging: None,
        data: HashMap::new(),
    };

    // Directories left behind by a process that died before its request finished.
    sweep_stale_staging(upload_dir).await;

    let read = body.read(multipart).await;
    if let Err(refusal) = read {
        if let Some(lease) = body.staging {
            lease.discard();
        }
        return Err(refusal);
    }

    // Nothing is published here. The directory is handed back to the caller: the request
    // removes it when it ends, whatever the outcome, and a form that never
    // reaches `finalize` removes the files still in it before that.
    // `publish_uploads` is the step that makes them served, right before the DB write. The
    // sweep only removes directories no live process holds.
    Ok((body.data, body.staging))
}

/// A multipart body being read: its limits, and what was read so far.
struct BodyReader<'a> {
    upload_dir: &'a Path,
    uploaded_file_mb: u64,
    max_text_bytes: usize,
    csrf_session: Option<&'a str>,
    csrf_checked: bool,
    /// Under `upload_dir`, so publication can atomically link files on the
    /// same filesystem. Created on the first real file and removed when the
    /// owning request ends.
    staging: Option<Lease>,
    data: StrVecMap,
}

impl BodyReader<'_> {
    async fn read(&mut self, mut multipart: Multipart) -> Result<(), BodyRefusal> {
        // An error here (body over the limit, cut connection) ends the request:
        // stopping quietly would hand the form a body cut short.
        while let Some(field) = multipart.next_field().await.map_err(multipart_error)? {
            let Some(name) = field.name().map(str::to_string) else {
                continue;
            };
            match field.file_name().map(str::to_string) {
                Some(filename) => self.read_file(name, &filename, field).await?,
                None => self.read_text(name, field).await?,
            }
        }
        Ok(())
    }

    async fn read_file(
        &mut self,
        name: String,
        filename: &str,
        mut field: Field<'_>,
    ) -> Result<(), BodyRefusal> {
        // No file selected (filename="" + empty body) — ignore
        if filename.is_empty() {
            while field.next().await.is_some() {}
            return Ok(());
        }

        if !self.csrf_checked {
            log_refusal(
                &name,
                runique_i18n::keys::framework::csrf::log::REASON_UPLOAD,
            );
            return Err(BodyRefusal::Status(
                StatusCode::FORBIDDEN,
                t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned(),
            ));
        }

        let staging = match self.staging.take() {
            Some(lease) => lease,
            None => create_staging(self.upload_dir).await?,
        };
        let staged = staging.path().join(sanitize_filename(filename));
        self.staging = Some(staging);
        write_file(field, &staged, self.uploaded_file_mb).await?;

        // Staging path only: the form publishes it between its database
        // write and the commit. No file is served before CSRF and validation pass.
        self.data
            .entry(name)
            .or_default()
            .push(staged.to_string_lossy().to_string());
        Ok(())
    }

    async fn read_text(&mut self, name: String, mut field: Field<'_>) -> Result<(), BodyRefusal> {
        let mut bytes: Vec<u8> = Vec::new();
        while let Some(chunk) = field.next().await {
            let chunk = chunk.map_err(multipart_error)?;
            if bytes.len().saturating_add(chunk.len()) > self.max_text_bytes {
                return Err(BodyRefusal::TooLarge(
                    t(runique_i18n::keys::framework::forms::error::TEXT_FIELD_TOO_LARGE)
                        .into_owned(),
                ));
            }
            bytes.extend_from_slice(&chunk);
        }
        let text = String::from_utf8_lossy(&bytes).into_owned();

        if let Some(session) = self.csrf_session
            && name == CSRF_TOKEN_KEY
            && verify_token(&text, session)
        {
            self.csrf_checked = true;
        }
        self.data.entry(name).or_default().push(text);
        Ok(())
    }
}

/// Creates `upload_dir` when it is missing, then a staging directory in it,
/// held by this process.
async fn create_staging(upload_dir: &Path) -> Result<Lease, BodyRefusal> {
    use runique_i18n::keys::framework::forms::error::UPLOAD_DIR;

    tokio::fs::create_dir_all(upload_dir).await.map_err(|e| {
        let msg = format!(
            "{} — path: {:?}, os error: {}",
            t(UPLOAD_DIR),
            upload_dir,
            e
        );
        BodyRefusal::Context(Box::new(ErrorContext::generic(
            StatusCode::INTERNAL_SERVER_ERROR,
            &msg,
        )))
    })?;
    let dir = upload_dir.join(format!(".staging-{}", Uuid::new_v4()));
    // Claimed before it exists: a sweep running alongside this body
    // must not treat the new directory as abandoned.
    let mut lease = Lease::claim(dir);
    if let Err(err) = tokio::fs::create_dir_all(lease.path()).await {
        drop(lease);
        crate::log::forms::staging_directory_not_created(&err);
        return Err(server_refusal(UPLOAD_DIR));
    }
    if let Err(err) = lease.lock_dir() {
        crate::log::forms::staging_directory_not_locked(&err);
        lease.discard();
        return Err(server_refusal(UPLOAD_DIR));
    }
    Ok(lease)
}

/// Writes the content of a file field to `path`, up to `limit_mb`. The file is
/// closed when this returns, before any staging cleanup.
async fn write_file(mut field: Field<'_>, path: &Path, limit_mb: u64) -> Result<(), BodyRefusal> {
    use runique_i18n::keys::framework::forms::error::{FILE_CREATE, FILE_WRITE, UPLOAD_TOO_LARGE};

    let max_bytes = limit_mb.saturating_mul(1024).saturating_mul(1024);
    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|_| server_refusal(FILE_CREATE))?;

    let mut written: u64 = 0;
    while let Some(chunk) = field.next().await {
        let bytes = chunk.map_err(multipart_error)?;
        written = written.saturating_add(bytes.len() as u64);
        if written > max_bytes {
            return Err(BodyRefusal::TooLarge(tf(UPLOAD_TOO_LARGE, &[&limit_mb])));
        }
        file.write_all(&bytes)
            .await
            .map_err(|_| server_refusal(FILE_WRITE))?;
    }
    // tokio's write_all returns once the bytes are handed to a
    // background task: without this, validation can read the size
    // or content of a partial file, and a failed write goes unseen.
    file.flush().await.map_err(|_| server_refusal(FILE_WRITE))
}

/// A 500 with the message of `key`: the disk refused, not the visitor's body.
fn server_refusal(key: &str) -> BodyRefusal {
    BodyRefusal::Status(StatusCode::INTERNAL_SERVER_ERROR, t(key).into_owned())
}

/// Builds a safe on-disk name `{uuid}.{ext}`. The user-supplied basename is
/// discarded (the UUID kills path traversal / name collisions); the extension is
/// kept only as lowercase ASCII alphanumerics, capped at 10 chars. This strips
/// exotic bytes (notably `:`, which on NTFS would open an Alternate Data Stream,
/// `photo.php:zone`) and normalizes case to match the extension whitelist.
fn sanitize_filename(filename: &str) -> String {
    let ext: String = Path::new(filename)
        .extension()
        .and_then(|e: &OsStr| e.to_str())
        .unwrap_or("")
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_lowercase())
        .take(10)
        .collect();
    let uuid = Uuid::new_v4().to_string();
    if ext.is_empty() {
        uuid
    } else {
        format!("{uuid}.{ext}")
    }
}

/// A multipart error as a refusal: the body over its limit (413, from axum),
/// or anything else (a cut connection, a malformed body).
fn multipart_error(e: MultipartError) -> BodyRefusal {
    let status = e.status();
    if status == StatusCode::PAYLOAD_TOO_LARGE {
        return BodyRefusal::TooLarge(
            t(runique_i18n::keys::framework::forms::error::BODY_TOO_LARGE).into_owned(),
        );
    }
    BodyRefusal::Status(
        status,
        t(runique_i18n::keys::framework::forms::error::MULTIPART_STREAM).into_owned(),
    )
}

#[cfg(test)]
#[path = "tests/sanitize_tests.rs"]
mod sanitize_tests;

/// `parse_multipart` itself: text fields, files, size limits, the sweep.
#[cfg(test)]
#[path = "tests/direct_parse_tests.rs"]
mod direct_parse_tests;

/// The upload chain from `parse_multipart` on: fill → validate → publish, and
/// what a file field accepts as its value. Moved from
/// `tests/forms/test_file_field_path_guard.rs` when `parse_multipart`
/// became `pub(crate)`.
#[cfg(test)]
#[path = "tests/upload_chain_tests.rs"]
mod upload_chain_tests;

/// What a multipart body that cannot be read becomes.
#[cfg(test)]
#[path = "tests/refusal_tests.rs"]
mod refusal_tests;
