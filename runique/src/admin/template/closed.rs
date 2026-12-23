//! The files of a project that replaced a template of the admin by having its
//! name: they no longer do, and each is refused with the key to use instead.
use std::path::Path;

use runique_i18n::keys::framework::build::error;

use crate::{
    component::{
        ComponentKey,
        admin::{Block, Component},
        key_of,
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
mod tests {
    use super::*;
    use crate::templates::constants::ADMIN_TEMPLATES;

    #[test]
    fn every_template_of_the_admin_says_what_replaces_it() {
        let replaced = replaced();
        for (name, _) in ADMIN_TEMPLATES {
            assert!(replaced.iter().any(|(known, _)| known == name), "{name}");
        }
    }

    #[test]
    fn a_file_with_the_name_of_a_template_is_refused_with_its_key() {
        let folder = std::env::temp_dir().join(format!("rq_closed_{}", uuid::Uuid::new_v4()));
        let mut config = RuniqueConfig::default();
        config.static_files.templates_dir = vec![folder.to_string_lossy().into_owned()];
        let write = |name: &str| {
            let path = folder.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, "x").unwrap();
            path
        };
        write("admin/blocks/list/mine.html");
        write("admin/my_page.html");
        assert_eq!(check_files(&config), Ok(()));
        for (name, key) in [
            ("admin/list.html", "Block::ListTable"),
            ("admin_base.html", "Block::Navbar"),
            ("admin/blocks/common/kebab.html", "Component::RowMenu"),
        ] {
            let path = write(name);
            let refusal = check_files(&config).unwrap_err();
            std::fs::remove_file(path).unwrap();
            assert!(refusal.contains(name) && refusal.contains(key), "{refusal}");
        }
        let _ = std::fs::remove_dir_all(&folder);
    }
}
