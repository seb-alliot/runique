//! The folder of one language: its `lang.json` and its messages.
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use serde_json::{Map, Value};

use super::locale_error::LocaleError;
use crate::{
    keys,
    language::{Fiche, insert_at, t},
};

/// The language folders of `dir`, by code, sorted. Files at that level are
/// not languages: left alone.
pub(super) fn language_folders(dir: &Path) -> Result<Vec<(String, PathBuf)>, LocaleError> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut folders = Vec::new();
    for path in entries(dir)? {
        if !path.is_dir() {
            continue;
        }
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        // `nl-NL` and `nl_NL` are the language `nl`: only the first part counts.
        let written = name.replace('_', "-").to_lowercase();
        if !is_language_code(&written) {
            return Err(LocaleError::NotALanguage { path });
        }
        let code = written.split('-').next().unwrap_or(&written).to_string();
        if folders.iter().any(|(taken, _)| *taken == code) {
            return Err(LocaleError::SameName { name: code });
        }
        folders.push((code, path));
    }
    Ok(folders)
}

/// The entries of a folder, sorted: the same order on every machine.
fn entries(dir: &Path) -> Result<Vec<PathBuf>, LocaleError> {
    let unreadable = |e: std::io::Error| LocaleError::Unreadable {
        path: dir.to_path_buf(),
        reason: e.to_string(),
    };
    let mut paths = std::fs::read_dir(dir)
        .map_err(unreadable)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<Vec<_>, _>>()
        .map_err(unreadable)?;
    paths.sort();
    Ok(paths)
}

/// A code as a folder is named: lowercase letters and digits in parts joined
/// by `-`, a letter first (`fr`, `pt-br`, `zh-hant`). Never a path.
fn is_language_code(name: &str) -> bool {
    (2..=16).contains(&name.len())
        && name.starts_with(|c: char| c.is_ascii_lowercase())
        && name.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        })
}

/// What a language folder holds: its messages as one tree, its `lang.json`
/// if it has one, and every file read for it.
pub(super) struct LanguageFolder {
    pub(super) tree: Map<String, Value>,
    pub(super) fiche: Option<Fiche>,
    pub(super) files: Vec<PathBuf>,
}

/// Reads a language folder. A folder inside it is one more level of the keys.
pub(super) fn read_language(folder: &Path) -> Result<LanguageFolder, LocaleError> {
    let mut tree = Map::new();
    let mut fiche = None;
    let mut files = Vec::new();
    for (parts, path) in json_files(folder, folder)? {
        files.push(path.clone());
        let text = std::fs::read_to_string(&path).map_err(|e| LocaleError::Unreadable {
            path: path.clone(),
            reason: e.to_string(),
        })?;
        let invalid = |reason: String| LocaleError::Invalid {
            path: path.clone(),
            reason,
        };
        if parts == ["lang"] {
            fiche = Some(Fiche::parse(&text).map_err(|e| invalid(e.message()))?);
            continue;
        }
        let json: Value = serde_json::from_str(&text).map_err(|e| invalid(e.to_string()))?;
        if !json.is_object() {
            return Err(invalid(
                t(keys::crates::locales::error::EXPECTED_OBJECT).into_owned(),
            ));
        }
        only_text(&json, &mut Vec::new(), &path)?;
        let parts: Vec<&str> = parts.iter().map(String::as_str).collect();
        insert_at(&mut tree, &parts, json);
    }
    Ok(LanguageFolder { tree, fiche, files })
}

/// Every `.json` file under `dir`, with its path from `root` as the parts of
/// a key (`admin/login.json` is `admin`, `login`). Other files are left alone.
fn json_files(root: &Path, dir: &Path) -> Result<Vec<(Vec<String>, PathBuf)>, LocaleError> {
    let mut files = Vec::new();
    for path in entries(dir)? {
        if path.is_dir() {
            files.extend(json_files(root, &path)?);
        } else if path.extension().is_some_and(|ext| ext == "json")
            && let Ok(relative) = path.with_extension("").strip_prefix(root)
        {
            let parts = relative
                .components()
                .map(|part| part.as_os_str().to_string_lossy().into_owned())
                .collect();
            files.push((parts, path));
        }
    }
    Ok(files)
}

/// Refuses a number, a list, a boolean or a `null` where a message is
/// expected: it would be asked for and never found.
fn only_text(json: &Value, key: &mut Vec<String>, path: &Path) -> Result<(), LocaleError> {
    match json {
        Value::String(_) => Ok(()),
        Value::Object(fields) => {
            for (name, value) in fields {
                key.push(name.clone());
                only_text(value, key, path)?;
                key.pop();
            }
            Ok(())
        }
        _ => Err(LocaleError::NotText {
            path: path.to_path_buf(),
            key: key.join("."),
        }),
    }
}

/// Each message of a tree under its dotted key.
pub(super) fn flatten(tree: &Map<String, Value>) -> BTreeMap<String, &str> {
    fn walk<'a>(fields: &'a Map<String, Value>, prefix: &str, out: &mut BTreeMap<String, &'a str>) {
        for (name, value) in fields {
            let key = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}.{name}")
            };
            match value {
                Value::String(text) => {
                    out.insert(key, text);
                }
                Value::Object(inner) => walk(inner, &key, out),
                _ => {}
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(tree, "", &mut out);
    out
}
