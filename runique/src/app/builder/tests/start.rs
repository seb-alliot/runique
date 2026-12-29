use std::{
    fs,
    path::{Path, PathBuf},
};

use serial_test::serial;
use tracing_test::traced_test;

use super::load_project_locales;
use crate::translation::{
    Lang,
    keys::framework::build::log::{LOCALES_MISSING, LOCALES_PLACEHOLDERS, LOCALES_UNKNOWN},
    load_project, t, tf,
};

/// A project's `locales/` folder, named by `LOCALES_DIR` for the test and
/// removed after it, Runique's languages put back. The environment and
/// the languages are the process's: every test using it is `#[serial]`.
struct Project(PathBuf);

impl Project {
    fn with(files: &[(&str, &str)]) -> Self {
        let root = crate::test_support::test_dir("locales");
        for (path, content) in files {
            let file = root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, content).unwrap();
        }
        // SAFETY: only `#[serial]` tests touch it.
        unsafe { std::env::set_var("LOCALES_DIR", &root) };
        Self(root)
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        // SAFETY: see `with`.
        unsafe { std::env::remove_var("LOCALES_DIR") };
        let _ = load_project(Path::new("/nonexistent/runique/locales"));
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// `fr` answers one message of Runique with a parameter it doesn't have,
/// and one key Runique doesn't know: reported, no language is missing.
const MISSPELT_FRENCH: (&str, &str) = (
    "fr/framework/build.json",
    r#"{ "log": { "url_registry": "x {}", "no_such_key": "x" } }"#,
);
const UNKNOWN_KEY: &str = "framework.build.log.no_such_key";
const MISMATCHED_KEY: &str = "framework.build.log.url_registry";

#[traced_test]
#[test]
#[serial]
fn an_unknown_key_and_a_wrong_parameter_count_are_warned() {
    let _project = Project::with(&[MISSPELT_FRENCH]);
    load_project_locales(None).unwrap();
    assert!(logs_contain(&tf(LOCALES_UNKNOWN, &["fr", UNKNOWN_KEY])));
    assert!(logs_contain(&tf(
        LOCALES_PLACEHOLDERS,
        &["fr", MISMATCHED_KEY]
    )));
    // `fr` is a language Runique ships: nothing of it is missing.
    assert!(!logs_contain(&tf(LOCALES_MISSING, &["fr", "0", ""])));
}

/// A new language translating nothing of Runique's: its missing messages
/// are counted by subject, and nothing else is reported.
#[traced_test]
#[test]
#[serial]
fn a_new_language_is_warned_for_what_it_misses_only() {
    let _project = Project::with(&[("qq/shop.json", r#"{ "title": "Shop" }"#)]);
    load_project_locales(None).unwrap();
    let prefix = t(LOCALES_MISSING);
    let prefix = prefix.split("{}").next().unwrap_or_default();
    assert!(logs_contain(&format!("{prefix}qq")));
    assert!(logs_contain("framework: "));
    assert!(!logs_contain(&tf(LOCALES_UNKNOWN, &["qq", ""])));
    assert!(!logs_contain(&tf(LOCALES_PLACEHOLDERS, &["qq", ""])));
}

#[traced_test]
#[test]
#[serial]
fn a_project_without_a_folder_warns_of_nothing() {
    let project = Project::with(&[]);
    fs::remove_dir_all(&project.0).unwrap();
    load_project_locales(None).unwrap();
    assert!(!logs_contain(&tf(LOCALES_MISSING, &["fr", "0", ""])));
    assert!(!logs_contain(&tf(LOCALES_UNKNOWN, &["fr", ""])));
    assert!(!logs_contain(&tf(LOCALES_PLACEHOLDERS, &["fr", ""])));
    assert!(!logs_contain("framework: "));
}

#[test]
#[serial]
fn a_language_no_one_loaded_stops_the_start() {
    let _project = Project::with(&[("qq/shop.json", r#"{ "title": "Shop" }"#)]);
    let refusal = load_project_locales(Some("zz")).unwrap_err().to_string();
    assert!(refusal.contains("zz"), "{refusal}");
    // The project's own language is loaded by then: it is one of those listed.
    assert!(refusal.contains("qq"), "{refusal}");
    assert!(Lang::find("zz").is_none());
}

#[test]
#[serial]
fn a_folder_that_is_no_language_stops_the_start() {
    let project = Project::with(&[("x/shop.json", r#"{ "title": "Shop" }"#)]);
    let refusal = load_project_locales(None).unwrap_err().to_string();
    assert!(
        refusal.contains(&project.0.join("x").display().to_string()),
        "{refusal}"
    );
}
