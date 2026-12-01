use super::collect_long_identifier_messages;
use crate::migration::{types::Changes, utils::treat::destructive::validate::refuse_if_any};
use anyhow::Result;

pub(crate) fn check_identifier_lengths(all_changes: &[Changes]) -> Result<()> {
    let long_ids = collect_long_identifier_messages(all_changes);
    refuse_if_any(
        &long_ids,
        runique_i18n::keys::cli::makemigrations::error::LONG_IDENTIFIER_DETECTED,
        runique_i18n::keys::cli::makemigrations::error::LONG_IDENTIFIER_RENAME_REQUIRED,
        false,
    )
}
