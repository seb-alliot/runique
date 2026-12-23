//! The context of each generated page, its fields given to the blocks and the
//! components of the page. A project's own component reads the page's too
//! (`@name`): renaming one is a breaking change, to follow in
//! `PAGE_KEYS` (`admin/template/keys.rs`).
//!
//! Every page also gets what surrounds it ([`Chrome`]), `current_user`, `lang`
//! and its translated texts (`admin_<page>_<key>`).
//!
//! Every link comes built: a page never assembles a URL from a route name
//! or the admin's prefix. A link the account may not follow is `None`, and
//! its button isn't shown; the gate decides again on the page it leads to.
use axum::http::StatusCode;
use serde::Serialize;
use serde_json::Value;
use tera::Context;

use crate::{
    admin::{
        builder::{list::PER_PAGE_OPTIONS, model_admin::OfferedAction},
        router::account::summary::AccountSummary,
    },
    errors::{AppError, ErrorContext},
    http::Request,
    utils::aliases::AppResult,
};

/// The model a page is about.
#[derive(Serialize)]
pub struct ResourceRef {
    /// Its key, the `{resource}` of the URL.
    pub key: &'static str,
    /// Its name in the admin.
    pub title: String,
}

impl ResourceRef {
    pub(crate) fn new(key: &'static str, title: String) -> Self {
        Self { key, title }
    }
}

/// What surrounds every page: the side menu, the top bar, the site's identity.
#[derive(Serialize)]
pub struct Chrome {
    pub admin_prefix: String,
    /// The one the project set, else the admin's own: never empty.
    pub site_title: String,
    pub nav: NavLinks,
    /// The menu's models, the account's rights applied.
    pub resources: Vec<NavResource>,
    /// The key of the page's model, empty when it is about none.
    pub current_resource: String,
    /// Empty until the page gives its own.
    pub current_page: &'static str,
    /// Empty until the page gives its own.
    pub crumbs: Vec<Crumb>,
}

impl Chrome {
    /// Adds it to a page's context.
    pub(crate) fn insert_into(&self, context: &mut Context) {
        let Self {
            admin_prefix,
            site_title,
            nav,
            resources,
            current_resource,
            current_page,
            crumbs,
        } = self;
        context.insert("admin_prefix", admin_prefix);
        context.insert("site_title", site_title);
        context.insert("nav", nav);
        context.insert("resources", resources);
        context.insert("current_resource", current_resource);
        context.insert("current_page", current_page);
        context.insert("crumbs", crumbs);
    }
}

/// A model in the side menu.
#[derive(Serialize)]
pub struct NavResource {
    pub key: String,
    pub title: String,
    pub list_url: String,
}

/// A step of the path to a page, in the top bar.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    /// `None`: the page itself.
    pub href: Option<String>,
}

impl Crumb {
    /// A page above this one.
    pub(crate) fn link(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: Some(href.into()),
        }
    }

    /// The page itself, last.
    pub(crate) fn here(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            href: None,
        }
    }
}

/// The menu's links, on every page (`nav`).
#[derive(Serialize)]
pub struct NavLinks {
    pub dashboard: String,
    /// The history, when the account reads one.
    pub history: Option<String>,
    /// Where the sign-out form posts.
    pub logout: String,
    /// "Back to the site".
    pub site: String,
}

/// A list's own links.
#[derive(Serialize)]
pub struct ResourceLinks {
    pub list: String,
    pub create: Option<String>,
    /// Where the grouped actions' bar posts, when it offers any.
    pub bulk: Option<String>,
    /// On the groups' list, the shortcut to their rights, when the account
    /// may set one.
    pub rights: Option<String>,
}

/// A row's links: its list menu, its detail page's buttons.
#[derive(Serialize)]
pub struct RowLinks {
    /// The row's page: the route the developer declared to replace it, if any.
    pub detail: String,
    pub edit: Option<String>,
    pub delete: Option<String>,
}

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

/// Previous / next arrows and a page-size selector, the same for the list
/// and for each filter group (`admin.component.pager` and
/// `admin.component.page_size`). The links come built, every other parameter
/// of the page kept.
#[derive(Serialize, Clone)]
pub struct Pager {
    pub page: u64,
    /// Known for the list (from its total); `None` for a filter group, which
    /// only knows whether a next page exists.
    pub page_count: Option<u64>,
    /// `?…` of the previous page, `None` on the first.
    pub prev_qs: Option<String>,
    /// `?…` of the next page, `None` on the last.
    pub next_qs: Option<String>,
    /// Size now in force, and the sizes the selector offers.
    pub size: u64,
    pub size_options: Vec<u64>,
    /// The URL parameter the selector sends (`per_page`, `fsize`).
    pub size_param: String,
    /// The other parameters, sent as hidden inputs with a new size. The
    /// page is left out: a new size starts again from the first page.
    pub keep: Vec<(String, String)>,
}

