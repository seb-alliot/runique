//! Where an upload is written: the path a field gives, checked, and its folder.
use std::{
    io::ErrorKind,
    path::{Component, Path, PathBuf},
};

use crate::config::StaticConfig;

/// Accepts an upload path in several forms:
/// - `"media/avatars"` (&str)
/// - `String`
/// - `&StaticConfig` (uses `media_root` from .env)
pub trait IntoUploadPath {
    fn into_upload_path(self) -> String;
}

impl IntoUploadPath for &str {
    fn into_upload_path(self) -> String {
        self.to_string()
    }
}

impl IntoUploadPath for String {
    fn into_upload_path(self) -> String {
        self
    }
}

/// The root of `MEDIA_ROOT` itself: `finalize` already prefixes every upload
/// path with it, so passing it again would nest it into itself.
impl IntoUploadPath for &StaticConfig {
    fn into_upload_path(self) -> String {
        String::new()
    }
}

pub(crate) fn checked_upload_relative(raw: &str) -> Result<String, String> {
    if raw.is_empty() {
        return Ok(String::new());
    }
    if raw.contains('\\') || raw.contains(':') {
        return Err(crate::translation::tf(
            runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
            &[raw],
        ));
    }
    let segments = raw.strip_suffix('/').unwrap_or(raw).split('/');
    if segments
        .clone()
        .any(|part| part.is_empty() || matches!(part, "." | ".."))
    {
        return Err(crate::translation::tf(
            runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
            &[raw],
        ));
    }

    let path = Path::new(raw);
    if path.is_absolute()
        || path
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
    {
        return Err(crate::translation::tf(
            runique_i18n::keys::framework::forms::error::UPLOAD_TO_INVALID,
            &[raw],
        ));
    }

    Ok(raw.trim_end_matches('/').to_string())
}

pub(crate) async fn ensure_safe_upload_dir(root: &Path, parent: &Path) -> Result<PathBuf, String> {
    let relative = parent.strip_prefix(root).map_err(|_| {
        crate::translation::tf(
            runique_i18n::keys::framework::forms::error::UPLOAD_ESCAPES_ROOT,
            &[parent.display()],
        )
    })?;
    let mut current = root.to_path_buf();

    for component in relative.components() {
        let Component::Normal(name) = component else {
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_DESTINATION_INVALID,
                &[parent.display()],
            ));
        };
        current.push(name);
        match tokio::fs::symlink_metadata(&current).await {
            Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
            Ok(_) => {
                return Err(crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::UPLOAD_NOT_A_DIRECTORY,
                    &[current.display()],
                ));
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                tokio::fs::create_dir(&current).await.map_err(|e| {
                    crate::translation::tf(
                        runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                        &[current.display().to_string(), e.to_string()],
                    )
                })?;
                let metadata = tokio::fs::symlink_metadata(&current).await.map_err(|e| {
                    crate::translation::tf(
                        runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                        &[current.display().to_string(), e.to_string()],
                    )
                })?;
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    return Err(crate::translation::tf(
                        runique_i18n::keys::framework::forms::error::UPLOAD_NOT_REAL_DIRECTORY,
                        &[current.display()],
                    ));
                }
            }
            Err(error) => {
                return Err(crate::translation::tf(
                    runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                    &[current.display().to_string(), error.to_string()],
                ));
            }
        }

        let canonical = tokio::fs::canonicalize(&current).await.map_err(|e| {
            crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_DIR_FAILED,
                &[current.display().to_string(), e.to_string()],
            )
        })?;
        if !canonical.starts_with(root) {
            return Err(crate::translation::tf(
                runique_i18n::keys::framework::forms::error::UPLOAD_ESCAPES_ROOT,
                &[current.display()],
            ));
        }
    }

    Ok(current)
}

/// Parses the field value into a list of file paths
pub(crate) fn parse_file_list(val: &str) -> Vec<&str> {
    val.split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect()
}

/// `upload_to` is developer input but still reaches the disk: what it may name,
/// and what a destination folder must be, are held here.
#[cfg(test)]
#[path = "tests/upload_path_tests.rs"]
mod upload_path_tests;
