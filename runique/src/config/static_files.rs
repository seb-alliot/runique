//! Static files, media, and templates configuration.
use serde::{Deserialize, Serialize};

/// Paths and URLs for framework and user project assets.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaticConfig {
    // Runique internal
    pub base_dir: String,
    pub static_runique_path: String,
    pub static_runique_url: String,
    pub media_runique_path: String,
    pub media_runique: String,
    pub templates_runique: String,

    // User project
    pub templates_dir: Vec<String>,
    pub staticfiles_dirs: String,
    pub media_root: String,
    pub static_url: String,
    pub media_url: String,
    pub staticfiles: String,
    pub og_image: String,
}

/// Returns the current working directory as a string, cross-platform.
/// Falls back to `"."` if the OS call fails (deleted dir, permission error).
fn current_dir_str() -> String {
    std::env::current_dir()
        .ok()
        .and_then(|p| p.to_str().map(str::to_string))
        .unwrap_or_else(|| ".".to_string())
}

/// Priority: `MEDIA_ROOT` → `{BASE_DIR}/media` → `{cwd}/media` → `./media`.
/// Serializes tests that mutate the process-global `MEDIA_ROOT` env var
/// (otherwise a cross-test race under parallel `cargo test`).
#[cfg(test)]
pub(crate) static MEDIA_ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Puts back the test run's `MEDIA_ROOT` (`runique/.cargo/config.toml`) after a
/// test changed it, rather than removing it: a test building an app meanwhile
/// would create `{cwd}/media`. Removed when the run sets none.
#[cfg(test)]
pub(crate) fn restore_media_root() {
    // SAFETY: the tests touching MEDIA_ROOT hold a lock on it.
    unsafe {
        match option_env!("MEDIA_ROOT") {
            Some(root) => std::env::set_var("MEDIA_ROOT", root),
            None => std::env::remove_var("MEDIA_ROOT"),
        }
    }
}

/// A media root of its own, with a staging folder: what a request's upload
/// leaves. Removed, and `MEDIA_ROOT` put back, when dropped. The test holds
/// `MEDIA_ENV_LOCK`.
#[cfg(test)]
pub(crate) struct TestMedia {
    pub(crate) root: std::path::PathBuf,
    pub(crate) staging: std::path::PathBuf,
}

#[cfg(test)]
impl TestMedia {
    pub(crate) fn new() -> Self {
        let root = crate::utils::test_dir("media");
        let staging = root.join(format!(".staging-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&staging).unwrap();
        // SAFETY: the tests touching MEDIA_ROOT hold `MEDIA_ENV_LOCK`.
        unsafe { std::env::set_var("MEDIA_ROOT", root.to_str().unwrap()) };
        Self { root, staging }
    }

    /// The upload `name` holding `bytes`, staged as a request leaves it.
    pub(crate) fn staged(&self, name: &str, bytes: &[u8]) -> String {
        let path = self.staging.join(name);
        std::fs::write(&path, bytes).unwrap();
        path.to_string_lossy().into_owned()
    }
}

#[cfg(test)]
impl Drop for TestMedia {
    fn drop(&mut self) {
        restore_media_root();
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Resolves the media root directory, in priority order: the `MEDIA_ROOT` env
/// var if set, otherwise `{BASE_DIR}/media` if `BASE_DIR` is set, otherwise
/// `{cwd}/media`.
pub fn resolve_media_root() -> String {
    if let Ok(root) = std::env::var("MEDIA_ROOT") {
        return root;
    }
    if let Ok(base) = std::env::var("BASE_DIR") {
        return format!("{}/media", base);
    }
    format!("{}/media", current_dir_str())
}

impl StaticConfig {
    /// Loads paths from environment variables with sensible defaults.
    pub fn from_env() -> Self {
        let base_dir = std::env::var("BASE_DIR").unwrap_or_else(|_| ".".to_string());

        let static_runique_path = std::env::var("STATIC_RUNIQUE_PATH")
            .unwrap_or_else(|_| format!("{}/static", env!("CARGO_MANIFEST_DIR")));

        let static_runique_url =
            std::env::var("STATIC_RUNIQUE_URL").unwrap_or_else(|_| "/runique/static".to_string());

        let media_runique_path = std::env::var("MEDIA_RUNIQUE_PATH")
            .unwrap_or_else(|_| format!("{}/media", env!("CARGO_MANIFEST_DIR")));

        let media_runique =
            std::env::var("MEDIA_RUNIQUE_URL").unwrap_or_else(|_| "/runique/media".to_string());

        let og_image =
            std::env::var("OG_IMAGE").unwrap_or("/runique/static/runique_320.avif".to_string());

        let templates_runique = std::env::var("TEMPLATES_RUNIQUE")
            .unwrap_or_else(|_| format!("{}/templates", env!("CARGO_MANIFEST_DIR")));

        let templates_dir = std::env::var("TEMPLATES_DIR")
            .map(|v| {
                v.split(',')
                    .map(str::trim)
                    .filter(|dir| !dir.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_else(|_| vec!["templates".to_string()]);

        let staticfiles_dirs =
            std::env::var("STATICFILES_DIRS").unwrap_or_else(|_| "static".to_string());

        let media_root = resolve_media_root();

        let static_url = std::env::var("STATIC_URL").unwrap_or_else(|_| "/static".to_string());

        let media_url = std::env::var("MEDIA_URL").unwrap_or_else(|_| "/media".to_string());

        let staticfiles =
            std::env::var("STATICFILES").unwrap_or_else(|_| "default_storage".to_string());

        Self {
            base_dir,
            static_runique_path,
            static_runique_url,
            media_runique_path,
            media_runique,
            og_image,
            templates_runique,
            templates_dir,
            staticfiles_dirs,
            media_root,
            static_url,
            media_url,
            staticfiles,
        }
    }
}

#[cfg(test)]
mod tests {
    // std::env::set_var is not thread-safe — serialize all env-mutating tests
    // (shared with the tests in file.rs through the module-level mutex).
    use super::{MEDIA_ENV_LOCK as ENV_LOCK, *};

    #[test]
    fn current_dir_str_is_absolute() {
        let dir = current_dir_str();
        assert!(!dir.is_empty());
        assert!(
            std::path::Path::new(&dir).is_absolute(),
            "current_dir_str() returned a relative path: {dir}"
        );
    }

    #[test]
    fn resolve_media_root_explicit_wins() {
        let _lock = ENV_LOCK.blocking_lock();
        unsafe {
            std::env::set_var("MEDIA_ROOT", "/custom/media");
            std::env::remove_var("BASE_DIR");
        }
        let result = resolve_media_root();
        restore_media_root();
        assert_eq!(result, "/custom/media");
    }

    #[test]
    fn resolve_media_root_uses_base_dir() {
        let _lock = ENV_LOCK.blocking_lock();
        unsafe {
            std::env::remove_var("MEDIA_ROOT");
            std::env::set_var("BASE_DIR", "/var/www/app");
        }
        let result = resolve_media_root();
        unsafe { std::env::remove_var("BASE_DIR") };
        restore_media_root();
        assert_eq!(result, "/var/www/app/media");
    }

    #[test]
    fn resolve_media_root_falls_back_to_cwd() {
        let _lock = ENV_LOCK.blocking_lock();
        unsafe {
            std::env::remove_var("MEDIA_ROOT");
            std::env::remove_var("BASE_DIR");
        }
        let result = resolve_media_root();
        restore_media_root();
        assert_eq!(result, format!("{}/media", current_dir_str()));
        assert!(
            std::path::Path::new(&result).is_absolute(),
            "fallback path should be absolute: {result}"
        );
    }
}
