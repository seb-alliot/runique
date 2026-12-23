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
            chrome,
            context::{
                BulkBar, Crumb, FilterGroup, FilterOption, FilterPanel, ListColumn, ListContext,
                ListEntry, ListSearch, Pager, ResourceLinks, ResourceRef, RowLinks, SortLink,
                filter_clear_qs, put, put_crumbs,
            },
            failure,
            path::AdminPaths,
            permission::rights::managed_groups,
            routes::AdminState,
            unknown_resource,
        },
        template::Page,
        translation::insert_admin_messages,
    },
    auth::{
        constants::resource_key::GROUPES, current_user::CurrentUser, gate::transfer::taken_by,
        permissions::rights::CrudAction,
    },
    errors::{AppError, ErrorContext},
    http::Request,
    schema::pk::Pk,
    translation::t,
    utils::aliases::{ADb, AppResult},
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

    chrome(&mut req, &admin, &site, &user, model.key(), Page::List);
    insert_admin_messages(&mut req.context, "list");
    put_crumbs(&mut req, &[Crumb::here(model.title())]);
    put(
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
    if let Some(level) = crate::log::log_level!(admin.list) {
        crate::runique_log!(
            level,
            resource = %resource,
            page = page.page,
            rows = page.rows.len(),
            total = page.total,
            filters = query.filters.len(),
            search = query.search.is_some(),
            "{}",
            t(runique_i18n::keys::admin::log::LIST)
        );
    }
}

/// Everything the page's links are built from: the query strings of the
/// filters, the sort and the size, and the three kinds of pagers (the list,
/// each filter group, the filter panel's size).
pub(crate) struct ListNavigation {
    filter_qs: String,
    active_filters: HashMap<String, Vec<String>>,
    sort_dir: String,
    sort_dir_toggle: &'static str,
    size_qs: String,
    filter_nav: Vec<(String, String)>,
    filter_nav_qs: String,
    list_pager: Pager,
    filter_pagers: HashMap<&'static str, Pager>,
    filter_size_pager: Option<Pager>,
    filter_values: HashMap<&'static str, Vec<FilterOption>>,
    filter_clear: HashMap<&'static str, String>,
    return_qs: String,
}

impl ListNavigation {
    pub(crate) fn of(query: &ListQuery, page: &ListPage) -> Self {
        let page_count = page.total.div_ceil(page.page_size.max(1)).max(1);
        let filter_qs: String = query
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
        let size_qs = query
            .per_page
            .map(|n| format!("&per_page={n}"))
            .unwrap_or_default();
        // The panel's size from the URL (a size the model or site set isn't pinned
        // in the links, like `per_page`), and the groups moved, read from the
        // list's own filter columns only: a name made up in the URL is never sent back.
        let filter_nav: Vec<(String, String)> = query
            .filter_size
            .map(|n| ("fsize".to_string(), n.to_string()))
            .into_iter()
            .chain(
                page.filters
                    .iter()
                    .filter(|f| f.page > 1)
                    .map(|f| (format!("fpage_{}", f.column), f.page.to_string())),
            )
            .collect();
        let filter_nav_qs: String = filter_nav
            .iter()
            .map(|(k, v)| format!("&{k}={v}"))
            .collect();
        // The page's whole query, from which every pager builds its links.
        let mut params: Vec<(String, String)> = Vec::new();
        if page.page > 1 {
            params.push(("page".into(), page.page.to_string()));
        }
        if let Some(n) = query.per_page {
            params.push(("per_page".into(), n.to_string()));
        }
        if let Some(sort_by) = &query.sort_by {
            params.push(("sort_by".into(), sort_by.clone()));
            params.push(("sort_dir".into(), sort_dir.clone()));
        }
        if let Some(search) = &query.search {
            params.push(("search".into(), search.clone()));
        }
        for (col, value) in &query.filters {
            params.push((format!("filter_{col}"), value.clone()));
        }
        params.extend(filter_nav.iter().cloned());
        let list_pager = Pager::new(
            &params,
            "page",
            "per_page",
            page.page,
            Some(page_count),
            page.page < page_count,
            page.page_size,
        );
        let filter_pagers: HashMap<&'static str, Pager> = page
            .filters
            .iter()
            .map(|f| {
                let pager = Pager::new(
                    &params,
                    &format!("fpage_{}", f.column),
                    "fsize",
                    f.page,
                    None,
                    f.has_next,
                    f.size,
                );
                (f.column, pager)
            })
            .collect();
        // The panel's one selector. A new size restarts every group from its first
        // page, so none is kept; no parameter is named `fpage_`, nothing to move.
        let unpaged: Vec<(String, String)> = params
            .iter()
            .filter(|(k, _)| !k.starts_with("fpage_"))
            .cloned()
            .collect();
        let filter_size_pager = page
            .filters
            .first()
            .map(|f| Pager::new(&unpaged, "fpage_", "fsize", 1, None, false, f.size));
        let filter_values: HashMap<&'static str, Vec<FilterOption>> = page
            .filters
            .iter()
            .map(|f| {
                let applied_elsewhere = query
                    .filters
                    .iter()
                    .filter(|(c, v)| c == f.column && !f.values.contains(v))
                    .map(|(_, v)| v.clone());
                let options = applied_elsewhere
                    .chain(f.values.iter().cloned())
                    .map(|value| FilterOption::new(&params, f.column, value))
                    .collect();
                (f.column, options)
            })
            .collect();
        let filter_clear: HashMap<&'static str, String> = page
            .filters
            .iter()
            .filter(|f| query.filters.iter().any(|(c, _)| c == f.column))
            .map(|f| (f.column, filter_clear_qs(&params, f.column)))
            .collect();
        let sort_dir_toggle = if sort_dir == "asc" { "desc" } else { "asc" };
        let return_qs = format!(
            "page={}&sort_by={}&sort_dir={}&search={}{filter_qs}{size_qs}{filter_nav_qs}",
            page.page,
            urlencoding::encode(query.sort_by.as_deref().unwrap_or_default()),
            urlencoding::encode(&sort_dir),
            urlencoding::encode(query.search.as_deref().unwrap_or_default()),
        );
        Self {
            filter_qs,
            active_filters,
            sort_dir,
            sort_dir_toggle,
            size_qs,
            filter_nav,
            filter_nav_qs,
            list_pager,
            filter_pagers,
            filter_size_pager,
            filter_values,
            filter_clear,
            return_qs,
        }
    }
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
    if model.key() != GROUPES {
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
        sort = sort_qs(sort_by, &navigation.sort_dir);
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
        clear_qs: format!(
            "?{sort}{}{}{}",
            navigation.filter_qs, navigation.size_qs, navigation.filter_nav_qs
        ),
    }
}

