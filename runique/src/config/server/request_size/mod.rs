//! The size a request may have, and its parts.
use serde::{Deserialize, Serialize};

use crate::config::env::env_number;

const DEFAULT_UPLOADED_FILE_MB: u64 = 100;
const DEFAULT_TEXT_FIELD_KB: usize = 1024;
const DEFAULT_WHOLE_REQUEST_MB: u64 = 100;
const DEFAULT_FORM_WITHOUT_FILE_KB: usize = 2048;

/// What a request may weigh before it is refused with a 413.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestSizeConfig {
    /// Largest uploaded file, in MB (env: `RUNIQUE_MAX_UPLOAD_MB`, default: 100).
    /// Holds while the file is received; a field's own limit
    /// (`FileField::max_size`) remains the functional control.
    pub uploaded_file_mb: u64,
    /// Largest text field of a form that carries files, in KB (env:
    /// `RUNIQUE_MAX_TEXT_FIELD_KB`, default: 1024).
    pub text_field_kb: usize,
    /// Largest request, in MB: all its files and text fields (env:
    /// `RUNIQUE_MAX_BODY_MB`, default: 100). Read from the environment, never
    /// under `uploaded_file_mb`: one file at its own limit always fits, so a
    /// file a field refuses is read whole and its error shown in the form.
    /// 1 MB is added for the text fields.
    pub whole_request_mb: u64,
    /// Largest form or JSON body read by `Request`, without files, in KB (env:
    /// `RUNIQUE_MAX_FORM_KB`, default: 2048). It is read into memory, where
    /// an upload goes to disk: hence a limit of its own.
    pub form_without_file_kb: usize,
}

impl Default for RequestSizeConfig {
    fn default() -> Self {
        Self {
            uploaded_file_mb: DEFAULT_UPLOADED_FILE_MB,
            text_field_kb: DEFAULT_TEXT_FIELD_KB,
            whole_request_mb: DEFAULT_WHOLE_REQUEST_MB,
            form_without_file_kb: DEFAULT_FORM_WITHOUT_FILE_KB,
        }
    }
}

impl RequestSizeConfig {
    /// Reads the `RUNIQUE_MAX_*` variables.
    pub fn from_env() -> Self {
        let uploaded_file_mb = env_number("RUNIQUE_MAX_UPLOAD_MB", DEFAULT_UPLOADED_FILE_MB);
        Self {
            uploaded_file_mb,
            text_field_kb: env_number("RUNIQUE_MAX_TEXT_FIELD_KB", DEFAULT_TEXT_FIELD_KB),
            whole_request_mb: env_number("RUNIQUE_MAX_BODY_MB", DEFAULT_WHOLE_REQUEST_MB)
                .max(uploaded_file_mb),
            form_without_file_kb: env_number("RUNIQUE_MAX_FORM_KB", DEFAULT_FORM_WITHOUT_FILE_KB),
        }
    }

    /// The whole request in bytes, the 1 MB of text fields included.
    pub(crate) fn whole_request_bytes(&self) -> u64 {
        self.whole_request_mb
            .saturating_add(1)
            .saturating_mul(1024 * 1024)
    }

    /// The largest file that can arrive, in bytes: its own limit, or the
    /// request's when that one is lower.
    pub(crate) fn largest_file_bytes(&self) -> u64 {
        self.uploaded_file_mb
            .min(self.whole_request_mb)
            .saturating_mul(1024 * 1024)
    }

    /// The form without files, in bytes.
    pub(crate) fn form_without_file_bytes(&self) -> usize {
        self.form_without_file_kb.saturating_mul(1024)
    }
}