impl Pager {
    /// The pager of `page` out of `params` (the page's whole query), moving
    /// with `page_param` and resized with `size_param`.
    pub(crate) fn new(
        params: &[(String, String)],
        page_param: &str,
        size_param: &str,
        page: u64,
        page_count: Option<u64>,
        has_next: bool,
        size: u64,
    ) -> Self {
        let at = |n: u64| query_string(params, page_param, &n.to_string());
        let mut size_options = PER_PAGE_OPTIONS.to_vec();
        if !size_options.contains(&size) {
            size_options.push(size);
            size_options.sort_unstable();
        }
        let prev = page_count.map_or(page.saturating_sub(1), |count| {
            page.saturating_sub(1).min(count)
        });
        Self {
            page,
            page_count,
            prev_qs: (page > 1).then(|| at(prev.max(1))),
            next_qs: has_next.then(|| at(page.saturating_add(1))),
            size,
            size_options,
            size_param: size_param.to_string(),
            keep: params
                .iter()
                .filter(|(k, _)| k != page_param && k != size_param)
                .cloned()
                .collect(),
        }
    }
}

/// `?k=v&…` of `params` with `key` set to `value`, every name and value
/// URL-encoded.
fn query_string(params: &[(String, String)], key: &str, value: &str) -> String {
    encoded_query(
        params
            .iter()
            .filter(|(k, _)| k != key)
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(std::iter::once((key, value))),
    )
}

fn encoded_query<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let pairs = pairs
        .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
        .collect::<Vec<_>>()
        .join("&");
    format!("?{pairs}")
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

/// `?…` of the list with every value of `column` turned off.
pub(crate) fn filter_clear_qs(params: &[(String, String)], column: &str) -> String {
    let name = format!("filter_{column}");
    encoded_query(
        params
            .iter()
            .filter(|(k, _)| k != "page" && *k != name)
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .chain(std::iter::once(("page", "1"))),
    )
}

/// The search field of a list.
#[derive(Serialize)]
pub struct ListSearch {
    pub list_url: String,
    pub search: String,
    /// The rest of the page's query, sent as hidden inputs.
    pub hidden: Vec<(String, String)>,
    /// `?…` of the list without its search.
    pub clear_qs: String,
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
    pub return_qs: String,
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
    pub return_qs: String,
    /// Rows matching, all pages.
    pub total: u64,
    /// Arrows and size selector of the list.
    pub list_pager: Pager,
}

