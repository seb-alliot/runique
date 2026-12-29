//! The files of a project that replaced a template of the admin by having its
//! name: they no longer do, and each is refused with the key to use instead.
use std::path::Path;

use runique_i18n::keys::framework::build::error;

use crate::{
    component::{
        ComponentKey, key_of,
        keys::admin::{Block, Component},
    },
    config::RuniqueConfig,
    translation::tf,
};

/// The key of `key`, as the project writes it.
fn named(key: impl ComponentKey) -> &'static str {
    key_of(&key.component())
}

/// Each template a project could replace by a file, and what replaces it now:
/// the pages, for the block that makes most of them, then the blocks they were
/// made of.
fn replaced() -> Vec<(&'static str, &'static str)> {
    vec![
        ("admin/blocks/layout/sidebar.html", named(Block::Navbar)),
        (
            "admin/blocks/layout/topbar_actions.html",
            named(Block::Topbar),
        ),
        ("admin/blocks/list/search.html", named(Block::ListSearch)),
        ("admin/blocks/list/bulk.html", named(Block::ListBulk)),
        ("admin/blocks/list/table.html", named(Block::ListTable)),
        (
            "admin/blocks/list/pagination.html",
            named(Block::ListPagination),
        ),
        ("admin/blocks/list/filters.html", named(Block::ListFilters)),
        ("admin/blocks/list/pager.html", named(Component::Pager)),
        (
            "admin/blocks/list/pager_size.html",
            named(Component::PageSize),
        ),
        (
            "admin/blocks/detail/actions.html",
            named(Block::DetailActions),
        ),
        (
            "admin/blocks/detail/fields.html",
            named(Block::DetailFields),
        ),
        (
            "admin/blocks/detail/groups.html",
            named(Block::DetailGroups),
        ),
        (
            "admin/blocks/detail/transfer.html",
            named(Block::DetailTransfer),
        ),
        (
            "admin/blocks/dashboard/table.html",
            named(Block::DashboardResources),
        ),
        (
            "admin/blocks/dashboard/my_groups.html",
            named(Block::DashboardGroups),
        ),
        (
            "admin/blocks/form/fields.html",
            named(Component::FormFields),
        ),
        (
            "admin/blocks/form/actions.html",
            named(Component::FormActions),
        ),
        (
            "admin/blocks/history/action_badge.html",
            named(Component::ActionBadge),
        ),
        (
            "admin/blocks/history/filters.html",
            named(Block::HistoryFilters),
        ),
        (
            "admin/blocks/history/table.html",
            named(Block::HistoryTable),
        ),
        ("admin/blocks/rights/table.html", named(Block::RightsTable)),
        ("admin/blocks/common/kebab.html", named(Component::RowMenu)),
        ("admin/login.html", named(Block::Login)),
        ("admin/dashboard.html", named(Block::DashboardResources)),
        ("admin/list.html", named(Block::ListTable)),
        ("admin/list_partial.html", named(Block::ListTable)),
        ("admin/create.html", named(Block::Form)),
        ("admin/edit.html", named(Block::Form)),
        ("admin/detail.html", named(Block::DetailFields)),
        ("admin/history.html", named(Block::HistoryTable)),
        ("admin/history_diff.html", named(Block::HistoryChanges)),
        ("admin/rights.html", named(Block::RightsGrid)),
        ("admin/transfer.html", named(Block::Transfer)),
        (
            "admin/reset_password_email.html",
            named(Component::EmailReset),
        ),
        (
            "admin/user_created_email.html",
            named(Component::EmailWelcome),
        ),
        ("admin/admin_template.html", named(Block::Navbar)),
        ("admin_base.html", named(Block::Navbar)),
    ]
}

/// Refuses the first file of the project that has the name of a template of
/// the admin. Only asked when the project has the admin: without it, the name
/// is free.
pub(crate) fn check_files(config: &RuniqueConfig) -> Result<(), String> {
    for (name, key) in replaced() {
        for folder in &config.static_files.templates_dir {
            let path = Path::new(folder).join(name);
            if path.is_file() {
                let path = path.display().to_string();
                return Err(tf(error::ADMIN_FILE_REPLACED, &[path.as_str(), name, key]));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "tests/closed.rs"]
mod tests;
