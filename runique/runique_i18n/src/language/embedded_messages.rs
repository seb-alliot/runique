//! Runique's own messages, embedded in the crate and parsed on first use.
use std::{
    collections::{BTreeMap, HashMap},
    sync::LazyLock,
};

use serde_json::Value;

use super::lang::ENGLISH;

/// The messages on disk: one folder per language, the folders mirroring each
/// other, plus the language's own `lang.json` (its name, its regional
/// variants, the language it falls back on). A language holds four folders,
/// one file per subject in each (`locales/<language>/<folder>/<subject>.json`):
/// `framework`, `admin` (one file per screen), `cli` (one file per command)
/// and `crates` (one file per other crate of Runique). A key is
/// `folder.subject.section.key`: its first two parts name the file.
///
/// Declared once here: a new subject is one more name in the list of its
/// folder, and its file in every language folder (the build fails on a
/// missing one).
macro_rules! locales {
    (
        languages: [$($code:literal),* $(,)?],
        subjects: $subjects:tt,
        folders: $folders:tt $(,)?
    ) => {
        /// The folder of each language, in the order of [`BUILT_IN`].
        pub(super) const CODES: &[&str] = &[$($code,)*];

        /// The `lang.json` of each language.
        pub(super) const FICHES: &[&str] = &[$(include_str!(concat!("../locales/", $code, "/lang.json")),)*];

        /// The dotted start of the keys of each file.
        const THEMES: &[&str] = locales!(@names $subjects $folders);

        /// The files of each language, in the order of [`THEMES`].
        const SOURCES: &[&[&str]] = &[$(locales!(@files $code, $subjects $folders),)*];
    };
    (
        @names
        [$($subject:literal),* $(,)?]
        [$($folder:literal => [$($file:literal),* $(,)?]),* $(,)?]
    ) => {
        &[
            $($subject,)*
            $($(concat!($folder, ".", $file),)*)*
        ]
    };
    (
        @files $code:literal,
        [$($subject:literal),* $(,)?]
        [$($folder:literal => [$($file:literal),* $(,)?]),* $(,)?]
    ) => {
        &[
            $(include_str!(concat!("../locales/", $code, "/", $subject, ".json")),)*
            $($(include_str!(concat!("../locales/", $code, "/", $folder, "/", $file, ".json")),)*)*
        ]
    };
}

locales! {
    languages: ["fr", "en", "it", "es", "de", "pt", "ja", "zh", "ru"],
    subjects: [],
    folders: [
        "admin" => [
            "access", "base", "bulk", "common", "create", "dashboard",
            "delete", "detail", "edit", "history", "list", "log",
            "login", "logout", "rank", "reset_password", "rights", "transfer",
            "user_created",
        ],
        "cli" => [
            "makemigrations", "master", "migrate", "new_project", "recover", "superuser",
            "test_runner",
        ],
        "crates" => ["atomic", "derive_form", "dsl", "locales"],
        "framework" => [
            "app", "auth", "build", "csrf", "database", "debug", "forms", "http", "mailer",
            "middleware", "reset", "runique_test", "server", "session", "subprocess",
        ],
    ],
}

/// Puts `json` in `tree` under `path`: the file `admin/login.json` goes under
/// `admin`, then `login`.
pub(crate) fn insert_at(tree: &mut serde_json::Map<String, Value>, path: &[&str], json: Value) {
    let Some((last, folders)) = path.split_last() else {
        return;
    };
    let mut node = tree;
    for folder in folders {
        node = match node
            .entry((*folder).to_string())
            .or_insert_with(|| Value::Object(serde_json::Map::new()))
        {
            Value::Object(map) => map,
            // A file and a folder of the same name: the file was there first.
            _ => return,
        };
    }
    node.insert((*last).to_string(), json);
}

/// The messages of a language, each under its whole key
/// (`admin.login.label.title`).
pub(crate) type Messages = HashMap<String, String>;

/// Each message of a tree under its dotted key.
pub(crate) fn flatten(tree: serde_json::Map<String, Value>) -> BTreeMap<String, String> {
    fn walk(
        fields: serde_json::Map<String, Value>,
        prefix: &str,
        out: &mut BTreeMap<String, String>,
    ) {
        for (name, value) in fields {
            let key = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}.{name}")
            };
            match value {
                Value::String(text) => {
                    out.entry(key).or_insert(text);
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

/// Every message of one of Runique's languages.
fn base_messages(at: usize) -> Messages {
    let mut tree = serde_json::Map::new();
    for (text, theme) in SOURCES[at].iter().zip(THEMES) {
        let json = serde_json::from_str(text).unwrap_or_else(|e| {
            panic!("Invalid translation file '{}/{theme}.json': {e}", CODES[at])
        });
        let path: Vec<&str> = theme.split('.').collect();
        insert_at(&mut tree, &path, json);
    }
    flatten(tree).into_iter().collect()
}

/// Each language is parsed the first time a message is asked in it. In the
/// order of [`BUILT_IN`].
pub(super) static BASE: [LazyLock<Messages>; 9] = [
    LazyLock::new(|| base_messages(0)),
    LazyLock::new(|| base_messages(1)),
    LazyLock::new(|| base_messages(2)),
    LazyLock::new(|| base_messages(3)),
    LazyLock::new(|| base_messages(4)),
    LazyLock::new(|| base_messages(5)),
    LazyLock::new(|| base_messages(6)),
    LazyLock::new(|| base_messages(7)),
    LazyLock::new(|| base_messages(8)),
];

/// Runique's English messages: what a project's files are checked against.
pub(crate) fn english() -> &'static Messages {
    &BASE[ENGLISH]
}
