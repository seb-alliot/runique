use anyhow::Result;

use super::refuse_if_any;
use crate::migration::utils::treat::destructive::treat::DestructiveItem;

/// Refuses the run when it holds destructive elements, unless `force`: each
/// shown on its line.
pub(crate) fn check_destructive(items: &[DestructiveItem], force: bool) -> Result<()> {
    let lines: Vec<String> = items.iter().map(DestructiveItem::to_string).collect();
    refuse_if_any(
        &lines,
        runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_DETECTED,
        runique_i18n::keys::cli::makemigrations::error::DESTRUCTIVE_REQUIRE_FORCE,
        force,
    )
}
