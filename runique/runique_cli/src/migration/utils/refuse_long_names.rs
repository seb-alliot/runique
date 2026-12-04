use anyhow::Result;
use runique_i18n::keys::cli::makemigrations::error;

use crate::migration::utils::treat::destructive::validate::refuse_if_any;

/// Refuses the run when `lines` names a key or an index whose name is too
/// long for the database, one line each. Never forced: Runique won't guess
/// a shorter name, so something has to be renamed.
pub(crate) fn refuse_long_names(lines: &[String]) -> Result<()> {
    refuse_if_any(
        lines,
        error::LONG_IDENTIFIER_DETECTED,
        error::LONG_IDENTIFIER_RENAME_REQUIRED,
        false,
    )
}
