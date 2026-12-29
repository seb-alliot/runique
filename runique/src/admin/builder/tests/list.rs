use sea_orm::{
    Condition, DbBackend, EntityTrait, IdenStatic, Order, QueryFilter, QueryTrait, prelude::Decimal,
};

use super::{FILTER_CHOSEN_MAX, ListConfig, ListQuery, decimal_fits};
use crate::auth::{
    gate::test_support::fixtures::note::{Column, Entity},
    user,
};
use crate::schema::{ColumnDef, ModelSchema};
use crate::test_support::owned_pairs;

mod product {
    use sea_orm::entity::prelude::*;

    #[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
    #[sea_orm(table_name = "products")]
    pub struct Model {
        #[sea_orm(primary_key)]
        pub id: i32,
        #[sea_orm(column_type = "Decimal(Some((10, 2)))")]
        pub price: Decimal,
        #[sea_orm(column_type = "String(StringLen::N(5))")]
        pub code: String,
    }

    #[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
    pub enum Relation {}

    impl ActiveModelBehavior for ActiveModel {}
}

#[test]
fn lists_using_names_exactly_the_lists_holding_the_column() {
    let list = ListConfig::<user::Entity>::default()
        .display([user::Column::Username, user::Column::Email])
        .links([user::Column::Username])
        .sortable([user::Column::Email])
        .ordering([(user::Column::Username, Order::Asc)])
        .search([user::Column::Email])
        .filter([user::Column::IsActive])
        .action(user::Column::IsActive, false, "Désactiver");
    assert_eq!(
        list.lists_using("username"),
        ["display", "links", "ordering"]
    );
    assert_eq!(list.lists_using("email"), ["display", "sortable", "search"]);
    assert_eq!(list.lists_using("is_active"), ["action", "filter"]);
    assert!(list.lists_using("is_admin").is_empty());
}

#[test]
fn links_and_sortable_inside_display_are_accepted() {
    let list = ListConfig::<Entity>::default()
        .display([Column::Id, Column::OwnerId])
        .links([Column::Id])
        .sortable([Column::OwnerId]);
    assert!(list.validate().is_ok());
}

#[test]
fn a_link_outside_display_is_refused() {
    let list = ListConfig::<Entity>::default()
        .display([Column::Id])
        .links([Column::OwnerId]);
    let error = list.validate().unwrap_err();
    assert!(error.contains("links"), "{error}");
    assert!(error.contains("owner_id"), "{error}");
}
#[test]
fn search_help_on_a_disabled_search_is_refused() {
    let list = ListConfig::<Entity>::default()
        .search([])
        .search_help("Titre ou auteur");
    let error = list.validate().unwrap_err();
    assert!(error.contains("search_help"), "{error}");
}

#[test]
fn search_help_on_the_default_search_is_accepted() {
    let list = ListConfig::<Entity>::default().search_help("Titre ou auteur");
    assert!(list.validate().is_ok());
}

#[test]
fn search_help_on_declared_columns_is_accepted() {
    let list = ListConfig::<Entity>::default()
        .search([Column::OwnerId])
        .search_help("Propriétaire");
    assert!(list.validate().is_ok());
}

#[test]
fn a_sortable_column_outside_display_is_refused() {
    let list = ListConfig::<Entity>::default()
        .display([Column::Id])
        .sortable([Column::OwnerId]);
    let error = list.validate().unwrap_err();
    assert!(error.contains("sortable"), "{error}");
}

fn sortable_list() -> ListConfig<Entity> {
    ListConfig::<Entity>::default()
        .display([Column::Id, Column::OwnerId])
        .sortable([Column::OwnerId])
        .ordering([(Column::Id, Order::Desc)])
}

#[test]
fn a_sortable_column_from_the_url_is_applied() {
    let sort = sortable_list().resolve_sort(Some("owner_id"), Some("desc"));
    assert_eq!(sort.len(), 1);
    assert_eq!(sort[0].0.as_str(), "owner_id");
    assert_eq!(sort[0].1, Order::Desc);
}

