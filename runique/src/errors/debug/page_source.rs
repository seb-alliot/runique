//! What the debug error page reads from the project itself: the source of a
//! template, and the name and version of the application.
use std::path::{Component, Path};

use crate::templates::constants::TEMPLATE_EXTENSIONS;

/// Reads a template's raw source from the template directories (`TEMPLATES_DIR`),
/// returning `None` if no directory holds a readable file of that name.
pub fn read_template_source(template_name: &str, templates_dirs: &[String]) -> Option<String> {
    // The name can come from a request (a template picked by a slug): only a
    // plain relative path inside a template directory is read, never `../` nor
    // an absolute one, which the debug page would otherwise show (`../../.env`).
    let relative = Path::new(template_name);
    if !relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        return None;
    }
    // Only what the loader reads (`**/*.html`, `**/*.xml`): a `.env` or a
    // `notes.txt` beside the templates, or behind a link, is never shown.
    if !relative
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| TEMPLATE_EXTENSIONS.contains(&ext))
    {
        return None;
    }
    // Last directory first: the loader adds them in order and Tera keeps the
    // last template of a name, so that is the one that was rendered.
    // An empty directory would read from the working directory (`.env`):
    // `templates_dir` is a public field, set without `from_env` too.
    templates_dirs
        .iter()
        .rev()
        .filter(|dir| !dir.is_empty())
        .find_map(|dir| std::fs::read_to_string(Path::new(dir).join(relative)).ok())
}

/// The developer's package name and version, read from the `Cargo.toml` in
/// `base_dir`. Runique can't know them at compile time (its own `env!` gives
/// Runique's version), so the debug page reads the project on disk. Only the
/// debug page calls it: production never reads the manifest.
#[must_use]
pub fn app_package(base_dir: &str) -> (Option<String>, Option<String>) {
    let dir = Path::new(base_dir);
    let Some(manifest) = read_manifest(&dir.join("Cargo.toml")) else {
        return (None, None);
    };
    let Some(package) = manifest.get("package") else {
        return (None, None);
    };
    let name = package
        .get("name")
        .and_then(toml::Value::as_str)
        .map(str::to_string);
    let version = match package.get("version") {
        Some(toml::Value::String(v)) => Some(v.clone()),
        // `version.workspace = true`: the value sits in the workspace manifest.
        Some(v) if v.get("workspace").and_then(toml::Value::as_bool) == Some(true) => {
            workspace_version(dir)
        }
        _ => None,
    };
    (name, version)
}

fn workspace_version(dir: &Path) -> Option<String> {
    let dir = dir.canonicalize().ok()?;
    dir.ancestors().find_map(|d| {
        read_manifest(&d.join("Cargo.toml"))?
            .get("workspace")?
            .get("package")?
            .get("version")?
            .as_str()
            .map(str::to_string)
    })
}

fn read_manifest(path: &Path) -> Option<toml::Table> {
    std::fs::read_to_string(path).ok()?.parse().ok()
}
