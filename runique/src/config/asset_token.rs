//! The `?v=` of the static files: it changes when one of them does.
use std::{
    collections::hash_map::DefaultHasher,
    hash::{Hash, Hasher},
    sync::LazyLock,
};

use crate::config::StaticConfig;

static CSS_TOKEN: LazyLock<String> = LazyLock::new(|| {
    let static_dir = std::env::var("STATICFILES_DIRS").unwrap_or_else(|_| "static".to_string());
    let runique_dir = StaticConfig::from_env().static_runique_path;
    asset_token(&[&static_dir, &runique_dir])
});

/// The token of several static folders. Runique's folder counts as much as the
/// project's: its files are served `immutable` under the same `?v=`, so a
/// token blind to them leaves browsers and CDNs on the old file after an
/// upgrade, which its new SRI hash then blocks.
pub(super) fn asset_token(dirs: &[&str]) -> String {
    let hashes: String = dirs.iter().filter_map(|d| hash_static_files(d)).collect();
    if hashes.is_empty() {
        "1000".to_string()
    } else {
        hashes
    }
}

pub(super) fn hash_static_files(dir: &str) -> Option<String> {
    let mut hasher = DefaultHasher::new();
    let mut found = false;

    for entry in walkdir::WalkDir::new(dir).sort_by_file_name() {
        let entry = entry.ok()?;
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "css" || e == "js") {
            std::fs::read_to_string(path).ok()?.hash(&mut hasher);
            found = true;
        }
    }

    if found {
        Some(format!("{:08x}", hasher.finish()))
    } else {
        None
    }
}

/// Returns the cache-busting token appended as `?v=` to static asset URLs.
///
/// Computed once (`LazyLock`) as a hash of every `.css`/`.js` file's content under
/// `STATICFILES_DIRS` (default `"static"`) and Runique's own static folder, so it
/// changes whenever those files change. Falls back to `"1000"` if neither has
/// matching files.
pub fn css_token() -> String {
    CSS_TOKEN.clone()
}
