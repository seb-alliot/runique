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
    assert_eq!(nav.filter_navigation_query, "&fpage_code=2&fpage_kind=3");

    let none = ListNavigation::of(
        &ListQuery::default(),
        &page_with(1, vec![filter("id", &["1"], 1)]),
    );
    assert!(none.filter_nav.is_empty());
    assert_eq!(none.filter_navigation_query, "");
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
        search.clear_search_query,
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
