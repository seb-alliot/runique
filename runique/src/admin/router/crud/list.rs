//! `GET {admin}/{resource}/list`: one page of a model's list.
use std::{collections::HashMap, sync::Arc};

use axum::{
    Extension,
    extract::{Path, Query},
    http::StatusCode,
    response::Response,
};
use sea_orm::DbErr;
use serde_json::Value;

use crate::{
    admin::{
        builder::{
            list::ListQuery,
            model_admin::ListPage,
            registered::{AdminError, RegisteredModel, readable},
            site::AdminSite,
        },
        router::{
            account::summary::account_summaries,
            context::{
                BulkBar, Crumb, FilterGroup, FilterOption, FilterPanel, ListColumn, ListContext,
                ListEntry, ListSearch, Pager, ResourceLinks, ResourceRef, RowLinks, SortLink,
                clear_filter_query, insert_page_fields, put_crumbs,
            },
            page_context::{failure, insert_shared_context, unknown_resource},
            path::AdminPaths,
            permission::rights::managed_groups,
            routes::AdminState,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    aliases::{ADb, AppResult},
    auth::{
        constants::resource_key::GROUPS, gate::account::group_transfer::taken_by,
        permissions::rights::CrudAction, user::current_user::CurrentUser,
    },
    errors::{AppError, ErrorContext},
    http::Request,
    schema::pk_type::Pk,
};

/// The part of the list's page a search, a sort or a filter changes.
const LIST_PARTIAL: &str = "admin/list_partial.html";

pub(crate) async fn list_view(
    Path(resource): Path<String>,
    Extension(site): Extension<Arc<AdminSite>>,
    Extension(admin): Extension<Arc<AdminState>>,
    Extension(user): Extension<CurrentUser>,
    // A list of pairs: a filter sends one name several times.
    Query(params): Query<Vec<(String, String)>>,
    mut req: Request,
) -> AppResult<Response> {
    let Some(model) = site.model(&resource) else {
        return unknown_resource(&resource);
    };
    let query = ListQuery::from_params(params, admin.config.search_max_len);
    let mut page = match model
        .list(
            &req.engine.db,
            &user,
            &query,
            admin.config.page_size,
            admin.config.filter_size,
        )
        .await
    {
        Ok(page) => page,
        Err(error) => return failure(error, &req, &admin).await,
    };
    log_page(&resource, &page, &query);

    let rights = model.rights(&user);
    let navigation = ListNavigation::of(&query, &page);
    let rows = std::mem::take(&mut page.rows);
    let mut entries = list_entries(rows, model, &rights, &admin.paths, &site)?;
    let rights_shortcut =
        match table_extras(&mut entries, model, &user, &req.engine.db, &admin.paths).await {
            Ok(shortcut) => shortcut,
            Err(e) => return failure(AdminError::Db(e), &req, &admin).await,
        };
    let links = resource_links(model.key(), &rights, &page, rights_shortcut, &admin.paths);

    insert_shared_context(&mut req, &admin, &site, &user, model.key(), Page::List);
    insert_admin_messages(&mut req.context, "list");
    put_crumbs(&mut req, &[Crumb::here(model.title())]);
    insert_page_fields(
        &mut req,
        &list_context(model, page, entries, navigation, links, &rights, &query),
    )?;

    // What an htmx request swaps, without the page around it.
    let template = if req.headers.contains_key("hx-request") {
        LIST_PARTIAL
    } else {
        Page::List.template()
    };
    req.render(template)
}

fn log_page(resource: &str, page: &ListPage, query: &ListQuery) {
    crate::log::admin::list(
        resource,
        page.page,
        page.rows.len(),
        page.total,
        query.filters.len(),
        query.search.is_some(),
    );
}

/// Everything the page's links are built from: the query strings of the
/// filters, the sort and the size, and the three kinds of pagers (the list,
/// each filter group, the filter panel's size).
pub(crate) struct ListNavigation {
    filter_query: String,
    active_filters: HashMap<String, Vec<String>>,
    sort_dir: String,
    sort_dir_toggle: &'static str,
    page_size_query: String,
    filter_nav: Vec<(String, String)>,
    filter_navigation_query: String,
    list_pager: Pager,
    filter_pagers: HashMap<&'static str, Pager>,
    filter_size_pager: Option<Pager>,
    filter_values: HashMap<&'static str, Vec<FilterOption>>,
    filter_clear: HashMap<&'static str, String>,
    return_query: String,
}

impl ListNavigation {
    pub(crate) fn of(query: &ListQuery, page: &ListPage) -> Self {
        let page_count = page.total.div_ceil(page.page_size.max(1)).max(1);
        let filter_query: String = query
            .filters
            .iter()
            .map(|(col, value)| {
                format!(
                    "&filter_{}={}",
                    urlencoding::encode(col),
                    urlencoding::encode(value)
                )
            })
            .collect();
        let mut active_filters: HashMap<String, Vec<String>> = HashMap::new();
        for (col, value) in &query.filters {
            active_filters
                .entry(col.clone())
                .or_default()
                .push(value.clone());
        }
        let sort_dir = query.sort_dir.clone().unwrap_or_else(|| "asc".to_string());
        let page_size_query = query
            .per_page
            .map(|n| format!("&per_page={n}"))
            .unwrap_or_default();
        let filter_nav = filter_navigation(query, page);
        let filter_navigation_query: String = filter_nav
            .iter()
            .map(|(k, v)| format!("&{k}={v}"))
            .collect();
        let params = page_query(query, page, &sort_dir, &filter_nav);
        let list_pager = Pager::new(
            &params,
            "page",
            "per_page",
            page.page,
            Some(page_count),
            page.page < page_count,
            page.page_size,
        );
        let filter_clear: HashMap<&'static str, String> = page
            .filters
            .iter()
            .filter(|f| query.filters.iter().any(|(c, _)| c == f.column))
            .map(|f| (f.column, clear_filter_query(&params, f.column)))
            .collect();
        let sort_dir_toggle = if sort_dir == "asc" { "desc" } else { "asc" };
        let return_query = format!(
            "page={}&sort_by={}&sort_dir={}&search={}{filter_query}{page_size_query}{filter_navigation_query}",
            page.page,
            urlencoding::encode(query.sort_by.as_deref().unwrap_or_default()),
            urlencoding::encode(&sort_dir),
            urlencoding::encode(query.search.as_deref().unwrap_or_default()),
        );
        Self {
            filter_query,
            active_filters,
            sort_dir,
            sort_dir_toggle,
            page_size_query,
            filter_nav,
            filter_navigation_query,
            list_pager,
            filter_pagers: filter_pagers(page, &params),
            filter_size_pager: filter_size_pager(page, &params),
            filter_values: filter_options(query, page, &params),
            filter_clear,
            return_query,
        }
    }
}

/// The panel's size from the URL (a size the model or site set isn't pinned
/// in the links, like `per_page`), and the groups moved, read from the
/// list's own filter columns only: a name made up in the URL is never sent back.
fn filter_navigation(query: &ListQuery, page: &ListPage) -> Vec<(String, String)> {
    query
        .filter_size
        .map(|n| ("fsize".to_string(), n.to_string()))
        .into_iter()
        .chain(
            page.filters
                .iter()
                .filter(|f| f.page > 1)
                .map(|f| (format!("fpage_{}", f.column), f.page.to_string())),
        )
        .collect()
}

/// The page's whole query, from which every pager builds its links.
fn page_query(
    query: &ListQuery,
    page: &ListPage,
    sort_dir: &str,
    filter_nav: &[(String, String)],
) -> Vec<(String, String)> {
    let mut params: Vec<(String, String)> = Vec::new();
    if page.page > 1 {
        params.push(("page".into(), page.page.to_string()));
    }
    if let Some(n) = query.per_page {
        params.push(("per_page".into(), n.to_string()));
    }
    if let Some(sort_by) = &query.sort_by {
        params.push(("sort_by".into(), sort_by.clone()));
        params.push(("sort_dir".into(), sort_dir.to_string()));
    }
    if let Some(search) = &query.search {
        params.push(("search".into(), search.clone()));
    }
    for (col, value) in &query.filters {
        params.push((format!("filter_{col}"), value.clone()));
    }
    params.extend(filter_nav.iter().cloned());
    params
}

/// One pager per filter group.
fn filter_pagers(page: &ListPage, params: &[(String, String)]) -> HashMap<&'static str, Pager> {
    page.filters
        .iter()
        .map(|f| {
            let pager = Pager::new(
                params,
                &format!("fpage_{}", f.column),
                "fsize",
                f.page,
                None,
                f.has_next,
                f.size,
            );
            (f.column, pager)
        })
        .collect()
}

/// The panel's one selector. A new size restarts every group from its first
/// page, so none is kept; no parameter is named `fpage_`, nothing to move.
fn filter_size_pager(page: &ListPage, params: &[(String, String)]) -> Option<Pager> {
    let first = page.filters.first()?;
    let unpaged: Vec<(String, String)> = params
        .iter()
        .filter(|(k, _)| !k.starts_with("fpage_"))
        .cloned()
        .collect();
    Some(Pager::new(
        &unpaged, "fpage_", "fsize", 1, None, false, first.size,
    ))
}

/// The values each group offers, an applied one its page doesn't show first.
fn filter_options(
    query: &ListQuery,
    page: &ListPage,
    params: &[(String, String)],
) -> HashMap<&'static str, Vec<FilterOption>> {
    page.filters
        .iter()
        .map(|f| {
            let applied_elsewhere = query
                .filters
                .iter()
                .filter(|(c, v)| c == f.column && !f.values.contains(v))
                .map(|(_, v)| v.clone());
            let options = applied_elsewhere
                .chain(f.values.iter().cloned())
                .map(|value| FilterOption::new(params, f.column, value))
                .collect();
            (f.column, options)
        })
        .collect()
}

