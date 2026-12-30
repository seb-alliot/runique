use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::utils::Refusal;

/// What `parse` reads in the file `path`; `None` when the file can't be read
/// or doesn't parse, the reason noted in `unreadable`: `invalid` is the
/// message of a file that doesn't parse.
pub(super) fn parse_file<T>(
    path: &Path,
    invalid: &'static str,
    parse: impl FnOnce(&str) -> Result<T>,
    unreadable: &mut Vec<anyhow::Error>,
) -> Option<T> {
    let about = |key| Refusal::new(key, [path.display()]).about_file(path.display());
    let parsed = fs::read_to_string(path)
        .with_context(|| about(runique_i18n::keys::cli::makemigrations::error::CANNOT_READ_FILE))
        .and_then(|source| parse(&source).with_context(|| about(invalid)));
    match parsed {
        Ok(parsed) => Some(parsed),
        Err(reason) => {
            unreadable.push(reason);
            None
        }
    }
}
