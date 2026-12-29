//! Multipart request parsing: text field extraction and file uploads to disk.
use std::{collections::HashMap, ffi::OsStr, path::Path};

use axum::{
    extract::{Multipart, multipart::MultipartError},
    http::StatusCode,
};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use tracing::warn;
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
    mut multipart: Multipart,
    upload_dir: &Path,
    uploaded_file_mb: u64,
    max_text_field_kb: usize,
    csrf_session: Option<&str>,
) -> Result<(StrVecMap, Option<Lease>), BodyRefusal> {
    let max_file_bytes = uploaded_file_mb.saturating_mul(1024).saturating_mul(1024);
    let max_text_bytes = max_text_field_kb.saturating_mul(1024);

    let mut data: StrVecMap = HashMap::new();
    // Staging dir under upload_dir so publication can atomically link files on
    // the same filesystem. Created on the first real file and removed when the
    // owning request ends.
    let mut tmp_dir: Option<Lease> = None;
    let mut csrf_checked = csrf_session.is_none();

    // Directories left behind by a process that died before its request finished.
    sweep_stale_staging(upload_dir).await;

    loop {
        // An error here (body over the limit, cut connection) ends the request:
        // stopping quietly would hand the form a body cut short.
        let mut field = match multipart.next_field().await {
            Ok(Some(field)) => field,
            Ok(None) => break,
            Err(e) => {
                if let Some(lease) = tmp_dir.take() {
                    lease.discard();
                }
                return Err(multipart_error(e));
            }
        };
        let name = match field.name() {
            Some(n) => n.to_string(),
            None => continue,
        };

        // --- File field ---
        if let Some(filename) = field.file_name().map(std::string::ToString::to_string) {
            // No file selected (filename="" + empty body) — ignore
            if filename.is_empty() {
                while field.next().await.is_some() {}
                continue;
            }

            if !csrf_checked {
                log_refusal(
                    &name,
                    runique_i18n::keys::framework::csrf::log::REASON_UPLOAD,
                );
                return Err(BodyRefusal::Status(
                    StatusCode::FORBIDDEN,
                    t(runique_i18n::keys::framework::csrf::error::INVALID_OR_MISSING).into_owned(),
                ));
            }

            // Lazy init: create upload_dir and tmp dir only on first real file.
            if tmp_dir.is_none() {
                tokio::fs::create_dir_all(upload_dir).await.map_err(|e| {
                    let msg = format!(
                        "{} — path: {:?}, os error: {}",
                        t(runique_i18n::keys::framework::forms::error::UPLOAD_DIR),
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
                    warn!(error = %err, "staging directory was not created");
                    return Err(BodyRefusal::Status(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        t(runique_i18n::keys::framework::forms::error::UPLOAD_DIR).to_string(),
                    ));
                }
                if let Err(err) = lease.lock_dir() {
                    warn!(error = %err, "staging directory was not locked");
                    lease.discard();
                    return Err(BodyRefusal::Status(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        t(runique_i18n::keys::framework::forms::error::UPLOAD_DIR).to_string(),
                    ));
                }
                tmp_dir = Some(lease);
            }
            let cur_tmp = tmp_dir.as_ref().unwrap().path();

            let safe = sanitize_filename(&filename);
            let tmp_path = cur_tmp.join(&safe);

            // Stream into staging — the file handle is scoped to this block
            // to ensure its closure before any staging cleanup.
            let stream_result: Result<(), BodyRefusal> = async {
                let mut file = tokio::fs::File::create(&tmp_path).await.map_err(|_| {
                    BodyRefusal::Status(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        t(runique_i18n::keys::framework::forms::error::FILE_CREATE).to_string(),
                    )
                })?;

                let mut written: u64 = 0;
                while let Some(chunk) = field.next().await {
                    let bytes = chunk.map_err(multipart_error)?;

                    written = written.saturating_add(bytes.len() as u64);
                    if written > max_file_bytes {
                        return Err(BodyRefusal::TooLarge(tf(
                            runique_i18n::keys::framework::forms::error::UPLOAD_TOO_LARGE,
                            &[&uploaded_file_mb],
                        )));
                    }
                    file.write_all(&bytes).await.map_err(|_| {
                        BodyRefusal::Status(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            t(runique_i18n::keys::framework::forms::error::FILE_WRITE).to_string(),
                        )
                    })?;
                }
                // tokio's write_all returns once the bytes are handed to a
                // background task: without this, validation can read the size
                // or content of a partial file, and a failed write goes unseen.
                file.flush().await.map_err(|_| {
                    BodyRefusal::Status(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        t(runique_i18n::keys::framework::forms::error::FILE_WRITE).to_string(),
                    )
                })?;
                Ok(())
            }
            .await;

            if let Err(e) = stream_result {
                if let Some(lease) = tmp_dir.take() {
                    lease.discard();
                }
                return Err(e);
            }

            // Staging path only: the form publishes it between its database
            // write and the commit. No file is served before CSRF and validation pass.
            data.entry(name)
                .or_default()
                .push(tmp_path.to_string_lossy().to_string());
        }
        // --- Text field ---
        else {
            let text_result: Result<String, BodyRefusal> = async {
                let mut bytes: Vec<u8> = Vec::new();
                while let Some(chunk) = field.next().await {
                    let b = chunk.map_err(multipart_error)?;

                    if bytes.len().saturating_add(b.len()) > max_text_bytes {
                        return Err(BodyRefusal::TooLarge(
                            t(runique_i18n::keys::framework::forms::error::TEXT_FIELD_TOO_LARGE)
                                .into_owned(),
                        ));
                    }
                    bytes.extend_from_slice(&b);
                }
                Ok(String::from_utf8_lossy(&bytes).into_owned())
            }
            .await;

            match text_result {
                Ok(text) => {
                    if let Some(session) = csrf_session
                        && name == CSRF_TOKEN_KEY
                        && verify_token(&text, session)
                    {
                        csrf_checked = true;
                    }
                    data.entry(name).or_default().push(text);
                }
                Err(e) => {
                    if let Some(lease) = tmp_dir.take() {
                        lease.discard();
                    }
                    return Err(e);
                }
            }
        }
    }

    // Nothing is published here. The directory is handed back to the caller: the request
    // removes it when it ends, whatever the outcome, and a form that never
    // reaches `finalize` removes the files still in it before that.
    // `publish_uploads` is the step that makes them served, right before the DB write. The
    // sweep only removes directories no live process holds.

    Ok((data, tmp_dir))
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
/// Moved from `tests/utils/test_parse_html.rs` when it became `pub(crate)`.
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
