//! The list page.
use serde::Serialize;
use serde_json::Value;

use super::{
    chrome::{ResourceLinks, ResourceRef, RowLinks},
    pager::{Pager, encoded_query},
};
use crate::admin::{builder::model_admin::OfferedAction, router::account::summary::AccountSummary};

/// One row of a list.
#[derive(Serialize)]
pub struct ListEntry {
    /// Its key, as in the URL.
    pub id: String,
    /// Its shown columns and its key, by column name.
    pub values: Value,
    pub links: RowLinks,
    /// On a group taken back after a departure: who took it.
    pub taken_by: Option<String>,
    /// On an account: its rank and groups.
    pub account: Option<AccountSummary>,
}

/// One value of a filter group. Its link turns the value on or off, the other
/// values kept, and goes back to the first page of the list.
#[derive(Serialize, Clone)]
pub struct FilterOption {
    pub value: String,
    /// Whether the list is filtered on this value.
    pub active: bool,
    /// `?…` of the list with this value turned on or off.
    pub qs: String,
}

impl FilterOption {
    pub(crate) fn new(params: &[(String, String)], column: &str, value: String) -> Self {
        let name = format!("filter_{column}");
        let is_it = |k: &str, v: &str| k == name && v == value;
        let active = params.iter().any(|(k, v)| is_it(k, v));
        let qs = encoded_query(
            params
                .iter()
                .filter(|(k, v)| k != "page" && !is_it(k, v))
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .chain((!active).then_some((name.as_str(), value.as_str())))
                .chain(std::iter::once(("page", "1"))),
        );
        Self { value, active, qs }
    }
}

/// The search field of a list.
#[derive(Serialize)]
pub struct ListSearch {
    pub list_url: String,
    pub search: String,
    /// The rest of the page's query, sent as hidden inputs.
    pub hidden: Vec<(String, String)>,
    /// `?…` of the list without its search.
    pub clear_search_query: String,
}

/// A column a list shows.
#[derive(Serialize)]
pub struct ListColumn {
    pub key: &'static str,
    pub label: String,
    /// It holds HTML, shown as plain text.
    pub rich: bool,
}

/// A column a list sorts on.
#[derive(Serialize)]
pub struct SortLink {
    pub label: String,
    /// `?…` of the list sorted on it, turned around when it already is.
    pub qs: String,
    pub active: bool,
    pub descending: bool,
}

/// The bar of the checked rows.
#[derive(Serialize)]
pub struct BulkBar {
    /// Where it posts; `None`: nothing to offer, no bar.
    pub action: Option<String>,
    pub actions: Vec<OfferedAction>,
    pub delete: bool,
    /// The list's query, to come back to the same page.
    pub return_query: String,
}

/// The filters of a list.
#[derive(Serialize)]
pub struct FilterPanel {
    /// A model with filters, whose table isn't empty.
    pub shown: bool,
    pub resource_key: &'static str,
    pub list_url: String,
    /// How many columns are filtered, whatever their number of values.
    pub active_count: usize,
    /// How many values a group shows, one selector for all.
    pub size: Option<Pager>,
    /// The filtered columns that hold a value.
    pub groups: Vec<FilterGroup>,
}

/// The values of one filtered column.
#[derive(Serialize)]
pub struct FilterGroup {
    pub column: &'static str,
    pub label: String,
    /// `?…` turning the whole filter off, when it is applied.
    pub clear: Option<String>,
    pub options: Vec<FilterOption>,
    pub pager: Pager,
}

/// `admin/list.html` and its HTMX part `admin/list_partial.html`.
#[derive(Serialize)]
pub struct ListContext {
    pub resource: ResourceRef,
    pub resource_links: ResourceLinks,
    /// `"list"`: the menu entry marked active.
    pub current_page: &'static str,
    pub has_entries: bool,
    /// No row, and neither a search nor a filter to explain it.
    pub table_empty: bool,
    pub list_search: ListSearch,
    pub filters: FilterPanel,
    pub bulk: BulkBar,
    /// The shown columns, in order, key out.
    pub columns: Vec<ListColumn>,
    pub sorts: Vec<SortLink>,
    pub entries: Vec<ListEntry>,
    /// The list's current query (search, sort, filters, page), so an action on
    /// a row comes back to the same page.
    pub return_query: String,
    /// Rows matching, all pages.
    pub total: u64,
    /// Arrows and size selector of the list.
    pub list_pager: Pager,
}