/// The rank an account may be given.
#[derive(Serialize)]
pub struct RankForm {
    pub action: String,
    pub object_id: String,
    /// `(value, label)` of the ranks below the viewer's.
    pub choices: Vec<(&'static str, String)>,
    /// The account's rank now.
    pub current: Option<&'static str>,
}

/// The buttons of a row's page.
#[derive(Serialize)]
pub struct DetailActions {
    pub list_url: String,
    pub edit: Option<String>,
    /// On an account, with the right to update it. The gate decides again,
    /// rank rule included.
    pub reset_password: Option<String>,
    /// The rights grid of an admin or of a group, when the viewer may set it.
    pub rights: Option<String>,
    /// On an account the viewer may give a rank to.
    pub rank: Option<RankForm>,
}

/// A column of a row's page.
#[derive(Serialize)]
pub struct DetailField {
    pub key: &'static str,
    pub label: String,
    /// Null when `secret`.
    pub value: Value,
    /// It holds HTML, shown sanitized.
    pub rich: bool,
    /// A password: the page says there is one, never which.
    pub secret: bool,
}

/// What a row's page shows of it.
#[derive(Serialize)]
pub struct DetailSheet {
    pub object_id: String,
    /// The readable columns in their order, the key out.
    pub fields: Vec<DetailField>,
    /// On an account: its rank and groups.
    pub account: Option<AccountSummary>,
}

/// The groups the viewer manages, ticked when the account belongs.
#[derive(Serialize)]
pub struct Memberships {
    pub action: String,
    /// `(group name, its box)`.
    pub groups: Vec<(String, GridBox)>,
}

/// The responsable of a group.
#[derive(Serialize)]
pub struct TransferChoice {
    /// Who took the group back after a departure.
    pub taken_by: Option<String>,
    /// The transfer page, when the viewer may hand the group over.
    pub action: Option<String>,
    /// `(id, username)` of the accounts it may be handed to.
    pub receivers: Vec<(String, String)>,
}

/// `admin/detail.html`.
#[derive(Serialize)]
pub struct DetailContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"detail"`.
    pub current_page: &'static str,
    /// The row's key, as in the URL.
    pub object_id: String,
    pub actions: DetailActions,
    pub sheet: DetailSheet,
    /// On an account whose groups the viewer manages.
    pub memberships: Option<Memberships>,
    /// On a group waiting for a responsable, or that may be handed over.
    pub transfer: Option<TransferChoice>,
    pub delete_url: Option<String>,
}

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

/// `admin/transfer.html`: what handing a group over does, and its form.
#[derive(Serialize)]
pub struct TransferContext {
    pub resource: ResourceRef,
    /// `"transfer"`.
    pub current_page: &'static str,
    pub list_url: String,
    pub detail_url: String,
    /// Where the confirmation posts.
    pub form_action: String,
    /// The group's name.
    pub group: String,
    /// Its responsable now, and the receiver.
    pub from: String,
    pub to: String,
    pub to_id: String,
    /// The rights at stake: kept, the receiver gets them; not kept, the
    /// members lose them. Empty when the receiver covers the whole group.
    pub lines: Vec<TransferLine>,
    /// The same lines as the gate compares them, sent back with the
    /// confirmation.
    pub shown: String,
}

/// One right at stake in a transfer.
#[derive(Serialize)]
pub struct TransferLine {
    /// Its box.
    pub name: String,
    pub table: String,
    pub right: String,
    /// Ticked at first.
    pub kept: bool,
    /// False for a full right on the groups: lost, never given to an admin.
    pub keepable: bool,
}

/// What the block of the form reads, the same on every form page.
#[derive(Serialize)]
pub struct FormTexts {
    /// Where the form posts.
    pub form_action: String,
    /// Where "cancel" leads: the row on edit, the list on create.
    pub cancel_url: String,
    pub cancel_label: String,
    pub submit_label: String,
    /// Shown when the form has no field.
    pub no_fields_label: String,
}

/// `admin/edit.html`.
#[derive(Serialize)]
pub struct EditContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"edit"`.
    pub current_page: &'static str,
    pub list_url: String,
    /// The row's key, as in the URL.
    pub object_id: String,
    /// The form: `html` (its fields, CSRF and form name included), `errors`,
    /// `form_errors`, `fields`.
    pub form_fields: Value,
    #[serde(flatten)]
    pub texts: FormTexts,
}

/// `admin/create.html`.
#[derive(Serialize)]
pub struct CreateContext {
    pub resource: ResourceRef,
    /// Same as `resource.key`.
    pub resource_key: &'static str,
    /// `"create"`.
    pub current_page: &'static str,
    pub list_url: String,
    /// The form: `html` (its fields, CSRF and form name included), `errors`,
    /// `form_errors`, `fields`.
    pub form_fields: Value,
    #[serde(flatten)]
    pub texts: FormTexts,
}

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

/// The sign-in.
#[derive(Serialize)]
pub struct LoginForm {
    pub action: String,
    /// "Back to the site".
    pub site_url: String,
    /// Why the last one failed.
    pub error: Option<String>,
}

/// `admin/login.html`.
#[derive(Serialize)]
pub struct LoginContext {
    pub admin_prefix: String,
    /// The one the project set, else the admin's own: never empty.
    pub site_title: String,
    pub lang: &'static str,
    pub login: LoginForm,
}

/// Adds `page`'s fields to the request's template context.
pub(crate) fn put<T: Serialize>(req: &mut Request, page: &T) -> AppResult<()> {
    let context = Context::from_serialize(page).map_err(|e| {
        Box::new(AppError::new(ErrorContext::generic(
            StatusCode::INTERNAL_SERVER_ERROR,
            &crate::translation::tf(runique_i18n::keys::admin::common::error::PAGE_CONTEXT, &[e]),
        )))
    })?;
    req.context.extend(context);
    Ok(())
}

