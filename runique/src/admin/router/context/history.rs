//! The history pages.
use serde::Serialize;

use super::pager::Pager;

/// One history entry as the pages show it.
#[derive(Serialize)]
pub struct HistoryRow {
    pub id: i64,
    /// `YYYY-MM-DD HH:MM:SS`, UTC.
    pub created_at: String,
    pub username: String,
    pub resource_key: String,
    /// The model's name in the admin.
    pub resource_title: String,
    /// The row's key when the action happened.
    pub object_pk: String,
    /// The row's label then, when its column is readable; else none.
    pub object_label: Option<String>,
    /// One of `HistoryFilters::actions`.
    pub action: String,
    /// Whether the entry kept changes the account may read.
    pub has_changes: bool,
    pub links: HistoryLinks,
}

/// An entry's links.
#[derive(Serialize)]
pub struct HistoryLinks {
    /// The history of its account.
    pub user: String,
    /// The history of its row.
    pub object: String,
    /// Its changes, when it kept some the account may read.
    pub entry: Option<String>,
}

/// One changed column of an entry.
#[derive(Serialize)]
pub struct HistoryChange {
    pub column: String,
    pub old: String,
    pub new: String,
}

/// A model the history can be filtered on.
#[derive(Serialize, Clone)]
pub struct HistoryResource {
    pub key: &'static str,
    pub title: String,
}

/// The history's filters, and those applied, empty when not.
#[derive(Serialize)]
pub struct HistoryFilters {
    /// The whole history: where the filters post, and their reset.
    pub history_url: String,
    /// The models whose history this account reads.
    pub resources: Vec<HistoryResource>,
    /// `(value, label)` of every action the history keeps.
    pub actions: Vec<(&'static str, String)>,
    pub resource: String,
    pub object: String,
    pub action: String,
    /// An account's username.
    pub user: String,
    /// One of them is applied.
    pub active: bool,
}

/// `admin/history.html`.
#[derive(Serialize)]
pub struct HistoryContext {
    /// `"history"`.
    pub current_page: &'static str,
    /// The whole history: where the filters post, and their reset.
    pub history_url: String,
    /// The newest first.
    pub entries: Vec<HistoryRow>,
    pub filters: HistoryFilters,
    pub pager: Pager,
}

/// `admin/history_diff.html`.
#[derive(Serialize)]
pub struct HistoryEntryContext {
    /// `"history"`.
    pub current_page: &'static str,
    pub history_url: String,
    pub entry: HistoryRow,
    /// Its readable changed columns.
    pub changes: Vec<HistoryChange>,
}
