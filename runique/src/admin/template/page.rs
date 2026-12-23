//! The pages of the admin.
use crate::auth::constants::resource_key::GROUPES;

/// A page of the admin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Login,
    Dashboard,
    List,
    Create,
    Edit,
    Detail,
    History,
    HistoryDiff,
    Rights,
    Transfer,
}

impl Page {
    pub const ALL: [Page; 10] = [
        Page::Login,
        Page::Dashboard,
        Page::List,
        Page::Create,
        Page::Edit,
        Page::Detail,
        Page::History,
        Page::HistoryDiff,
        Page::Rights,
        Page::Transfer,
    ];

    /// The template it renders.
    pub(crate) fn template(self) -> &'static str {
        match self {
            Page::Login => "admin/login.html",
            Page::Dashboard => "admin/dashboard.html",
            Page::List => "admin/list.html",
            Page::Create => "admin/create.html",
            Page::Edit => "admin/edit.html",
            Page::Detail => "admin/detail.html",
            Page::History => "admin/history.html",
            Page::HistoryDiff => "admin/history_diff.html",
            Page::Rights => "admin/rights.html",
            Page::Transfer => "admin/transfer.html",
        }
    }

    /// Whether it is about one model: what that model changed shows on it.
    pub(crate) fn per_model(self) -> bool {
        !matches!(
            self,
            Page::Login | Page::Dashboard | Page::History | Page::HistoryDiff
        )
    }

    /// Whether the model `key` has this page; `accounts` is the key of the
    /// accounts.
    pub(crate) fn is_of(self, key: &str, accounts: &str) -> bool {
        match self {
            Page::Rights => key == accounts || key == GROUPES,
            Page::Transfer => key == GROUPES,
            _ => self.per_model(),
        }
    }

    /// The sections of the translations its handler gives it.
    pub(crate) fn message_sections(self) -> &'static [&'static str] {
        match self {
            Page::Login => &["login"],
            Page::Dashboard => &["base", "dashboard"],
            Page::List => &["base", "list"],
            Page::Create => &["base", "create"],
            Page::Edit => &["base", "edit"],
            Page::Detail => &["base", "detail", "list"],
            Page::History | Page::HistoryDiff => &["base", "history"],
            Page::Rights => &["base", "rights"],
            Page::Transfer => &["base", "transfer"],
        }
    }
}