/// The path to the page, the page itself last.
pub(crate) fn put_crumbs(req: &mut Request, crumbs: &[Crumb]) {
    req.context.insert("crumbs", crumbs);
}

#[cfg(test)]
mod tests {
    use super::{FilterOption, Pager, filter_clear_qs};
    use crate::utils::owned_pairs;

    #[test]
    fn a_value_turns_on_keeping_the_others() {
        let p = owned_pairs(&[("page", "4"), ("filter_lang", "fr"), ("search", "abc")]);
        let option = FilterOption::new(&p, "lang", "en".to_string());
        assert!(!option.active);
        assert_eq!(
            option.qs,
            "?filter_lang=fr&search=abc&filter_lang=en&page=1"
        );
    }

    #[test]
    fn an_active_value_turns_off_alone() {
        let p = owned_pairs(&[
            ("filter_lang", "fr"),
            ("filter_lang", "en"),
            ("filter_x", "fr"),
        ]);
        let option = FilterOption::new(&p, "lang", "fr".to_string());
        assert!(option.active);
        assert_eq!(option.qs, "?filter_lang=en&filter_x=fr&page=1");
    }

    #[test]
    fn a_filter_is_cleared_alone() {
        let p = owned_pairs(&[
            ("page", "2"),
            ("filter_lang", "fr"),
            ("filter_lang", "en"),
            ("filter_x", "a"),
        ]);
        assert_eq!(filter_clear_qs(&p, "lang"), "?filter_x=a&page=1");
    }

    #[test]
    fn an_option_encodes_its_value() {
        let option = FilterOption::new(&[], "lang", "a b&c".to_string());
        assert_eq!(option.qs, "?filter_lang=a%20b%26c&page=1");
    }

    #[test]
    fn the_first_page_has_no_previous_and_its_next_keeps_the_query() {
        let p = owned_pairs(&[("sort_by", "title"), ("filter_status", "draft")]);
        let pager = Pager::new(&p, "page", "per_page", 1, Some(3), true, 25);
        assert_eq!(pager.prev_qs, None);
        assert_eq!(
            pager.next_qs.as_deref(),
            Some("?sort_by=title&filter_status=draft&page=2")
        );
    }

    #[test]
    fn the_last_page_has_no_next() {
        let p = owned_pairs(&[("page", "3")]);
        let pager = Pager::new(&p, "page", "per_page", 3, Some(3), false, 25);
        assert_eq!(pager.next_qs, None);
        assert_eq!(pager.prev_qs.as_deref(), Some("?page=2"));
    }

    #[test]
    fn a_page_past_the_last_steps_back_onto_the_last() {
        let p = owned_pairs(&[("page", "9")]);
        let pager = Pager::new(&p, "page", "per_page", 9, Some(3), false, 25);
        assert_eq!(pager.prev_qs.as_deref(), Some("?page=3"));
    }

    #[test]
    fn a_filter_group_moves_its_own_page_only() {
        let p = owned_pairs(&[("page", "2"), ("fpage_status", "3"), ("fpage_lang", "2")]);
        let pager = Pager::new(&p, "fpage_status", "fsize", 3, None, true, 10);
        assert_eq!(pager.page_count, None);
        assert_eq!(
            pager.prev_qs.as_deref(),
            Some("?page=2&fpage_lang=2&fpage_status=2")
        );
        assert_eq!(
            pager.next_qs.as_deref(),
            Some("?page=2&fpage_lang=2&fpage_status=4")
        );
    }

    #[test]
    fn a_new_size_keeps_everything_but_the_page_and_the_size() {
        let p = owned_pairs(&[("page", "2"), ("per_page", "50"), ("search", "abc")]);
        let pager = Pager::new(&p, "page", "per_page", 2, Some(4), true, 50);
        assert_eq!(pager.keep, owned_pairs(&[("search", "abc")]));
        assert_eq!(pager.size_param, "per_page");
    }

    #[test]
    fn names_and_values_are_url_encoded() {
        let p = owned_pairs(&[("search", "a b&c=d")]);
        let pager = Pager::new(&p, "page", "per_page", 1, Some(2), true, 25);
        assert_eq!(
            pager.next_qs.as_deref(),
            Some("?search=a%20b%26c%3Dd&page=2")
        );
    }

    #[test]
    fn a_size_outside_the_options_is_offered_too() {
        let pager = Pager::new(&[], "page", "per_page", 1, Some(1), false, 15);
        assert_eq!(pager.size_options, [10, 15, 25, 50, 100]);
    }
}