/// Each row with its links. Offered on the list's rights; the gate decides
/// on the row's page.
pub(crate) fn list_entries(
    rows: Vec<Value>,
    model: &dyn RegisteredModel,
    rights: &CrudAction,
    paths: &AdminPaths,
    site: &AdminSite,
) -> AppResult<Vec<ListEntry>> {
    let key = model.key();
    let can_edit = rights.can_update || rights.can_update_own;
    let can_delete = rights.can_delete || rights.can_delete_own;
    let mut entries = Vec::with_capacity(rows.len());
    for values in rows {
        let Some(id) = model.row_key(&values) else {
            return Err(Box::new(AppError::new(ErrorContext::generic(
                StatusCode::INTERNAL_SERVER_ERROR,
                &crate::translation::t(runique_i18n::keys::admin::common::error::ROW_WITHOUT_KEY),
            ))));
        };
        let links = RowLinks {
            detail: paths.detail_of(site, key, &id),
            edit: can_edit.then(|| paths.edit_of(key, &id)),
            delete: can_delete.then(|| paths.delete_of(key, &id)),
        };
        entries.push(ListEntry {
            id,
            values,
            links,
            taken_by: None,
            account: None,
        });
    }
    Ok(entries)
}

/// What only some tables add: each account's summary, each group's taker,
/// and on the groups the shortcut to the rights grid.
async fn table_extras(
    entries: &mut [ListEntry],
    model: &dyn RegisteredModel,
    user: &CurrentUser,
    db: &ADb,
    paths: &AdminPaths,
) -> Result<Option<String>, DbErr> {
    if model.is_account_table() {
        let ids: Vec<Pk> = entries.iter().filter_map(|e| e.id.parse().ok()).collect();
        let mut summaries = account_summaries(db, &ids).await?;
        for entry in entries.iter_mut() {
            entry.account = entry.id.parse().ok().and_then(|id| summaries.remove(&id));
        }
    }
    if model.key() != GROUPS {
        return Ok(None);
    }
    let ids: Vec<i32> = entries.iter().filter_map(|e| e.id.parse().ok()).collect();
    let names = taken_by(&ids, db).await?;
    for entry in entries.iter_mut() {
        entry.taken_by = entry.id.parse().ok().and_then(|id| names.get(&id).cloned());
    }
    let groups = managed_groups(user, db).await?;
    Ok((!groups.is_empty()).then(|| paths.group_select.clone()))
}

