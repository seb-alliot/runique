//! The size limit of a file, and how it is shown.
use serde::Serialize;

use crate::translation::tf;

/// Explicit file size unit, to avoid ambiguity between bytes and MB.
///
/// Usage: `FileSize::mb(5)`, `FileSize::kb(512)`, `FileSize::gb(1)`
#[derive(Debug, Clone, Copy)]
pub struct FileSize(u64);

impl FileSize {
    /// Creates a size expressed in raw bytes.
    pub fn bytes(n: u64) -> Self {
        Self(n)
    }
    /// Creates a size expressed in kilobytes (`n * 1024` bytes).
    pub fn kb(n: u64) -> Self {
        Self(n * 1024)
    }
    /// Creates a size expressed in megabytes (`n * 1024 * 1024` bytes).
    pub fn mb(n: u64) -> Self {
        Self(n * 1024 * 1024)
    }
    /// Creates a size expressed in gigabytes (`n * 1024 * 1024 * 1024` bytes).
    pub fn gb(n: u64) -> Self {
        Self(n * 1024 * 1024 * 1024)
    }

    /// Returns the size in bytes.
    pub fn as_bytes(self) -> u64 {
        self.0
    }
}

impl From<FileSize> for u64 {
    fn from(s: FileSize) -> u64 {
        s.0
    }
}

/// Default limit if `.max_size()` is never called (10 MB default).
pub(super) const DEFAULT_MAX_SIZE: u64 = 10 * 1024 * 1024;

const KB: u64 = 1024;
const MB: u64 = 1024 * KB;

/// A message giving the size `bytes` in the unit that suits it, among its
/// three keys: in bytes under 1 KB, in KB under 1 MB, in MB from there.
fn size_message(bytes: u64, [in_bytes, in_kb, in_mb]: [&str; 3]) -> String {
    let (key, size) = if bytes < KB {
        (in_bytes, bytes.to_string())
    } else if bytes < MB {
        (in_kb, format!("{:.1}", bytes as f64 / KB as f64))
    } else {
        (in_mb, format!("{:.1}", bytes as f64 / MB as f64))
    };
    tf(key, &[size])
}

/// The hint of a field whose largest file is `bytes`.
pub(in crate::forms::fields) fn max_size_hint(bytes: u64) -> String {
    use runique_i18n::keys::framework::forms::hint;
    size_message(
        bytes,
        [hint::SIZE_MAX_BYTES, hint::SIZE_MAX_KB, hint::SIZE_MAX],
    )
}

/// The error of a file larger than the `bytes` its field accepts.
pub(crate) fn file_too_large(bytes: u64) -> String {
    use runique_i18n::keys::framework::forms::error;
    size_message(
        bytes,
        [
            error::FILE_TOO_LARGE_BYTES,
            error::FILE_TOO_LARGE_KB,
            error::FILE_TOO_LARGE,
        ],
    )
}

/// What the file component reads about the largest file a field accepts.
#[derive(Serialize)]
pub(in crate::forms::fields) struct MaxSize {
    max_size: u64,
    max_size_mb: f64,
    max_size_hint: String,
}

impl MaxSize {
    pub(in crate::forms::fields) fn of(bytes: u64) -> Self {
        Self {
            max_size: bytes,
            max_size_mb: bytes as f64 / MB as f64,
            max_size_hint: max_size_hint(bytes),
        }
    }
}