fn sort_qs(column: &str, direction: &str) -> String {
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
                    sort_qs(column, direction),
                    navigation.filter_qs,
                    navigation.size_qs,
                    navigation.filter_nav_qs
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
            return_qs: navigation.return_qs.clone(),
        },
        columns,
        sorts,
        resource_links,
        current_page: "list",
        entries,
        return_qs: navigation.return_qs,
        total: page.total,
        list_pager: navigation.list_pager,
    }
}

#[cfg(feature = "sqlite")]
#[cfg(test)]
mod tests {
    use serde_json::json;
    use serial_test::serial;
    use tracing::Level;
    use tracing_test::traced_test;

    use super::{ListNavigation, list_context, list_entries, log_page};
    use crate::{
        admin::{
            builder::{
                list::ListQuery,
                model_admin::{ListFilter, ListPage, ModelAdmin},
                registered::RegisteredModel,
                site::AdminSite,
            },
            router::{
                context::{ListContext, ResourceLinks},
                path::AdminPaths,
            },
        },
        auth::{gate::test_support::fixtures::note::Entity, permissions::rights::CrudAction},
        log::{RuniqueLog, log_init, reset_log_for_test},
        translation::t,
    };

    fn filter(column: &'static str, values: &[&str], page: u64) -> ListFilter {
        ListFilter {
            column,
            values: values.iter().map(|v| v.to_string()).collect(),
            page,
            size: 10,
            has_next: false,
        }
    }