pub(crate) fn resource_links(
    key: &'static str,
    rights: &CrudAction,
    page: &ListPage,
    rights_shortcut: Option<String>,
    paths: &AdminPaths,
) -> ResourceLinks {
    let can_delete = rights.can_delete || rights.can_delete_own;
    let bulk_offered = !page.actions.is_empty() || can_delete;
    ResourceLinks {
        list: paths.list_of(key),
        create: rights.can_create.then(|| paths.create_of(key)),
        bulk: bulk_offered.then(|| paths.bulk_of(key)),
        rights: rights_shortcut,
    }
}

/// The search field, and what a search keeps of the page's query.
fn list_search(navigation: &ListNavigation, query: &ListQuery, list_url: &str) -> ListSearch {
    let pair = |name: &str, value: &str| (name.to_string(), value.to_string());
    let mut hidden = Vec::new();
    let mut sort = String::new();
    if let Some(sort_by) = query.sort_by.as_deref() {
        hidden.push(pair("sort_by", sort_by));
        sort = sort_query(sort_by, &navigation.sort_dir);
    }
    hidden.push(pair("sort_dir", &navigation.sort_dir));
    if let Some(size) = query.per_page {
        hidden.push(pair("per_page", &size.to_string()));
    }
    hidden.extend(
        query
            .filters
            .iter()
            .map(|(col, value)| (format!("filter_{col}"), value.clone())),
    );
    hidden.extend(navigation.filter_nav.iter().cloned());
    ListSearch {
        list_url: list_url.to_string(),
        search: query.search.clone().unwrap_or_default(),
        hidden,
        clear_search_query: format!(
            "?{sort}{}{}{}",
            navigation.filter_query, navigation.page_size_query, navigation.filter_navigation_query
        ),
    }
}