#[test]
fn a_shown_but_not_sortable_column_falls_back_to_the_default() {
    let sort = sortable_list().resolve_sort(Some("id"), Some("asc"));
    assert_eq!(sort[0].0.as_str(), "id");
    assert_eq!(sort[0].1, Order::Desc);
}

#[test]
fn an_unknown_column_falls_back_to_the_default() {
    let sort = sortable_list().resolve_sort(Some("id; DROP TABLE notes"), None);
    assert_eq!(sort.len(), 1);
    assert_eq!(sort[0].0.as_str(), "id");
}

#[test]
fn any_direction_other_than_desc_is_ascending() {
    let sort = sortable_list().resolve_sort(Some("owner_id"), Some("DESC"));
    assert_eq!(sort[0].1, Order::Asc);
}

/// The `WHERE` part only, or `None` when no search applies.
fn search_where(list: &ListConfig<user::Entity>, term: &str) -> Option<String> {
    let cond = list.resolve_search(DbBackend::Sqlite, term)?;
    let sql = user::Entity::find()
        .filter(cond)
        .build(DbBackend::Sqlite)
        .to_string();
    sql.split_once("WHERE").map(|(_, w)| w.to_string())
}

#[test]
fn by_default_only_the_text_columns_shown_are_searched() {
    let list = ListConfig::<user::Entity>::default().display([
        user::Column::Id,
        user::Column::Username,
        user::Column::IsSuperuser,
    ]);
    let w = search_where(&list, "bob").unwrap();
    assert!(w.contains(r#""username""#), "{w}");
    assert!(!w.contains("is_superuser"), "{w}");
    assert!(!w.contains(r#""id""#), "{w}");
}

#[test]
fn declared_search_columns_replace_the_default() {
    let list = ListConfig::<user::Entity>::default()
        .display([user::Column::Username])
        .search([user::Column::Email]);
    let w = search_where(&list, "bob").unwrap();
    assert!(w.contains(r#""email""#), "{w}");
    assert!(!w.contains("username"), "{w}");
}

#[test]
fn an_empty_search_disables_it() {
    let list = ListConfig::<user::Entity>::default()
        .display([user::Column::Username])
        .search([]);
    assert!(search_where(&list, "bob").is_none());
}

#[test]
fn no_text_column_shown_means_no_search() {
    let list = ListConfig::<user::Entity>::default()
        .display([user::Column::Id, user::Column::IsSuperuser]);
    assert!(search_where(&list, "bob").is_none());
}
fn note_where(cond: Condition) -> String {
    let sql = Entity::find()
        .filter(cond)
        .build(DbBackend::Sqlite)
        .to_string();
    sql.split_once("WHERE").map(|(_, w)| w.to_string()).unwrap()
}

fn filtered_list() -> ListConfig<Entity> {
    ListConfig::<Entity>::default()
        .display([Column::Id, Column::OwnerId])
        .filter([Column::Id, Column::OwnerId])
}

#[test]
fn a_declared_filter_is_applied_as_text() {
    let cond = filtered_list()
        .resolve_filters(DbBackend::Sqlite, &owned_pairs(&[("owner_id", "10")]))
        .unwrap();
    let w = note_where(cond);
    assert!(
        w.contains(r#"CAST("notes"."owner_id" AS TEXT) = '10'"#),
        "{w}"
    );
}

#[test]
fn several_filters_are_combined_with_and() {
    let cond = filtered_list()
        .resolve_filters(
            DbBackend::Sqlite,
            &owned_pairs(&[("id", "1"), ("owner_id", "10")]),
        )
        .unwrap();
    assert!(note_where(cond).contains(" AND "));
}

#[test]
fn the_values_of_one_column_are_alternatives() {
    let cond = filtered_list()
        .resolve_filters(
            DbBackend::Sqlite,
            &owned_pairs(&[("owner_id", "10"), ("owner_id", "20"), ("id", "1")]),
        )
        .unwrap();
    let w = note_where(cond);
    assert!(w.contains(" OR "), "the column's two values: {w}");
    assert!(w.contains(" AND "), "the two columns: {w}");
    assert!(w.contains("'10'") && w.contains("'20'"), "{w}");
}

#[test]
fn a_column_keeps_each_of_its_values_once_up_to_the_cap() {
    let q = ListQuery::from_params(
        owned_pairs(&[
            ("filter_id", "1"),
            ("filter_id", "2"),
            ("filter_id", "1"),
            ("filter_id", ""),
        ]),
        150,
    );
    assert_eq!(q.filters, owned_pairs(&[("id", "1"), ("id", "2")]));

    let many: Vec<(String, String)> = (0..=FILTER_CHOSEN_MAX)
        .map(|n| ("filter_id".to_string(), n.to_string()))
        .collect();
    let q = ListQuery::from_params(many, 150);
    assert_eq!(q.filters.len(), FILTER_CHOSEN_MAX);
}

#[test]
fn a_name_sent_twice_keeps_its_last_value() {
    let q = ListQuery::from_params(owned_pairs(&[("page", "2"), ("page", "3")]), 150);
    assert_eq!(q.page, 3);
}

#[test]
fn an_undeclared_column_is_dropped() {
    let list = ListConfig::<Entity>::default().filter([Column::OwnerId]);
    let filters = owned_pairs(&[("id", "1")]);
    assert!(list.resolve_filters(DbBackend::Sqlite, &filters).is_none());
}

#[test]
fn only_the_declared_part_of_a_mix_is_kept() {
    let list = ListConfig::<Entity>::default().filter([Column::OwnerId]);
    let cond = list
        .resolve_filters(
            DbBackend::Sqlite,
            &owned_pairs(&[("id", "1"), ("owner_id", "10")]),
        )
        .unwrap();
    let w = note_where(cond);
    assert!(w.contains("owner_id"), "{w}");
    assert!(!w.contains(r#""id""#), "{w}");
}

#[test]
fn the_value_stays_a_bound_literal() {
    let cond = filtered_list()
        .resolve_filters(DbBackend::Sqlite, &owned_pairs(&[("id", "1' OR '1'='1")]))
        .unwrap();
    let w = note_where(cond);
    assert!(w.contains("'1'' OR ''1''=''1'"), "{w}");
}

#[test]
fn no_filter_in_the_url_is_no_condition() {
    assert!(
        filtered_list()
            .resolve_filters(DbBackend::Sqlite, &[])
            .is_none()
    );
}

#[test]
fn the_query_string_is_read_as_given() {
    let query = ListQuery::from_params(
        owned_pairs(&[
            ("page", "3"),
            ("sort_by", "title"),
            ("sort_dir", "desc"),
            ("search", "bob"),
            ("filter_owner_id", "10"),
        ]),
        150,
    );
    assert_eq!(query.page, 3);
    assert_eq!(query.sort_by.as_deref(), Some("title"));
    assert_eq!(query.sort_dir.as_deref(), Some("desc"));
    assert_eq!(query.search.as_deref(), Some("bob"));
    assert_eq!(query.filters, [("owner_id".to_string(), "10".to_string())]);
}

#[test]
fn empty_values_are_absent() {
    let query = ListQuery::from_params(owned_pairs(&[("search", ""), ("filter_id", "")]), 150);
    assert!(query.search.is_none());
    assert!(query.filters.is_empty());
}

#[test]
fn a_per_page_in_the_options_is_read() {
    let q = ListQuery::from_params(owned_pairs(&[("per_page", "25")]), 150);
    assert_eq!(q.per_page, Some(25));
}

#[test]
fn a_per_page_outside_the_options_is_ignored() {
    for v in ["1000000", "7", "0", "abc", "-5"] {
        let q = ListQuery::from_params(owned_pairs(&[("per_page", v)]), 150);
        assert_eq!(q.per_page, None, "{v}");
    }
}

#[test]
fn a_filter_size_is_bound_to_the_options() {
    let bare = ListConfig::<Entity>::default();
    let q = ListQuery::from_params(owned_pairs(&[("fsize", "50")]), 150);
    assert_eq!(bare.filter_page_size(&q, 10), 50);
    for v in ["1000000", "7", "0", "abc"] {
        let q = ListQuery::from_params(owned_pairs(&[("fsize", v)]), 150);
        assert_eq!(bare.filter_page_size(&q, 10), 10, "{v}");
    }
}

/// A selector resubmitted over a URL that already names a size: the new
/// one counts, or picking 50 would fall back on the previous 10.
#[test]
fn the_last_filter_size_and_page_of_the_url_count() {
    let bare = ListConfig::<Entity>::default();
    let q = ListQuery::from_params(
        owned_pairs(&[
            ("fsize", "10"),
            ("fsize", "50"),
            ("fpage_status", "2"),
            ("fpage_status", "3"),
        ]),
        150,
    );
    assert_eq!(bare.filter_page_size(&q, 5), 50);
    assert_eq!(q.filter_page("status"), 3);
}

#[test]
fn the_url_filter_size_wins_over_the_model_and_site_defaults() {
    let model = ListConfig::<Entity>::default().filter_size(15);
    let picked = ListQuery::from_params(owned_pairs(&[("fsize", "25")]), 150);
    let none = ListQuery::default();
    assert_eq!(model.filter_page_size(&picked, 5), 25, "the url");
    assert_eq!(model.filter_page_size(&none, 5), 15, "the model");
    let bare = ListConfig::<Entity>::default();
    assert_eq!(bare.filter_page_size(&none, 5), 5, "the site");
    assert_eq!(
        ListConfig::<Entity>::default()
            .filter_size(0)
            .filter_page_size(&none, 5),
        1,
        "a zero is raised to one"
    );
}

#[test]
fn a_filter_page_is_read_per_column() {
    let q = ListQuery::from_params(
        owned_pairs(&[("fpage_status", "3"), ("fpage_lang", "x")]),
        150,
    );
    assert_eq!(q.filter_page("status"), 3);
    assert_eq!(q.filter_page("lang"), 1, "not a number");
    assert_eq!(q.filter_page("other"), 1, "not in the url");
    // `fpage_*` / `fsize` are not filters: they must not narrow the rows.
    assert!(q.filters.is_empty());
    let sized = ListQuery::from_params(owned_pairs(&[("fsize", "25")]), 150);
    assert!(sized.filters.is_empty());
    let one = ListQuery::from_params(owned_pairs(&[("fpage_status", "1")]), 150);
    assert!(
        one.filter_pages.is_empty(),
        "page 1 is the default, not kept"
    );
}

#[test]
fn the_url_page_size_wins_over_the_model_and_site_defaults() {
    let list = ListConfig::<Entity>::default().per_page(10);
    let picked = ListQuery {
        per_page: Some(50),
        ..Default::default()
    };
    assert_eq!(list.page_size(&picked, 5), 50, "the url");
    assert_eq!(list.page_size(&ListQuery::default(), 5), 10, "the model");
    let bare = ListConfig::<Entity>::default();
    assert_eq!(bare.page_size(&ListQuery::default(), 5), 5, "the site");
    assert_eq!(
        bare.default_page_size(5),
        5,
        "the bulk guard ignores the url"
    );
}

#[test]
fn a_bad_or_missing_page_is_the_first() {
    assert_eq!(
        ListQuery::from_params(owned_pairs(&[("page", "abc")]), 150).page,
        1
    );
    assert_eq!(ListQuery::from_params(owned_pairs(&[]), 150).page, 1);
}

#[test]
fn keys_without_the_filter_prefix_are_not_filters() {
    let query = ListQuery::from_params(
        owned_pairs(&[("csrf_token", "x"), ("fp_owner_id", "2")]),
        150,
    );
    assert!(query.filters.is_empty());
}
#[test]
fn a_long_search_term_is_cut_to_the_limit() {
    let query = ListQuery::from_params(owned_pairs(&[("search", "aaaaaaaa")]), 5);
    assert_eq!(query.search.as_deref(), Some("aaaaa"));
}

#[test]
fn a_term_below_three_characters_searches_nothing() {
    assert!(
        ListQuery::from_params(owned_pairs(&[("search", "ab")]), 150)
            .search
            .is_none()
    );
    assert!(
        ListQuery::from_params(owned_pairs(&[("search", " ab ")]), 150)
            .search
            .is_none()
    );
    assert_eq!(
        ListQuery::from_params(owned_pairs(&[("search", "Léo")]), 150)
            .search
            .as_deref(),
        Some("Léo"),
        "three characters, accent included"
    );
}

#[test]
fn a_term_at_the_limit_is_kept_whole() {
    let query = ListQuery::from_params(owned_pairs(&[("search", "abcde")]), 5);
    assert_eq!(query.search.as_deref(), Some("abcde"));
}

#[test]
fn an_accented_term_is_cut_on_characters_not_bytes() {
    let query = ListQuery::from_params(owned_pairs(&[("search", "éééééé")]), 5);
    assert_eq!(query.search.as_deref(), Some("ééééé"));
}

#[test]
fn a_price_at_the_column_scale_is_accepted() {
    // 99999999.99: the highest value of a decimal(10, 2)
    assert!(decimal_fits(Some((10, 2)), &Decimal::new(9_999_999_999, 2)));
    assert!(decimal_fits(Some((10, 2)), &Decimal::new(50, 2)));
}

#[test]
fn a_price_with_too_many_decimals_is_refused() {
    assert!(!decimal_fits(Some((10, 2)), &Decimal::new(9_999, 3)));
}

#[test]
fn a_price_with_too_many_integer_digits_is_refused() {
    // 100000000.00: 9 integer digits, the column holds 8
    assert!(!decimal_fits(
        Some((10, 2)),
        &Decimal::new(10_000_000_000, 2)
    ));
}

#[test]
fn an_action_on_the_primary_key_is_refused() {
    let list = ListConfig::<user::Entity>::default().action(user::Column::Id, 1, "Renuméroter");
    let error = list.validate().unwrap_err();
    assert!(error.contains("primary key"), "{error}");
    assert!(error.contains("Renuméroter"), "{error}");
}

#[test]
fn a_value_of_the_wrong_type_is_refused() {
    let list = ListConfig::<user::Entity>::default().action(
        user::Column::IsSuperuser,
        "yes",
        "Promouvoir",
    );
    let error = list.validate().unwrap_err();
    assert!(error.contains("does not fit"), "{error}");
}

#[test]
fn a_null_value_is_refused() {
    let list =
        ListConfig::<user::Entity>::default().action(user::Column::IsActive, None::<bool>, "Vider");
    assert!(list.validate().is_err());
}

#[test]
fn a_single_well_typed_action_is_accepted() {
    let list =
        ListConfig::<user::Entity>::default().action(user::Column::IsActive, false, "Désactiver");
    assert!(list.validate().is_ok());
}

#[test]
fn the_same_column_set_twice_to_the_same_value_is_refused() {
    let list = ListConfig::<user::Entity>::default()
        .action(user::Column::IsActive, false, "Désactiver")
        .action(user::Column::IsActive, false, "Suspendre");
    let error = list.validate().unwrap_err();
    assert!(error.contains("already set"), "{error}");
    assert!(
        error.contains("Suspendre"),
        "the second one is named: {error}"
    );
    assert!(!error.contains("Désactiver"), "{error}");
}

#[test]
fn the_same_column_with_another_value_is_accepted() {
    let list = ListConfig::<user::Entity>::default()
        .action(user::Column::IsActive, false, "Désactiver")
        .action(user::Column::IsActive, true, "Activer");
    assert!(list.validate().is_ok());
}

#[test]
fn the_same_value_on_another_column_is_accepted() {
    let list = ListConfig::<user::Entity>::default()
        .action(user::Column::IsActive, false, "Désactiver")
        .action(user::Column::IsAdmin, false, "Retirer admin");
    assert!(list.validate().is_ok());
}

#[test]
fn a_price_at_the_limit_of_its_column_is_accepted() {
    let list = ListConfig::<product::Entity>::default().action(
        product::Column::Price,
        Decimal::new(9_999_999_999, 2),
        "Prix max",
    );
    assert!(list.validate().is_ok());
}

#[test]
fn a_price_over_its_column_is_refused() {
    let list = ListConfig::<product::Entity>::default().action(
        product::Column::Price,
        Decimal::new(10_000_000_000, 2),
        "Trop cher",
    );
    assert!(list.validate().is_err());
}

#[test]
fn a_text_at_its_length_is_accepted() {
    let list =
        ListConfig::<product::Entity>::default().action(product::Column::Code, "abcde", "Code");
    assert!(list.validate().is_ok());
}

#[test]
fn a_text_over_its_length_is_refused() {
    let list =
        ListConfig::<product::Entity>::default().action(product::Column::Code, "abcdef", "Code");
    assert!(list.validate().is_err());
}

#[test]
fn a_text_length_is_counted_in_characters() {
    let list =
        ListConfig::<product::Entity>::default().action(product::Column::Code, "ééééé", "Code");
    assert!(list.validate().is_ok());
}

#[test]
fn empty_value_is_kept_as_given() {
    let list = ListConfig::<Entity>::default().empty_value("—");
    assert_eq!(list.empty_value.as_deref(), Some("—"));
}

#[test]
fn readable_only_cuts_links_to_the_readable_columns() {
    use crate::auth::gate::decision::rights::ReadableColumns;
    let list = ListConfig::<user::Entity>::default()
        .display([user::Column::Username, user::Column::Email])
        .links([user::Column::Username, user::Column::Email]);
    let names = |columns: &[user::Column]| columns.iter().map(|c| c.as_str()).collect::<Vec<_>>();
    let cut = list.readable_only(&ReadableColumns::Only(vec!["username".into()]));
    assert_eq!(names(&cut.links), ["username"]);
    assert_eq!(names(&cut.display), ["username"]);
    let all = list.readable_only(&ReadableColumns::All);
    assert_eq!(names(&all.links), ["username", "email"]);
}

#[test]
fn options_without_effect_names_each_option_set() {
    assert!(
        ListConfig::<Entity>::default()
            .options_without_effect()
            .is_empty()
    );
    assert_eq!(
        ListConfig::<Entity>::default()
            .links([Column::Id])
            .options_without_effect(),
        ["links"]
    );
    assert_eq!(
        ListConfig::<Entity>::default()
            .search_help("aide")
            .options_without_effect(),
        ["search_help"]
    );
    assert_eq!(
        ListConfig::<Entity>::default()
            .empty_value("-")
            .options_without_effect(),
        ["empty_value"]
    );
    assert_eq!(
        ListConfig::<Entity>::default()
            .links([Column::Id])
            .search_help("aide")
            .empty_value("-")
            .options_without_effect(),
        ["links", "search_help", "empty_value"]
    );
}

#[test]
fn the_column_of_an_action_is_listed_as_used_by_action() {
    let list =
        ListConfig::<user::Entity>::default().action(user::Column::IsActive, false, "Désactiver");
    assert_eq!(list.lists_using("is_active"), ["action"]);
    assert!(list.lists_using("is_admin").is_empty());
}

/// An enum's values come from the model, whatever the engine stores them as;
/// a boolean's are the ones its cast to text gives on each engine.
#[test]
fn an_enum_and_a_boolean_declare_their_values() {
    let pairs = owned_pairs(&[("draft", "Draft"), ("live", "Live")]);
    let schema = ModelSchema::new("Product").column(ColumnDef::new("code").choices(pairs));
    let declared =
        |backend, col| ListConfig::<product::Entity>::declared_values(backend, &schema, col);
    for backend in [DbBackend::Sqlite, DbBackend::Postgres, DbBackend::MySql] {
        assert_eq!(
            declared(backend, product::Column::Code),
            Some(vec!["draft".to_string(), "live".to_string()])
        );
        assert_eq!(declared(backend, product::Column::Price), None);
    }

    let active = |backend| {
        ListConfig::<user::Entity>::declared_values(backend, &schema, user::Column::IsActive)
            .unwrap()
    };
    assert_eq!(active(DbBackend::Postgres), ["false", "true"]);
    assert_eq!(active(DbBackend::Sqlite), ["0", "1"]);
    assert_eq!(active(DbBackend::MySql), ["0", "1"]);
}