    fn page_with(page: u64, filters: Vec<ListFilter>) -> ListPage {
        ListPage {
            columns: Vec::new(),
            sortable: Vec::new(),
            rows: Vec::new(),
            total: 100,
            page,
            page_size: 10,
            filters,
            actions: Vec::new(),
        }
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_list_is_traced_on_its_channel_with_its_counts() {
        reset_log_for_test();
        log_init(RuniqueLog::new().admin(|a| a.list(Level::INFO)));
        let mut page = page_with(3, Vec::new());
        page.rows = vec![json!({}), json!({})];
        let query = ListQuery {
            search: Some("needle".into()),
            filters: vec![("kind".into(), "a".into())],
            ..Default::default()
        };
        log_page("notes", &page, &query);
        reset_log_for_test();
        assert!(logs_contain(&t(runique_i18n::keys::admin::log::LIST)));
        assert!(logs_contain("resource=notes"));
        assert!(logs_contain("page=3"));
        assert!(logs_contain("rows=2"));
        assert!(logs_contain("total=100"));
        assert!(logs_contain("filters=1"));
        assert!(logs_contain("search=true"));
    }

    #[traced_test]
    #[test]
    #[serial]
    fn a_list_is_not_traced_when_its_channel_is_off() {
        reset_log_for_test();
        log_init(RuniqueLog::new());
        log_page("notes", &page_with(1, Vec::new()), &ListQuery::default());
        reset_log_for_test();
        assert!(!logs_contain("resource=notes"));
        assert!(!logs_contain(&t(runique_i18n::keys::admin::log::LIST)));
    }

    fn pair(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    /// A filter group moved past its first page keeps its place in the links; the first page is the default.
    #[test]
    fn only_a_filter_group_past_its_first_page_is_carried_in_the_links() {
        let page = page_with(
            1,
            vec![
                filter("id", &["1"], 1),
                filter("code", &["a"], 2),
                filter("kind", &["b"], 3),
            ],
        );
        let nav = ListNavigation::of(&ListQuery::default(), &page);
        assert_eq!(
            nav.filter_nav,
            [pair("fpage_code", "2"), pair("fpage_kind", "3")]
        );
        assert_eq!(nav.filter_nav_qs, "&fpage_code=2&fpage_kind=3");

        let none = ListNavigation::of(
            &ListQuery::default(),
            &page_with(1, vec![filter("id", &["1"], 1)]),
        );
        assert!(none.filter_nav.is_empty());
        assert_eq!(none.filter_nav_qs, "");
    }

    /// The page number is part of the query other pagers keep, from page 2 on only.
    #[test]
    fn the_list_page_is_kept_in_the_other_pagers_from_the_second_page_on() {
        for (page, kept) in [(1u64, false), (2, true), (3, true)] {
            let nav = ListNavigation::of(
                &ListQuery::default(),
                &page_with(page, vec![filter("id", &["1"], 1)]),
            );
            let keep = &nav.filter_pagers["id"].keep;
            assert_eq!(
                keep.contains(&pair("page", &page.to_string())),
                kept,
                "page {page}: {keep:?}"
            );
            if !kept {
                assert!(keep.iter().all(|(k, _)| k != "page"), "{keep:?}");
            }
        }
    }

    /// The panel's size selector restarts every group from its first page: no `fpage_` is kept.
    #[test]
    fn the_filter_size_selector_drops_the_groups_pages_and_keeps_the_rest() {
        let query = ListQuery {
            search: Some("abc".into()),
            ..Default::default()
        };
        let nav = ListNavigation::of(&query, &page_with(1, vec![filter("id", &["1"], 2)]));
        let selector = nav.filter_size_pager.expect("a group exists");
        assert_eq!(selector.keep, [pair("search", "abc")]);

        let none = ListNavigation::of(&query, &page_with(1, Vec::new()));
        assert!(none.filter_size_pager.is_none());
    }

    #[test]
    fn a_filter_value_chosen_elsewhere_is_offered_first_and_only_for_its_column() {
        let query = ListQuery {
            filters: vec![pair("id", "9"), pair("id", "1"), pair("code", "zz")],
            ..Default::default()
        };
        let page = page_with(1, vec![filter("id", &["1", "2"], 1)]);
        let nav = ListNavigation::of(&query, &page);
        let offered: Vec<(&str, bool)> = nav.filter_values["id"]
            .iter()
            .map(|o| (o.value.as_str(), o.active))
            .collect();
        assert_eq!(offered, [("9", true), ("1", true), ("2", false)]);
    }

    #[test]
    fn a_filter_can_be_cleared_only_when_it_is_applied() {
        let query = ListQuery {
            filters: vec![pair("id", "1")],
            ..Default::default()
        };
        let page = page_with(1, vec![filter("id", &["1"], 1), filter("code", &["a"], 1)]);
        let nav = ListNavigation::of(&query, &page);
        assert!(nav.filter_clear.contains_key("id"));
        assert!(!nav.filter_clear.contains_key("code"));

        let idle = ListNavigation::of(&ListQuery::default(), &page);
        assert!(idle.filter_clear.is_empty());
    }

    #[test]
    fn a_row_key_is_read_as_text_or_number_and_nothing_else() {
        let model = ModelAdmin::<Entity>::new();
        let paths = AdminPaths::new("/admin");
        let site = AdminSite::default();
        let rights = CrudAction::default();
        let model: &dyn RegisteredModel = &model;

        let Ok(entries) = list_entries(
            vec![json!({"id": "abc"}), json!({"id": 5})],
            model,
            &rights,
            &paths,
            &site,
        ) else {
            panic!("text and number keys are read");
        };
        assert_eq!(entries[0].id, "abc");
        assert_eq!(entries[0].links.detail, "/admin/notes/abc/detail");
        assert_eq!(entries[1].id, "5");

        for bad in [
            json!({"id": null}),
            json!({"id": true}),
            json!({"other": 1}),
        ] {
            assert!(
                list_entries(vec![bad.clone()], model, &rights, &paths, &site).is_err(),
                "{bad}"
            );
        }
    }

    #[test]
    fn the_bulk_delete_is_offered_on_either_delete_right() {
        let model = ModelAdmin::<Entity>::new();
        let model: &dyn RegisteredModel = &model;
        let paths = AdminPaths::new("/admin");
        for (can_delete, can_delete_own, offered) in [
            (false, false, false),
            (true, false, true),
            (false, true, true),
            (true, true, true),
        ] {
            let rights = CrudAction {
                can_delete,
                can_delete_own,
                ..Default::default()
            };
            let page = page_with(1, Vec::new());
            let query = ListQuery::default();
            let navigation = ListNavigation::of(&query, &page);
            let links = ResourceLinks {
                list: paths.list_of("notes"),
                create: None,
                bulk: None,
                rights: None,
            };
            let context = list_context(model, page, Vec::new(), navigation, links, &rights, &query);
            assert_eq!(
                context.bulk.delete, offered,
                "{can_delete}/{can_delete_own}"
            );
        }
    }

    fn context_of(page: ListPage, query: &ListQuery) -> ListContext {
        let model = ModelAdmin::<Entity>::new();
        let paths = AdminPaths::new("/admin");
        let navigation = ListNavigation::of(query, &page);
        let links = ResourceLinks {
            list: paths.list_of("notes"),
            create: None,
            bulk: None,
            rights: None,
        };
        let rights = CrudAction::default();
        list_context(&model, page, Vec::new(), navigation, links, &rights, query)
    }

    #[test]
    fn a_search_keeps_the_sort_the_size_and_the_filters_in_their_order() {
        let query = ListQuery {
            sort_by: Some("id".into()),
            sort_dir: Some("desc".into()),
            per_page: Some(25),
            search: Some("abc".into()),
            filters: vec![pair("id", "2"), pair("code", "a b"), pair("id", "1")],
            ..Default::default()
        };
        let search = context_of(page_with(1, vec![filter("id", &["1"], 2)]), &query).list_search;
        assert_eq!(
            search.hidden,
            [
                pair("sort_by", "id"),
                pair("sort_dir", "desc"),
                pair("per_page", "25"),
                pair("filter_id", "2"),
                pair("filter_code", "a b"),
                pair("filter_id", "1"),
                pair("fpage_id", "2"),
            ]
        );
        assert_eq!(
            search.clear_qs,
            "?sort_by=id&sort_dir=desc&filter_id=2&filter_code=a%20b&filter_id=1&per_page=25&fpage_id=2"
        );
    }

    #[test]
    fn a_sorted_column_turns_around_and_the_others_start_ascending() {
        let mut page = page_with(2, Vec::new());
        page.sortable = vec!["id", "owner_id"];
        let query = ListQuery {
            sort_by: Some("id".into()),
            search: Some("a b".into()),
            ..Default::default()
        };
        let sorts = context_of(page, &query).sorts;
        let seen: Vec<(&str, &str, bool, bool)> = sorts
            .iter()
            .map(|s| (s.label.as_str(), s.qs.as_str(), s.active, s.descending))
            .collect();
        assert_eq!(
            seen,
            [
                (
                    "Id",
                    "?sort_by=id&sort_dir=desc&search=a%20b&page=1",
                    true,
                    false
                ),
                (
                    "Owner id",
                    "?sort_by=owner_id&sort_dir=asc&search=a%20b&page=1",
                    false,
                    false
                ),
            ]
        );
    }

    /// A search or a filter without any result keeps the filters: they are
    /// what undoes it. A column without a value has no group.
    #[test]
    fn the_filters_go_only_with_an_empty_table() {
        let page = || page_with(1, vec![filter("id", &["1"], 1), filter("code", &[], 1)]);
        let empty = context_of(page(), &ListQuery::default());
        assert!(empty.table_empty && !empty.filters.shown);

        let filtered = ListQuery {
            filters: vec![pair("id", "8"), pair("id", "9")],
            ..Default::default()
        };
        let context = context_of(page(), &filtered);
        assert!(!context.table_empty && context.filters.shown);
        assert_eq!(context.filters.active_count, 1, "columns, not values");
        let groups: Vec<&str> = context.filters.groups.iter().map(|g| g.column).collect();
        assert_eq!(groups, ["id"]);

        let searched = ListQuery {
            search: Some("abc".into()),
            ..Default::default()
        };
        assert!(!context_of(page(), &searched).table_empty);
        assert!(
            !context_of(page_with(1, Vec::new()), &searched)
                .filters
                .shown
        );
    }
}
