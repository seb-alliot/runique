//! The key of every message of the framework, as a constant: a key misspelt
//! in the code no longer compiles, and renaming one is done here.
//!
//! One folder per folder of a language (`framework/`, `admin/`, `cli/`,
//! `crates/`), one file per subject, the file of the same name in each language
//! (`locales/<language>/<folder>/<subject>.json`), then one module per section
//! of that file. Written from the English files by `scripts/i18n_keys.py`;
//! the `key_parity` test holds both lists to each other.
pub mod admin;
mod all_keys;
pub mod cli;
pub mod crates;
pub mod framework;

pub use all_keys::ALL;
