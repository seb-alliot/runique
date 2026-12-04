//! The language the macros take from the crate they compile: its own `.env`,
//! a different one in each test, and its own `locales/`.
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
};

use runique_i18n::{Lang, keys};

use super::crate_language;

/// `crate_language` loads the crate's `locales/` into the one registry of the
/// process: the tests take turns.
static REGISTRY: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    REGISTRY
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A crate's folder of its own under the temporary folder, gone with the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("derive_form_lang_{}_{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn write(&self, file: &str, text: &str) -> PathBuf {
        let path = self.0.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A crate with Hindi in its `locales/`, a language Runique doesn't ship.
fn with_hindi(folder: &Folder) -> Vec<PathBuf> {
    vec![
        folder.write(
            "locales/hi/lang.json",
            r#"{ "name": "हिन्दी", "fallback": "en" }"#,
        ),
        folder.write(
            "locales/hi/framework/forms.json",
            r#"{ "error": { "required": "यह फ़ील्ड आवश्यक है" } }"#,
        ),
    ]
}

#[test]
fn each_language_of_runique_is_read_from_the_crate_env() {
    let _turn = one_at_a_time();
    let languages = [
        ("fr_FR.UTF-8", "fr"),
        ("en_US.UTF-8", "en"),
        ("de_DE.UTF-8", "de"),
        ("es_ES.UTF-8", "es"),
        ("it_IT.UTF-8", "it"),
        ("pt_BR.UTF-8", "pt"),
        ("ja_JP.UTF-8", "ja"),
        ("ru_RU.UTF-8", "ru"),
        ("zh_CN.UTF-8", "zh"),
    ];
    let mut messages = Vec::new();
    for (written, code) in languages {
        let folder = Folder::new(code);
        folder.write(
            ".env",
            &format!("DATABASE_URL=sqlite://db.sqlite3\nLANG={written}\n"),
        );

        let (lang, _) = crate_language(folder.path());

        let lang = lang.unwrap_or_else(|| panic!("{written}: no language read"));
        assert_eq!(lang.code(), code, "{written}");
        messages.push(
            lang.get(keys::crates::dsl::error::SIZE_TOO_LARGE)
                .into_owned(),
        );
    }
    // One message, nine languages: nine texts.
    let mut different = messages.clone();
    different.sort();
    different.dedup();
    assert_eq!(different.len(), languages.len(), "{messages:?}");
}

#[test]
fn a_language_nobody_has_is_english() {
    let _turn = one_at_a_time();
    let folder = Folder::new("unknown");
    folder.write(".env", "LANG=hi_IN.UTF-8\n");

    let (lang, _) = crate_language(folder.path());

    assert_eq!(lang, Some(Lang::En));
}

#[test]
fn a_language_of_the_crate_locales_is_found() {
    let _turn = one_at_a_time();
    let folder = Folder::new("project");
    with_hindi(&folder);
    folder.write(".env", "LANG=hi\n");

    let (lang, _) = crate_language(folder.path());

    let lang = lang.expect("the crate's language");
    assert_eq!(lang.code(), "hi");
    assert_ne!(lang, Lang::En);
    assert_eq!(
        lang.get(keys::framework::forms::error::REQUIRED),
        "यह फ़ील्ड आवश्यक है"
    );
}

#[test]
fn the_same_language_without_the_crate_locales_is_english() {
    let _turn = one_at_a_time();
    let folder = Folder::new("project_without_locales");
    folder.write(".env", "LANG=hi\n");

    let (lang, _) = crate_language(folder.path());

    assert_eq!(lang, Some(Lang::En));
}

#[test]
fn lang_comes_before_lc_all() {
    let _turn = one_at_a_time();
    let folder = Folder::new("priority");
    folder.write(".env", "LC_ALL=de_DE.UTF-8\nLANG=fr_FR.UTF-8\n");

    let (lang, _) = crate_language(folder.path());

    assert_eq!(lang.map(|l| l.code()), Some("fr"));
}

#[test]
fn lc_all_counts_when_lang_is_not_set() {
    let _turn = one_at_a_time();
    let folder = Folder::new("lc_all");
    folder.write(".env", "LC_ALL=de_DE.UTF-8\n");

    let (lang, _) = crate_language(folder.path());

    assert_eq!(lang.map(|l| l.code()), Some("de"));
}

#[test]
fn an_env_without_a_language_gives_none() {
    let _turn = one_at_a_time();
    let folder = Folder::new("no_lang");
    let env = folder.write(".env", "DATABASE_URL=sqlite://db.sqlite3\n");

    let (lang, read) = crate_language(folder.path());

    assert_eq!(lang, None);
    assert_eq!(read, vec![env]);
}

#[test]
fn a_crate_without_env_gives_none_and_reads_nothing() {
    let _turn = one_at_a_time();
    let folder = Folder::new("nothing");

    let (lang, read) = crate_language(folder.path());

    assert_eq!(lang, None);
    assert!(read.is_empty(), "{read:?}");
}

#[test]
fn the_env_of_a_parent_folder_is_never_read() {
    let _turn = one_at_a_time();
    let workspace = Folder::new("workspace");
    workspace.write(".env", "LANG=fr_FR.UTF-8\n");
    let member = workspace.path().join("member");
    fs::create_dir_all(&member).unwrap();

    let (lang, read) = crate_language(&member);

    assert_eq!(lang, None);
    assert!(read.is_empty(), "{read:?}");
}

#[test]
fn every_file_read_is_given_back() {
    let _turn = one_at_a_time();
    let folder = Folder::new("files");
    let mut written = with_hindi(&folder);
    written.push(folder.write(".env", "LANG=hi\n"));

    let (_, mut read) = crate_language(folder.path());

    read.sort();
    written.sort();
    assert_eq!(read, written);
}
