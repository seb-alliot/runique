use super::refuse_if_any;
use crate::migration::{collect_destructive_messages, types::Changes};
use anyhow::Result;

pub(crate) fn check_destructive(all_changes: &[Changes], force: bool) -> Result<()> {
    // One guard for the whole run: the tables to drop first, then the rest.
    let blocking = collect_destructive_messages(all_changes);
    refuse_if_any(
        &blocking,
        runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_DETECTED,
        runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_REQUIRE_FORCE,
        force,
    )
}
