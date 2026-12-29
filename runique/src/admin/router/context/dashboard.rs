//! The dashboard.
use serde::Serialize;

/// A model on the dashboard.
#[derive(Serialize)]
pub struct ResourceCard {
    pub key: String,
    pub title: String,
    pub list_url: String,
    /// Its rows in the account's reach; `None` when they couldn't be counted.
    pub count: Option<i64>,
}

/// `admin/dashboard.html`.
#[derive(Serialize)]
pub struct DashboardContext {
    /// `"dashboard"`.
    pub current_page: &'static str,
    /// The menu's models.
    pub cards: Vec<ResourceCard>,
    pub my_groups: Vec<MyGroup>,
}

/// One of the signed-in account's groups, on the dashboard.
#[derive(Serialize)]
pub struct MyGroup {
    pub name: String,
    pub staff: bool,
    /// What it lets the account do, table by table; empty when nothing.
    pub rights: Vec<MyGroupRight>,
}

/// A table a group opens, and its rights, comma-separated.
#[derive(Serialize)]
pub struct MyGroupRight {
    pub table: String,
    pub rights: String,
}
