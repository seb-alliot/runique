//! The translations a project brings: its own `locales/` folder, one folder
//! per language as Runique's.
//!
//! A folder named after one of Runique's languages adds to it: a message of
//! the same key takes the place of Runique's (a file at the same path,
//! `framework/forms.json`), a subject of the project's own (`shop.json`, at
//! the root of the language's folder) gives it its keys (`shop.title`). A
//! folder of another name is a language Runique doesn't ship, described by
//! its `lang.json`.
//!
//! The folder is read once, when the application or the command starts.
mod check_messages;
mod language_folder;
mod load_project;
mod load_report;
mod locale_error;
pub use load_project::{DEFAULT_DIR, load_project, project_dir};
pub use load_report::{LanguageReport, ProjectReport};
pub use locale_error::LocaleError;