fn sort_query(column: &str, direction: &str) -> String {
    format!(
        "sort_by={}&sort_dir={}",
        urlencoding::encode(column),
        urlencoding::encode(direction)
    )
}

/// The links of the sortable columns, back to the first page.
fn sort_links(
    model: &dyn RegisteredModel,
    sortable: &[&'static str],
    navigation: &ListNavigation,
    query: &ListQuery,
) -> Vec<SortLink> {
    let search = query
        .search
        .as_deref()
        .map(|s| format!("&search={}", urlencoding::encode(s)))
        .unwrap_or_default();
    sortable
        .iter()
        .map(|column| {
            let active = query.sort_by.as_deref() == Some(*column);
            let direction = if active {
                navigation.sort_dir_toggle
            } else {
                "asc"
            };
            SortLink {
                label: model.column_label(column),
                qs: format!(
                    "?{}{search}{}{}{}&page=1",
                    sort_query(column, direction),
                    navigation.filter_query,
                    navigation.page_size_query,
                    navigation.filter_navigation_query
                ),
                active,
                descending: active && navigation.sort_dir != "asc",
            }
        })
        .collect()
}

/// The filter panel. A column without any value has no group.
fn filter_panel(
    resource_key: &'static str,
    page: &ListPage,
    navigation: &ListNavigation,
    list_url: &str,
    table_empty: bool,
) -> FilterPanel {
    let groups = page
        .filters
        .iter()
        .filter_map(|filter| {
            let options = navigation.filter_values.get(filter.column)?;
            let pager = navigation.filter_pagers.get(filter.column)?;
            (!options.is_empty()).then(|| FilterGroup {
                column: filter.column,
                label: readable(filter.column),
                clear: navigation.filter_clear.get(filter.column).cloned(),
                options: options.clone(),
                pager: pager.clone(),
            })
        })
        .collect();
    FilterPanel {
        shown: !page.filters.is_empty() && !table_empty,
        resource_key,
        list_url: list_url.to_string(),
        active_count: navigation.active_filters.len(),
        size: navigation.filter_size_pager.clone(),
        groups,
    }
}

pub(crate) fn list_context(
    model: &dyn RegisteredModel,
    page: ListPage,
    entries: Vec<ListEntry>,
    navigation: ListNavigation,
    resource_links: ResourceLinks,
    rights: &CrudAction,
    query: &ListQuery,
) -> ListContext {
    let list_url = &resource_links.list;
    let has_entries = !entries.is_empty();
    let table_empty = !has_entries && query.search.is_none() && query.filters.is_empty();
    let rich_columns = model.rich_columns();
    let columns: Vec<ListColumn> = page
        .columns
        .iter()
        .map(|column| ListColumn {
            key: column,
            label: model.column_label(column),
            rich: rich_columns.iter().any(|rich| rich == column),
        })
        .collect();
    let sorts = sort_links(model, &page.sortable, &navigation, query);
    ListContext {
        resource: ResourceRef::new(model.key(), model.title()),
        has_entries,
        table_empty,
        list_search: list_search(&navigation, query, list_url),
        filters: filter_panel(model.key(), &page, &navigation, list_url, table_empty),
        bulk: BulkBar {
            action: resource_links.bulk.clone(),
            actions: page.actions,
            delete: rights.can_delete || rights.can_delete_own,
            return_query: navigation.return_query.clone(),
        },
        columns,
        sorts,
        resource_links,
        current_page: "list",
        entries,
        return_query: navigation.return_query,
        total: page.total,
        list_pager: navigation.list_pager,
    }
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
#[path = "tests/list.rs"]
mod tests;
