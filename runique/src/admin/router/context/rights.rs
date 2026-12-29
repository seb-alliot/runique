//! The rights grid of an admin or a group.
use serde::Serialize;
use serde_json::Value;

use super::chrome::ResourceRef;

/// One right of the grid: its form name, and whether it is ticked.
#[derive(Serialize)]
pub struct GridBox {
    /// The checkbox's `name`, what the page sends back when ticked.
    pub name: String,
    pub ticked: bool,
}

/// One column of a table in the grid.
#[derive(Serialize)]
pub struct GridColumn {
    pub column: &'static str,
    /// `None`: a right the viewer may not give, left out of the grid.
    pub read: Option<GridBox>,
    pub create: Option<GridBox>,
    pub update: Option<GridBox>,
}

/// One table of the grid: its table rights, then its columns.
#[derive(Serialize)]
pub struct GridTable {
    pub key: &'static str,
    pub title: String,
    /// `(label, box)` for create, read, read_own, update, update_own,
    /// delete, delete_own.
    pub table: Vec<(String, GridBox)>,
    pub columns: Vec<GridColumn>,
}

/// On a group's grid, the selector of another one.
#[derive(Serialize)]
pub struct GroupSelect {
    /// Where the group picked is sent (GET, a redirect).
    pub action: String,
    /// `(id, name)` of the groups the viewer may set, by name.
    pub choices: Vec<(String, String)>,
    pub current: String,
    /// The page of the group shown.
    pub sheet_url: String,
}

/// `admin/rights.html`: an admin's own rights, set by a dirigeant.
#[derive(Serialize)]
pub struct RightsContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"rights"`.
    pub current_page: &'static str,
    pub list_url: String,
    /// Where the grid posts.
    pub form_action: String,
    /// The admin's key, as in the URL.
    pub object_id: String,
    pub account_name: String,
    /// Every model of the admin, accounts first.
    pub tables: Vec<GridTable>,
    /// A group's grid (its members' rights) rather than an admin's.
    pub is_group: bool,
    pub group_select: Option<GroupSelect>,
    /// The form's CSRF token and name: `html`.
    pub form_fields: Value,
    /// The account's page.
    pub cancel_url: String,
}
