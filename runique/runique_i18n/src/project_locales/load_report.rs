//! What was loaded: the languages, their messages, what they lack.
use std::path::PathBuf;

/// What was found for one language of the project's folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LanguageReport {
    pub code: String,
    /// A language Runique doesn't ship.
    pub new: bool,
    /// How many messages the folder holds.
    pub messages: usize,
    /// For a new language: Runique's messages it doesn't translate, counted
    /// by folder (`framework`, `admin`, `cli`, `crates`). They are shown in
    /// the language it falls back on.
    pub missing: Vec<(String, usize)>,
    /// Keys written under one of Runique's folders that Runique doesn't
    /// have: nothing asks for them, almost always a misspelt key.
    pub unknown: Vec<String>,
    /// Messages replacing one of Runique's with another number of `{}`:
    /// a parameter would be dropped, or left unfilled.
    pub mismatched: Vec<String>,
    /// The files read for it, its `lang.json` included.
    pub files: Vec<PathBuf>,
}

/// What a project's folder held, language by language, in the order of their
/// codes. Empty when the project has no folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ProjectReport {
    pub languages: Vec<LanguageReport>,
}
